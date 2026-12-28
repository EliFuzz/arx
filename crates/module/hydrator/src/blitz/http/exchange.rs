use crate::blitz::Limit;
use crate::blitz::browser::validate_url;
use crate::blitz::http::{Client, header_value, request_once};
use crate::blitz::net::{RawResponse, decompress, subresource_headers_for_url};
use anyhow::{Result, anyhow};
use http::Method;
use url::Url;

pub(in crate::blitz) async fn is_client_hints_upgraded(client: &Client, url: &Url) -> bool {
    let origin = url.origin().ascii_serialization();
    client.accept_ch.lock().await.contains(&origin)
}

pub(in crate::blitz) async fn subresource_request_headers(
    client: &Client,
    url: &Url,
    page_url: &Url,
    method: &Method,
    script_headers: &[(String, String)],
) -> Vec<(String, String)> {
    let upgraded = is_client_hints_upgraded(client, url).await;
    subresource_headers_for_url(&client.profile, url, page_url, method, upgraded, script_headers)
}

pub(in crate::blitz) async fn cookie_header(client: &Client, url: &Url) -> Option<String> {
    let cookies = client.cookies.lock().await.cookies_for(url).unwrap_or_default();
    (!cookies.is_empty()).then_some(cookies)
}

pub(in crate::blitz) async fn send_and_store_session(
    client: &Client,
    method: &Method,
    url: &Url,
    headers: &[(String, String)],
    body: Option<&[u8]>,
    limit: &Limit,
    credentialed: bool,
) -> Result<RawResponse> {
    let response = request_once(client, method, url, headers, body, limit).await?;
    if credentialed {
        store_cookies(client, url, &response.headers).await;
    }
    Ok(response)
}

pub(in crate::blitz) async fn store_cookies(
    client: &Client,
    url: &Url,
    headers: &[(String, String)],
) {
    let set_cookies: Vec<&str> = headers
        .iter()
        .filter(|(name, _)| name.eq_ignore_ascii_case("set-cookie"))
        .map(|(_, value)| value.as_str())
        .collect();
    if !set_cookies.is_empty() {
        client.cookies.lock().await.set_cookies(url, &set_cookies);
    }
    if header_value(headers, "accept-ch").is_some() {
        client.accept_ch.lock().await.insert(url.origin().ascii_serialization());
    }
}

pub(in crate::blitz) fn redirect_target(response: &RawResponse, url: &Url) -> Result<Option<Url>> {
    if !matches!(response.status, 301 | 302 | 303 | 307 | 308) {
        return Ok(None);
    }
    let location = header_value(&response.headers, "location").unwrap_or_default();
    let next = url.join(location).map_err(|_| anyhow!("bad redirect"))?;
    validate_url(&next)?;
    Ok(Some(next))
}

pub(in crate::blitz) fn redirect_switches_to_get(status: u16, method: &Method) -> bool {
    status == 303 || (matches!(status, 301 | 302) && method == Method::POST)
}

pub(in crate::blitz) fn decompressed_body(
    response: &RawResponse,
    limit: &Limit,
) -> Result<Vec<u8>> {
    let encodings = response
        .headers
        .iter()
        .filter(|(name, _)| name.eq_ignore_ascii_case("content-encoding"))
        .map(|(_, value)| value.as_str())
        .collect::<Vec<_>>()
        .join(",");
    decompress(&response.body, &encodings, limit.document_size_bytes())
}
