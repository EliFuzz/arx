use crate::blitz::Config;
use crate::blitz::browser::{
    BridgeContext, Budget, Engine, PrefetchingScriptFetcher, ScriptGate, ScriptLoad,
    ensure_fetchable, install_http_bridge, profile_init_script, wait_until_settled,
};
use crate::blitz::csp::PolicySet;
use crate::blitz::http::{Client, fetch_script_body};
use crate::blitz::user_agent::resolve_profile;
use anyhow::{Result, anyhow};
use blitz_dom::DocumentConfig;
use blitz_script::ScriptDocument;
use blitz_traits::shell::Viewport;
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashSet;
use std::error::Error as StdError;
use std::fmt::{Display, Formatter, Result as FmtResult};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::Builder;
use std::time::{Duration, Instant};
use tokio::runtime::Handle;
use tokio::sync::oneshot::channel;
use tokio::time::timeout;
use url::Url;

const DEADLINE_GRACE: Duration = Duration::from_millis(500);

pub(in crate::blitz) async fn render_scripted(
    html: String,
    base_url: Url,
    client: Client,
    runtime: Handle,
    config: &Config,
    csp: PolicySet,
    budget: &Budget,
) -> Result<String> {
    let remaining = budget.remaining()?;
    let deadline = Instant::now() + remaining;
    let deny = Arc::clone(&config.deny);
    let csp = Arc::new(csp);
    let profile = resolve_profile(&config.user_agents);
    let profile_init = profile_init_script(&profile);
    let viewport =
        Viewport::new(profile.inner_width, profile.inner_height, 1.0, Default::default());
    let (tx, mut rx) = channel();
    let budget = budget.clone();
    let interrupt = Arc::new(AtomicBool::new(false));
    let _interrupt_on_drop = InterruptOnDrop(Arc::clone(&interrupt));
    let worker_interrupt = Arc::clone(&interrupt);

    Builder::new()
        .name("web-script-worker".into())
        .spawn(move || {
            let document_config = DocumentConfig {
                base_url: Some(base_url.to_string()),
                viewport: Some(viewport),
                ..Default::default()
            };
            let script_gate = ScriptGate::enforced(&csp, &base_url).map(Arc::new);
            let load = policy_script_load(
                client.clone(),
                Arc::clone(&deny),
                Arc::clone(&csp),
                script_gate.clone(),
                base_url.clone(),
                budget.clone(),
            );
            let fetcher = PrefetchingScriptFetcher::new(
                runtime.clone(),
                match &script_gate {
                    Some(gate) => gate.guard(load),
                    None => load,
                },
            );
            let document = ScriptDocument::from_html(&html, document_config);
            fetcher.prefetch(document.external_script_urls().into_iter().filter(|url| {
                script_gate.as_ref().is_none_or(|gate| gate.authorizes_prefetch(url))
            }));
            let mut document = document.with_fetcher(fetcher);
            document.with_js_context(|context| context.set_interrupt_flag(worker_interrupt));
            let context = BridgeContext { client, deny, page_url: base_url, csp, budget };
            install_http_bridge(&mut document, context, runtime);
            document.eval(&profile_init);
            for shim in [
                include_str!("../scripts/events.js"),
                include_str!("../scripts/environment.js"),
                include_str!("../scripts/storage.js"),
                include_str!("../scripts/cookie.js"),
                include_str!("../scripts/clone.js"),
                include_str!("../scripts/messaging.js"),
                include_str!("../scripts/stream.js"),
                include_str!("../scripts/compat.js"),
                include_str!("../scripts/intersection.js"),
                include_str!("../scripts/codec.js"),
                include_str!("../scripts/fetch_types.js"),
                include_str!("../scripts/network.js"),
                include_str!("../scripts/blob.js"),
                include_str!("../scripts/xhr_support.js"),
                include_str!("../scripts/xhr_response.js"),
                include_str!("../scripts/xhr.js"),
                include_str!("../scripts/websocket.js"),
                include_str!("../scripts/navigation.js"),
            ] {
                document.eval(shim);
            }
            if let Some(gate) = &script_gate {
                gate.install(&mut document);
            }
            document.execute_scripts();
            if let Ok(Value::String(code)) =
                document.eval_json("document.body && document.body.getAttribute('onload')")
            {
                document.eval(&code);
            }
            wait_until_settled(&mut document, deadline);
            document.eval(
                "document.querySelectorAll('iframe, noscript').forEach((frame) => frame.remove())",
            );
            let outcome = match attempted_navigation(&mut document) {
                Some(navigation) => Err(navigation.into()),
                None => Ok(document.page_source()),
            };
            drop(document);
            let _ = tx.send(outcome);
        })
        .map_err(|_| anyhow!("script execution failed"))?;

    match timeout(remaining + DEADLINE_GRACE, &mut rx).await {
        Ok(Ok(outcome)) => outcome,
        Ok(Err(_)) => Err(anyhow!("script execution failed")),
        Err(_) => {
            interrupt.store(true, Ordering::Release);
            let _ = rx.await;
            Err(anyhow!("script execution timed out"))
        }
    }
}

struct InterruptOnDrop(Arc<AtomicBool>);

impl Drop for InterruptOnDrop {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Release);
    }
}

#[derive(Debug, Deserialize)]
pub(in crate::blitz) struct ScriptNavigation {
    pub(in crate::blitz) url: String,
    pub(in crate::blitz) method: Option<String>,
    pub(in crate::blitz) body: Option<String>,
    #[serde(default)]
    pub(in crate::blitz) headers: Vec<(String, String)>,
}

impl Display for ScriptNavigation {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        write!(formatter, "script attempted navigation to {}", self.url)
    }
}

impl StdError for ScriptNavigation {}

fn attempted_navigation(document: &mut ScriptDocument) -> Option<ScriptNavigation> {
    let value = document.eval_json("window.__cfNavigation || null").ok()?;
    serde_json::from_value(value).ok()
}

fn policy_script_load(
    client: Client,
    deny: Arc<HashSet<Box<str>>>,
    csp: Arc<PolicySet>,
    gate: Option<Arc<ScriptGate>>,
    page_url: Url,
    budget: Budget,
) -> ScriptLoad {
    Arc::new(move |original| {
        let client = client.clone();
        let deny = Arc::clone(&deny);
        let gate = gate.clone();
        let url = csp.upgraded(&original);
        let page_url = page_url.clone();
        let budget = budget.clone();
        Box::pin(async move {
            if ensure_fetchable(&url, &deny).is_err() {
                return Some(String::new());
            }
            let _slot = budget.acquire(&Engine::get().request_slots).await.ok()?;
            let allows_redirect = |target: &Url| {
                gate.as_ref().is_none_or(|gate| gate.authorizes_redirect(&original, target))
            };
            fetch_script_body(&client, &deny, &page_url, url, &budget, &allows_redirect).await
        })
    })
}
