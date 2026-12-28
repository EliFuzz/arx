use crate::blitz::browser::{Budget, Engine, RequestTasks, install_native_bindings};
use crate::blitz::csp::PolicySet;
use crate::blitz::http::{
    Client, FetchOptions, SubresourceRequest, SubresourceResponse, fetch_subresource,
};
use anyhow::Result;
use base64::engine::general_purpose::STANDARD;
use blitz_script::ScriptDocument;
use http::Method;
use serde::Deserialize;
use serde_json::{from_str, to_string};
use std::collections::HashSet;
use std::sync::Arc;
use tokio::runtime::Handle;
use tokio::sync::mpsc::{Sender, channel};
use url::Url;

const SETTLEMENT_QUEUE_CAPACITY: usize = 1024;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BridgeRequest {
    id: u64,
    url: String,
    method: String,
    headers: Vec<(String, String)>,
    body: Option<String>,
    binary_body: bool,
    #[serde(default)]
    options: FetchOptions,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Inbound {
    Cancel { cancel: u64 },
    Request(Box<BridgeRequest>),
}

#[derive(Clone)]
pub(in crate::blitz) struct BridgeContext {
    pub(in crate::blitz) client: Client,
    pub(in crate::blitz) deny: Arc<HashSet<Box<str>>>,
    pub(in crate::blitz) page_url: Url,
    pub(in crate::blitz) csp: Arc<PolicySet>,
    pub(in crate::blitz) budget: Budget,
}

pub(in crate::blitz) fn install_http_bridge(
    document: &mut ScriptDocument,
    context: BridgeContext,
    runtime: Handle,
) {
    let (settlements, mut inbox) = channel::<String>(SETTLEMENT_QUEUE_CAPACITY);
    install_native_bindings(document, &context, runtime.clone(), settlements.clone());
    let tasks = RequestTasks::new(runtime);
    document.set_ipc_handler(move |message| {
        let Ok(inbound) = from_str::<Inbound>(&message) else {
            return;
        };
        match inbound {
            Inbound::Cancel { cancel } => tasks.cancel(cancel),
            Inbound::Request(request) => {
                let request = *request;
                let id = request.id;
                let task = settle(context.clone(), request, settlements.clone());
                if !tasks.spawn(id, task) {
                    let _ = settlements.try_send(settlement_script(id, "null"));
                }
            }
        }
    });
    document.add_poll_hook(move |document, _| {
        let mut delivered = false;
        while let Ok(script) = inbox.try_recv() {
            document.eval(&script);
            delivered = true;
        }
        delivered
    });
}

fn settlement_script(id: u64, payload: &str) -> String {
    format!("__cfHttpSettle({id},{payload})")
}

async fn settle(context: BridgeContext, request: BridgeRequest, settlements: Sender<String>) {
    let id = request.id;
    let response = resolve(&context, request).await.ok();
    let _ = settlements.send(settlement_script(id, &response_payload(&response))).await;
}

fn response_payload(response: &Option<SubresourceResponse>) -> String {
    to_string(response).unwrap_or_else(|_| "null".to_owned())
}

pub(in crate::blitz) fn resolve_blocking(
    context: &BridgeContext,
    runtime: &Handle,
    request: &str,
) -> String {
    let response =
        from_str(request).ok().and_then(|request| runtime.block_on(resolve(context, request)).ok());
    response_payload(&response)
}

async fn resolve(context: &BridgeContext, request: BridgeRequest) -> Result<SubresourceResponse> {
    let _slot = context.budget.acquire(&Engine::get().request_slots).await?;
    fetch_subresource(
        &context.client,
        &context.deny,
        SubresourceRequest {
            page_url: context.page_url.clone(),
            url: context.page_url.join(&request.url)?,
            method: Method::from_bytes(request.method.as_bytes())?,
            headers: request.headers,
            body: decode_body(request.body, request.binary_body)?,
            csp: Arc::clone(&context.csp),
            options: request.options,
        },
        &context.budget,
    )
    .await
}

pub(in crate::blitz) fn decode_body(body: Option<String>, binary: bool) -> Result<Option<Vec<u8>>> {
    match (body, binary) {
        (Some(encoded), true) => Ok(Some(base64::Engine::decode(&STANDARD, encoded)?)),
        (body, _) => Ok(body.map(String::into_bytes)),
    }
}
