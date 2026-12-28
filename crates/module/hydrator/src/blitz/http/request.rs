use crate::blitz::Limit;
use crate::blitz::http::Client;
use crate::blitz::net::{
    IoStream, RawResponse, ResponseLimit, connect_tls, connect_via_proxy, h1_request,
    negotiated_alpn,
};
use anyhow::{Result, anyhow};
use http::Method;
use std::time::Duration;
use url::{Position, Url};

pub(in crate::blitz) fn header_value<'h>(
    headers: &'h [(String, String)],
    name: &str,
) -> Option<&'h str> {
    headers.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
}

pub(in crate::blitz) async fn request_once(
    client: &Client,
    method: &Method,
    url: &Url,
    headers: &[(String, String)],
    body: Option<&[u8]>,
    limit: &Limit,
) -> Result<RawResponse> {
    let host = url.host_str().ok_or_else(|| anyhow!("missing host"))?;
    let port = url.port_or_known_default().ok_or_else(|| anyhow!("missing port"))?;
    if url.scheme() == "https"
        && let Some(response) =
            client.pooled_h2_exchange((host, port), method, url.as_str(), headers, body).await?
    {
        return Ok(response);
    }
    let tcp = connect_via_proxy(
        host,
        port,
        Duration::from_secs(client.limit.connect_timeout_sec),
        Some(&client.dns),
        client.proxy.as_ref(),
        &client.connector,
        &client.profile,
    )
    .await?;
    if url.scheme() == "http" {
        return h1_over(tcp, method, url, headers, body, limit).await;
    }
    let http1_only = client.h1_only_contains(host, port).await;
    let tls = connect_tls(&client.connector, &client.profile, host, tcp, http1_only).await?;
    if negotiated_alpn(&tls).is_some_and(|protocol| protocol == b"h2") {
        return client.h2_exchange((host, port), tls, method, url.as_str(), headers, body).await;
    }
    client.h1_only_insert(host, port).await;
    h1_over(Box::new(tls), method, url, headers, body, limit).await
}

async fn h1_over(
    mut stream: Box<dyn IoStream>,
    method: &Method,
    url: &Url,
    headers: &[(String, String)],
    body: Option<&[u8]>,
    limit: &Limit,
) -> Result<RawResponse> {
    let post_body = body.or((method == Method::POST).then_some(&[][..]));
    h1_request(
        &mut stream,
        method.as_str(),
        &url[Position::BeforeHost..Position::AfterPort],
        &url[Position::BeforePath..Position::AfterQuery],
        headers,
        post_body,
        ResponseLimit::from(limit),
    )
    .await
}
