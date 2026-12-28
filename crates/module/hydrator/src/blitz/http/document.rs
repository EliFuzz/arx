use crate::blitz::browser::{Budget, ensure_fetchable};
use crate::blitz::csp::PolicySet;
use crate::blitz::headers::script_headers_for_url;
use crate::blitz::http::{
    Client, cookie_header, decompressed_body, header_value, is_client_hints_upgraded,
    redirect_switches_to_get, redirect_target, send_and_store_session,
};
use crate::blitz::net::{
    collect_csp, contains_insensitive, engine_classify, find_insensitive, is_awswaf_solved,
    is_challenged_response, is_interstitial_solved, is_seccpt_solved, nav_headers_for_url,
    retry_after_secs,
};
use anyhow::{Result, anyhow};
use encoding_rs::{Encoding, UTF_8};
use http::Method;
use std::collections::HashSet;
use std::time::Duration;
use tokio::time::sleep;
use url::Url;

#[derive(Clone, Copy)]
enum Initiator<'a> {
    Navigation,
    Script(&'a Url),
}

struct FetchInput<'a> {
    method: Method,
    url: Url,
    extra_headers: Vec<(String, String)>,
    body: Option<Vec<u8>>,
    initiator: Initiator<'a>,
    allows_redirect: Option<&'a (dyn Fn(&Url) -> bool + Sync)>,
}

pub(in crate::blitz) struct FetchedDocument {
    pub(in crate::blitz) url: Url,
    pub(in crate::blitz) method: Method,
    pub(in crate::blitz) body: Option<Vec<u8>>,
    pub(in crate::blitz) content: String,
    pub(in crate::blitz) is_html: bool,
    pub(in crate::blitz) csp: PolicySet,
}

pub(in crate::blitz) async fn fetch_document(
    client: &Client,
    deny: &HashSet<Box<str>>,
    method: Method,
    url: &Url,
    extra_headers: Vec<(String, String)>,
    body: Option<Vec<u8>>,
    budget: &Budget,
) -> Result<FetchedDocument> {
    budget
        .run(fetch_inner(
            client,
            deny,
            FetchInput {
                method,
                url: url.clone(),
                extra_headers,
                body,
                initiator: Initiator::Navigation,
                allows_redirect: None,
            },
            budget,
        ))
        .await
}

pub(in crate::blitz) async fn fetch_script_body(
    client: &Client,
    deny: &HashSet<Box<str>>,
    page_url: &Url,
    url: Url,
    budget: &Budget,
    allows_redirect: &(dyn Fn(&Url) -> bool + Sync),
) -> Option<String> {
    let budget = budget.with_fresh_redirects(&client.limit);
    let result = budget
        .run(fetch_inner(
            client,
            deny,
            FetchInput {
                method: Method::GET,
                url,
                extra_headers: Vec::new(),
                body: None,
                initiator: Initiator::Script(page_url),
                allows_redirect: Some(allows_redirect),
            },
            &budget,
        ))
        .await
        .ok()?;
    (result.content.len() <= 16 * 1024 * 1024).then_some(result.content)
}

async fn fetch_inner(
    client: &Client,
    deny: &HashSet<Box<str>>,
    input: FetchInput<'_>,
    budget: &Budget,
) -> Result<FetchedDocument> {
    let FetchInput { mut method, mut url, mut extra_headers, mut body, initiator, allows_redirect } =
        input;
    let limit = &client.limit;
    let mut retried_challenge = false;
    loop {
        client.limit.ensure_url_length(&url)?;
        ensure_fetchable(&url, deny)?;
        let cookies_before = cookie_header(client, &url).await.unwrap_or_default();
        let upgraded = is_client_hints_upgraded(client, &url).await;
        let mut headers = match initiator {
            Initiator::Script(page_url) => {
                script_headers_for_url(&client.profile, &url, page_url, upgraded)
            }
            Initiator::Navigation => nav_headers_for_url(&client.profile, url.as_str(), upgraded),
        };
        if !cookies_before.is_empty() {
            headers.push(("cookie".to_owned(), cookies_before.clone()));
        }
        for (name, value) in extra_headers.drain(..) {
            headers.retain(|(existing, _)| !existing.eq_ignore_ascii_case(&name));
            headers.push((name, value));
        }
        let response =
            send_and_store_session(client, &method, &url, &headers, body.as_deref(), limit, true)
                .await?;
        if let Some(next) = redirect_target(&response, &url)? {
            if allows_redirect.is_some_and(|allows| !allows(&next)) {
                return Err(anyhow!("blocked by content security policy"));
            }
            budget.spend_redirect()?;
            if redirect_switches_to_get(response.status, &method) {
                method = Method::GET;
                body = None;
            }
            url = next;
            continue;
        }
        let decoded = decompressed_body(&response, limit)?;
        let (status, resp_headers) = (response.status, response.headers);
        let is_script = matches!(initiator, Initiator::Script(_));
        if is_script && !(200..300).contains(&status) {
            return Err(anyhow!("script responded with status {status}"));
        }
        let content_type = header_value(&resp_headers, "content-type").unwrap_or_default();
        let is_html = contains_insensitive(content_type, "text/html")
            || contains_insensitive(content_type, "application/xhtml+xml");
        if !is_script
            && !is_html
            && !content_type.is_empty()
            && !contains_insensitive(content_type, "text/plain")
        {
            return Err(anyhow!("unsupported content type: {content_type}"));
        }
        let content = decode_text(&decoded, content_type);
        let csp = if client.profile.enforce_csp && is_html {
            collect_csp(&resp_headers, &content)
        } else {
            PolicySet::default()
        };
        if is_html
            && !retried_challenge
            && (is_challenged_response(status, &resp_headers)
                || engine_classify(&content).is_challenge())
        {
            let cookies_after = client.cookies.lock().await.cookies_for(&url).unwrap_or_default();
            if should_retry_challenge(&cookies_before, &cookies_after, &content) {
                if let Some(wait) = retry_after_secs(&resp_headers) {
                    sleep(Duration::from_secs(wait)).await;
                }
                retried_challenge = true;
                method = Method::GET;
                body = None;
                continue;
            }
        }
        return Ok(FetchedDocument { url, method, body, content, is_html, csp });
    }
}

pub(in crate::blitz) fn should_retry_challenge(
    cookies_before: &str,
    cookies_after: &str,
    content: &str,
) -> bool {
    if is_interstitial_solved(cookies_after, content)
        || is_seccpt_solved(cookies_after, content)
        || is_awswaf_solved(cookies_after, content)
    {
        return false;
    }
    cookies_after != cookies_before
}

pub(in crate::blitz) fn decode_text(bytes: &[u8], content_type: &str) -> String {
    decode_body(bytes, extract_charset(content_type))
}

fn extract_charset(content_type: &str) -> Option<&str> {
    let start = find_insensitive(content_type, "charset=")? + "charset=".len();
    let value = content_type[start..].trim_start().trim_start_matches('"');
    let end = value.find(['"', ';', ' ', '\t', '\r', '\n']).unwrap_or(value.len());
    Some(&value[..end]).filter(|label| !label.is_empty())
}

pub(in crate::blitz) fn decode_body(bytes: &[u8], charset: Option<&str>) -> String {
    match charset.and_then(|label| Encoding::for_label(label.as_bytes())) {
        Some(encoding) if encoding != UTF_8 => encoding.decode(bytes).0.into_owned(),
        _ => String::from_utf8_lossy(bytes).into_owned(),
    }
}
