use crate::blitz::net::h1_body::{read_body, read_chunked};
use crate::blitz::net::{LimitExceeded, ResponseLimit};
use anyhow::{Result, anyhow, ensure};
use http::uri::{Authority, PathAndQuery};
use http::{HeaderName, HeaderValue, Method};
use httparse::{EMPTY_HEADER, Error as ParseError, Response as ParsedResponse};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

pub(in crate::blitz) trait IoStream:
    AsyncRead + AsyncWrite + Unpin + Send
{
}
impl<T: AsyncRead + AsyncWrite + Unpin + Send> IoStream for T {}

pub(in crate::blitz) struct RawResponse {
    pub(in crate::blitz) status: u16,
    pub(in crate::blitz) headers: Vec<(String, String)>,
    pub(in crate::blitz) body: Vec<u8>,
}

pub(in crate::blitz) async fn send_request<S>(
    stream: &mut S,
    method: &str,
    host: &str,
    path: &str,
    headers: &[(String, String)],
    body: Option<&[u8]>,
    limit: ResponseLimit,
) -> Result<RawResponse>
where
    S: AsyncReadExt + AsyncWriteExt + Unpin,
{
    let method_token = Method::from_bytes(method.as_bytes())
        .map_err(|e| anyhow!("h1 invalid method '{}': {e}", method.escape_debug()))?;
    let path = PathAndQuery::try_from(path)
        .map_err(|e| anyhow!("h1 invalid path '{}': {e}", path.escape_debug()))?;
    let host = Authority::try_from(host)
        .map_err(|e| anyhow!("h1 invalid host '{}': {e}", host.escape_debug()))?;
    let mut request =
        format!("{method_token} {path} HTTP/1.1\r\nHost: {host}\r\nConnection: keep-alive\r\n");
    if let Some(body) = body {
        request.push_str(&format!("Content-Length: {}\r\n", body.len()));
    }
    for (name, value) in headers {
        if name.starts_with(':') {
            continue;
        }
        let name = HeaderName::from_bytes(name.as_bytes())
            .map_err(|e| anyhow!("h1 invalid header name '{}': {e}", name.escape_debug()))?;
        let value = HeaderValue::from_str(value)
            .map_err(|e| anyhow!("h1 invalid header value for '{name}': {e}"))?;
        if matches!(name.as_str(), "host" | "connection" | "content-length") {
            continue;
        }
        request.push_str(&format!("{}: {}\r\n", title_case(&name), value.to_str()?));
    }
    request.push_str("\r\n");
    stream.write_all(request.as_bytes()).await.map_err(|e| anyhow!("h1 write: {e}"))?;
    if let Some(body) = body {
        stream.write_all(body).await.map_err(|e| anyhow!("h1 write body: {e}"))?;
    }
    stream.flush().await.map_err(|e| anyhow!("h1 flush: {e}"))?;
    read_response(stream, method, limit).await
}

fn title_case(name: &HeaderName) -> String {
    let mut characters = name.as_str().as_bytes().to_vec();
    for first_character in characters
        .split_mut(|character| *character == b'-')
        .filter_map(|segment| segment.first_mut())
    {
        first_character.make_ascii_uppercase();
    }
    String::from_utf8(characters).expect("validated header name is ASCII")
}

async fn read_head<S>(stream: &mut S, buf: &mut Vec<u8>, limit: ResponseLimit) -> Result<usize>
where
    S: AsyncReadExt + Unpin,
{
    let mut search_from: usize = 0;
    loop {
        let start = search_from.saturating_sub(3);
        if let Some(pos) = buf[start..].windows(4).position(|w| w == b"\r\n\r\n") {
            let header_length = start + pos + 4;
            ensure!(header_length <= 65536, "h1: headers too large");
            return Ok(header_length);
        }
        ensure!(buf.len() <= 65536, "h1: headers too large");
        search_from = buf.len();
        let mut tmp = [0u8; 4096];
        let n =
            limit.timed_read(stream.read(&mut tmp)).await?.map_err(|e| anyhow!("h1 read: {e}"))?;
        ensure!(n != 0, "h1: connection closed before headers");
        buf.extend_from_slice(&tmp[..n]);
    }
}

async fn read_response<S>(stream: &mut S, method: &str, limit: ResponseLimit) -> Result<RawResponse>
where
    S: AsyncReadExt + Unpin,
{
    let mut buf = Vec::with_capacity(8192);
    loop {
        let header_len = read_head(stream, &mut buf, limit).await?;
        let mut parsed = vec![EMPTY_HEADER; limit.headers];
        let mut response = ParsedResponse::new(&mut parsed);
        response.parse(&buf[..header_len]).map_err(|e| match e {
            ParseError::TooManyHeaders => LimitExceeded::Headers.into(),
            other => anyhow!("h1 parse: {other}"),
        })?;
        let status = response.code.unwrap_or(0);
        let headers: Vec<(String, String)> = response
            .headers
            .iter()
            .map(|header| {
                (header.name.to_lowercase(), String::from_utf8_lossy(header.value).to_string())
            })
            .collect();
        buf.drain(..header_len);
        if status < 200 {
            continue;
        }
        let header = |name: &str| headers.iter().find(|(key, _)| key == name).map(|(_, v)| v);
        let body = if method.eq_ignore_ascii_case("HEAD") || matches!(status, 204 | 304) {
            Vec::new()
        } else if header("transfer-encoding").is_some_and(|value| value.contains("chunked")) {
            read_chunked(stream, &buf, limit).await?
        } else {
            let content_length = header("content-length").and_then(|value| value.parse().ok());
            read_body(stream, &buf, content_length, limit).await?
        };
        return Ok(RawResponse { status, headers, body });
    }
}
