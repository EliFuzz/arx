use crate::blitz::browser::{Budget, ensure_fetchable};
use crate::blitz::csp::{CheckCtx, Directive, PolicySet};
use crate::blitz::headers::strip_redirect_headers;
use crate::blitz::http::{
    Client, FetchOptions, check_response, cookie_header, decode_text, decompressed_body,
    exposed_headers, header_value, preflight, redirect_switches_to_get, redirect_target,
    requires_preflight, send_and_store_session, subresource_request_headers,
};
use anyhow::{Result, anyhow, ensure};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use http::Method;
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use url::Url;

pub(in crate::blitz) struct SubresourceRequest {
    pub(in crate::blitz) page_url: Url,
    pub(in crate::blitz) url: Url,
    pub(in crate::blitz) method: Method,
    pub(in crate::blitz) headers: Vec<(String, String)>,
    pub(in crate::blitz) body: Option<Vec<u8>>,
    pub(in crate::blitz) csp: Arc<PolicySet>,
    pub(in crate::blitz) options: FetchOptions,
}

#[derive(Default, Serialize)]
pub(in crate::blitz) struct SubresourceResponse {
    pub(in crate::blitz) status: u16,
    pub(in crate::blitz) headers: HashMap<String, String>,
    pub(in crate::blitz) body: String,
    pub(in crate::blitz) base64: Option<String>,
    pub(in crate::blitz) url: String,
    #[serde(rename = "type")]
    pub(in crate::blitz) response_type: &'static str,
}

pub(in crate::blitz) async fn fetch_subresource(
    client: &Client,
    deny: &Arc<HashSet<Box<str>>>,
    request: SubresourceRequest,
    budget: &Budget,
) -> Result<SubresourceResponse> {
    let budget = budget.with_fresh_redirects(&client.limit);
    budget.run(fetch_subresource_inner(client, deny, request, &budget)).await
}

async fn fetch_subresource_inner(
    client: &Client,
    deny: &Arc<HashSet<Box<str>>>,
    request: SubresourceRequest,
    budget: &Budget,
) -> Result<SubresourceResponse> {
    let limit = &client.limit;
    let SubresourceRequest {
        page_url,
        mut url,
        mut method,
        headers: mut script_headers,
        mut body,
        csp,
        options,
    } = request;
    let mut redirected = false;
    loop {
        url = csp.upgraded(&url);
        limit.ensure_url_length(&url)?;
        ensure_fetchable(&url, deny)?;
        options.check_target(&url, &page_url)?;
        if !csp.allows(
            &CheckCtx::new(Directive::ConnectSrc, &url, &page_url).with_after_redirect(redirected),
        ) {
            return Err(anyhow!("blocked by content security policy"));
        }
        let cross_origin = url.origin() != page_url.origin();
        let credentialed = options.sends_credentials(!cross_origin);
        let no_cors = options.mode.as_deref() == Some("no-cors");
        let enforce_cors = cross_origin && !no_cors;
        if requires_preflight(&method, &script_headers) {
            ensure!(!no_cors, "method or headers not allowed in no-cors mode");
            if cross_origin {
                preflight(client, &url, &page_url, &method, &script_headers, credentialed).await?;
            }
        }
        let mut headers =
            subresource_request_headers(client, &url, &page_url, &method, &script_headers).await;
        headers.extend(options.cache_headers());
        options.apply_headers(&mut headers, &page_url)?;
        if credentialed && let Some(cookies) = cookie_header(client, &url).await {
            headers.push(("cookie".to_owned(), cookies));
        }
        let response = send_and_store_session(
            client,
            &method,
            &url,
            &headers,
            body.as_deref(),
            limit,
            credentialed,
        )
        .await?;
        if enforce_cors {
            check_response(&response.headers, &page_url, credentialed)?;
        }
        let redirect = redirect_target(&response, &url)?;
        if redirect.is_some() && !options.follows_redirect()? {
            return Ok(SubresourceResponse {
                response_type: "opaqueredirect",
                ..Default::default()
            });
        }
        if let Some(next) = redirect {
            budget.spend_redirect()?;
            let drops_body = redirect_switches_to_get(response.status, &method);
            if drops_body {
                method = Method::GET;
                body = None;
            }
            strip_redirect_headers(&mut script_headers, &url, &next, drops_body);
            url = next;
            redirected = true;
            continue;
        }
        if cross_origin && no_cors {
            return Ok(SubresourceResponse { response_type: "opaque", ..Default::default() });
        }
        let decoded = decompressed_body(&response, limit)?;
        let content_type = header_value(&response.headers, "content-type").unwrap_or_default();
        let body = decode_text(&decoded, content_type);
        return Ok(SubresourceResponse {
            status: response.status,
            base64: (body.as_bytes() != decoded).then(|| STANDARD.encode(&decoded)),
            body,
            headers: exposed_headers(response.headers, enforce_cors, credentialed),
            url: url.into(),
            response_type: if enforce_cors { "cors" } else { "basic" },
        });
    }
}
