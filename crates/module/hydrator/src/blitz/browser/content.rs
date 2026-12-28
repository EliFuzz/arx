use crate::blitz::browser::{
    Budget, Engine, ScriptNavigation, contains_executable_script, render_scripted,
};
use crate::blitz::http::{Client, FetchedDocument, fetch_document};
use crate::blitz::net::{ChallengeVerdict, body_has_challenge_marker, engine_classify};
use crate::blitz::{Config, UserAgent};
use crate::parser::html2md;
use anyhow::{Result, anyhow};
use http::Method;
use std::mem::take;
use std::sync::Arc;
use tokio::runtime::Handle;
use tokio_util::sync::CancellationToken;
use url::Url;

pub(in crate::blitz) struct Page {
    pub(in crate::blitz) url: Url,
    pub(in crate::blitz) content: String,
}

pub(in crate::blitz) struct Navigation {
    pub(in crate::blitz) url: String,
    pub(in crate::blitz) method: Method,
    pub(in crate::blitz) headers: Vec<(String, String)>,
}

impl Navigation {
    pub(in crate::blitz) fn get(url: &str) -> Self {
        Self { url: url.to_owned(), method: Method::GET, headers: Vec::new() }
    }
}

#[derive(Clone)]
pub(in crate::blitz) struct Browser {
    config: Arc<Config>,
    client: Client,
}

impl Browser {
    pub(in crate::blitz) fn new(config: &Config, profile: &UserAgent) -> Result<Self> {
        let mut config = config.clone();
        config.user_agents = Arc::new(vec![profile.clone()]);
        Ok(Self { client: Client::new(&config, profile)?, config: Arc::new(config) })
    }

    pub(in crate::blitz) fn navigate_blocking(
        &self,
        navigation: Navigation,
        cancellation: CancellationToken,
    ) -> Result<Page> {
        let browser = self.clone();
        Engine::get().run_blocking(async move { browser.drive(navigation, cancellation).await })
    }

    async fn drive(&self, navigation: Navigation, cancellation: CancellationToken) -> Result<Page> {
        let config = &self.config;
        let client = &self.client;
        let Navigation { url, mut method, headers: mut extra_headers } = navigation;
        let mut current = Url::parse(&url).map_err(|_| anyhow!("invalid url"))?;
        let budget = Budget::new(&config.limit).with_cancellation(cancellation);
        let _page = budget.acquire(&Engine::get().page_slots).await?;
        let mut body = None;
        let mut retried_incomplete_render = false;
        loop {
            let _request = budget.acquire(&Engine::get().request_slots).await?;
            let FetchedDocument {
                url,
                method: final_method,
                body: final_body,
                content,
                is_html,
                csp,
            } = fetch_document(
                client,
                &config.deny,
                method.clone(),
                &current,
                take(&mut extra_headers),
                body.take(),
                &budget,
            )
            .await?;
            drop(_request);
            current = url;
            method = final_method;
            body = final_body;
            let finish = |content: String| Page { url: current.clone(), content };
            if !is_html || !contains_executable_script(&content) {
                return Ok(finish(content));
            }
            let runtime = Handle::current();
            let server_html = content.clone();
            let rendering = render_scripted(
                content,
                current.clone(),
                client.clone(),
                runtime,
                config,
                csp,
                &budget,
            );
            let page_source = match budget.until_cancelled(rendering).await {
                Ok(page_source) => page_source,
                Err(error) => match error.downcast::<ScriptNavigation>() {
                    Ok(ScriptNavigation {
                        url,
                        method: Some(form_method),
                        body: form_body,
                        headers,
                    }) => {
                        budget.spend_redirect()?;
                        current = current.join(&url)?;
                        method = Method::from_bytes(form_method.as_bytes())?;
                        body = form_body.map(String::into_bytes);
                        extra_headers = headers;
                        continue;
                    }
                    Ok(navigation) => return Err(navigation.into()),
                    Err(error) => return Err(error),
                },
            };
            let verdict = engine_classify(&page_source);
            if verdict.is_challenge() {
                budget.spend_redirect()?;
                continue;
            }
            if hydration_collapsed_server_html(&server_html, &page_source) {
                return Ok(finish(server_html));
            }
            if verdict == ChallengeVerdict::RenderIncomplete && !retried_incomplete_render {
                retried_incomplete_render = true;
                continue;
            }
            return Ok(finish(page_source));
        }
    }
}

pub(in crate::blitz) fn fetch_content(
    url: &str,
    config: &Config,
    profile: &UserAgent,
) -> Result<Page> {
    Browser::new(config, profile)?.navigate_blocking(Navigation::get(url), CancellationToken::new())
}

pub(in crate::blitz) fn hydration_collapsed_server_html(
    server_html: &str,
    rendered_html: &str,
) -> bool {
    server_html.len() > 50_000
        && !body_has_challenge_marker(server_html)
        && html2md(rendered_html).len() < 500
}
