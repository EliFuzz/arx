use crate::blitz::http::{
    Client, header_value, send_and_store_session, subresource_request_headers,
};
use crate::blitz::net::{is_script_forbidden, set_header};
use anyhow::{Result, ensure};
use http::Method;
use std::collections::HashMap;
use url::Url;

const SIMPLE_METHODS: [Method; 3] = [Method::GET, Method::HEAD, Method::POST];
const SAFELISTED_REQUEST_HEADERS: [&str; 3] = ["accept", "accept-language", "content-language"];
const SAFELISTED_CONTENT_TYPES: [&str; 3] =
    ["application/x-www-form-urlencoded", "multipart/form-data", "text/plain"];
const SAFELISTED_RESPONSE_HEADERS: [&str; 7] = [
    "cache-control",
    "content-language",
    "content-length",
    "content-type",
    "expires",
    "last-modified",
    "pragma",
];
const SAFELISTED_VALUE_BYTES: usize = 128;

pub(in crate::blitz) fn requires_preflight(
    method: &Method,
    script_headers: &[(String, String)],
) -> bool {
    !SIMPLE_METHODS.contains(method) || !unsafe_request_headers(script_headers).is_empty()
}

pub(in crate::blitz) fn check_response(
    headers: &[(String, String)],
    page_url: &Url,
    credentialed: bool,
) -> Result<()> {
    let allowed_origin = header_value(headers, "access-control-allow-origin");
    let origin = page_url.origin().ascii_serialization();
    ensure!(
        allowed_origin == Some(origin.as_str()) || (!credentialed && allowed_origin == Some("*")),
        "cors: access-control-allow-origin does not allow the page origin"
    );
    ensure!(
        !credentialed || header_value(headers, "access-control-allow-credentials") == Some("true"),
        "cors: credentialed request requires access-control-allow-credentials: true"
    );
    Ok(())
}

pub(in crate::blitz) fn exposed_headers(
    headers: Vec<(String, String)>,
    enforced: bool,
    credentialed: bool,
) -> HashMap<String, String> {
    let exposed =
        header_value(&headers, "access-control-expose-headers").unwrap_or_default().to_owned();
    headers
        .into_iter()
        .map(|(name, value)| (name.to_ascii_lowercase(), value))
        .filter(|(name, _)| {
            !enforced
                || SAFELISTED_RESPONSE_HEADERS.contains(&name.as_str())
                || is_listed(&exposed, name, credentialed)
        })
        .collect()
}

pub(in crate::blitz) async fn preflight(
    client: &Client,
    url: &Url,
    page_url: &Url,
    method: &Method,
    script_headers: &[(String, String)],
    credentialed: bool,
) -> Result<()> {
    let unsafe_headers = unsafe_request_headers(script_headers);
    let mut headers =
        subresource_request_headers(client, url, page_url, &Method::OPTIONS, &[]).await;
    set_header(&mut headers, "access-control-request-method", method.as_str());
    if !unsafe_headers.is_empty() {
        set_header(&mut headers, "access-control-request-headers", &unsafe_headers.join(","));
    }
    let response =
        send_and_store_session(client, &Method::OPTIONS, url, &headers, None, &client.limit, false)
            .await?;
    ensure!((200..300).contains(&response.status), "cors: preflight response is not ok");
    check_response(&response.headers, page_url, credentialed)?;
    let allowed_methods = header_value(&response.headers, "access-control-allow-methods");
    ensure!(
        SIMPLE_METHODS.contains(method)
            || is_listed(allowed_methods.unwrap_or_default(), method.as_str(), credentialed),
        "cors: method is not allowed by the preflight response"
    );
    let allowed_headers = header_value(&response.headers, "access-control-allow-headers");
    ensure!(
        unsafe_headers.iter().all(|name| is_listed(
            allowed_headers.unwrap_or_default(),
            name,
            credentialed
        )),
        "cors: header is not allowed by the preflight response"
    );
    Ok(())
}

fn unsafe_request_headers(script_headers: &[(String, String)]) -> Vec<String> {
    let mut names: Vec<String> = script_headers
        .iter()
        .map(|(name, value)| (name.to_ascii_lowercase(), value))
        .filter(|(name, value)| !is_script_forbidden(name) && !is_safelisted(name, value))
        .map(|(name, _)| name)
        .collect();
    names.sort();
    names.dedup();
    names
}

fn is_safelisted(name: &str, value: &str) -> bool {
    let essence = value.split(';').next().unwrap_or_default().trim();
    value.len() <= SAFELISTED_VALUE_BYTES
        && (SAFELISTED_REQUEST_HEADERS.contains(&name)
            || (name == "content-type"
                && SAFELISTED_CONTENT_TYPES.iter().any(|safe| safe.eq_ignore_ascii_case(essence))))
}

fn is_listed(list: &str, name: &str, credentialed: bool) -> bool {
    let mut tokens = list.split(',').map(str::trim);
    tokens.clone().any(|token| token.eq_ignore_ascii_case(name))
        || (!credentialed && name != "authorization" && tokens.any(|token| token == "*"))
}
