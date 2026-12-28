use crate::blitz::UserAgent;
use crate::blitz::net::ResponseLimit;
use crate::blitz::tls::{is_firefox, is_ios};
use anyhow::{Result, anyhow};
use bytes::Bytes;
use http::Request;
use http::header::CONTENT_LENGTH;
use http::response::Parts;
use http2::SendStream;
use http2::client::{Builder, Connection, SendRequest};
use http2::frame::{PseudoId, PseudoOrder, SettingId, SettingsOrder, StreamDependency, StreamId};
use std::future::poll_fn;
use std::sync::OnceLock;
use tokio::io::{AsyncRead, AsyncWrite};

fn cached_orders(ios: bool, firefox: bool) -> (PseudoOrder, SettingsOrder) {
    static ORDERS: [OnceLock<(PseudoOrder, SettingsOrder)>; 3] =
        [OnceLock::new(), OnceLock::new(), OnceLock::new()];
    let class = if ios {
        0
    } else if firefox {
        1
    } else {
        2
    };
    ORDERS[class]
        .get_or_init(|| {
            let pseudo_ids: &[PseudoId] = if ios {
                &[PseudoId::Method, PseudoId::Scheme, PseudoId::Authority, PseudoId::Path]
            } else if firefox {
                &[PseudoId::Method, PseudoId::Path, PseudoId::Authority, PseudoId::Scheme]
            } else {
                &[PseudoId::Method, PseudoId::Authority, PseudoId::Scheme, PseudoId::Path]
            };
            let pseudo_order =
                pseudo_ids.iter().fold(PseudoOrder::builder(), |order, id| order.push(*id)).build();
            let setting_ids: &[SettingId] = if ios {
                &[
                    SettingId::EnablePush,
                    SettingId::MaxConcurrentStreams,
                    SettingId::InitialWindowSize,
                    SettingId::NoRfc7540Priorities,
                ]
            } else if firefox {
                &[SettingId::HeaderTableSize, SettingId::InitialWindowSize, SettingId::MaxFrameSize]
            } else {
                &[
                    SettingId::HeaderTableSize,
                    SettingId::EnablePush,
                    SettingId::MaxConcurrentStreams,
                    SettingId::InitialWindowSize,
                    SettingId::MaxFrameSize,
                    SettingId::MaxHeaderListSize,
                    SettingId::EnableConnectProtocol,
                    SettingId::NoRfc7540Priorities,
                ]
            };
            let settings_order = setting_ids
                .iter()
                .fold(SettingsOrder::builder(), |order, id| order.push(*id))
                .build();
            (pseudo_order, settings_order)
        })
        .clone()
}

pub(in crate::blitz) async fn handshake<T>(
    io: T,
    profile: &UserAgent,
) -> Result<(SendRequest<Bytes>, Connection<T, Bytes>)>
where
    T: AsyncRead + AsyncWrite + Unpin,
{
    let ios = is_ios(profile);
    let firefox = is_firefox(profile);
    let (pseudo_order, settings_order) = cached_orders(ios, firefox);
    let mut builder = Builder::new();
    builder.headers_pseudo_order(pseudo_order).settings_order(settings_order);
    if ios {
        builder
            .enable_push(false)
            .max_concurrent_streams(100)
            .initial_window_size(2_097_152)
            .max_header_list_size(262_144)
            .initial_connection_window_size(10_485_760);
    } else if firefox {
        builder
            .header_table_size(65_536)
            .initial_window_size(131_072)
            .max_frame_size(16_384)
            .initial_connection_window_size(12_582_912);
    } else {
        builder
            .header_table_size(65_536)
            .enable_push(false)
            .initial_window_size(6_291_456)
            .max_header_list_size(262_144)
            .initial_connection_window_size(15_728_640)
            .headers_stream_dependency(StreamDependency::new(StreamId::zero(), 255, true));
    }
    builder.handshake(io).await.map_err(|e| anyhow!("h2 handshake failed: {e}"))
}

async fn send_body(send_stream: &mut SendStream<Bytes>, mut body: &[u8]) -> Result<()> {
    send_stream.reserve_capacity(body.len());
    while !body.is_empty() {
        let granted = poll_fn(|context| send_stream.poll_capacity(context))
            .await
            .ok_or_else(|| anyhow!("h2 stream closed before body sent"))?
            .map_err(|e| anyhow!("h2 capacity: {e}"))?;
        let (chunk, rest) = body.split_at(granted.min(body.len()));
        send_stream
            .send_data(Bytes::copy_from_slice(chunk), rest.is_empty())
            .map_err(|e| anyhow!("h2 send body: {e}"))?;
        body = rest;
    }
    Ok(())
}

pub(in crate::blitz) async fn send_request(
    sender: &mut SendRequest<Bytes>,
    method: &str,
    uri: &str,
    headers: &[(String, String)],
    body: Option<&[u8]>,
    limit: ResponseLimit,
) -> Result<(Parts, Vec<u8>)> {
    let body = body.unwrap_or_default();
    let mut ready = sender.clone().ready().await.map_err(|e| anyhow!("h2 not ready: {e}"))?;
    let mut request = Request::builder().method(method).uri(uri);
    if method == "POST" {
        request = request.header("content-length", body.len().to_string());
    }
    for (name, value) in headers {
        request = request.header(name.as_str(), value.as_str());
    }
    let request = request.body(()).map_err(|e| anyhow!("h2 build request: {e}"))?;
    let (response, mut send_stream) =
        ready.send_request(request, body.is_empty()).map_err(|e| anyhow!("h2 send: {e}"))?;
    send_body(&mut send_stream, body).await?;
    let response = limit.timed_read(response).await?.map_err(|e| anyhow!("h2 response: {e}"))?;
    let (parts, mut resp_body) = response.into_parts();
    limit.ensure_headers(parts.headers.len())?;
    let declared_length = parts
        .headers
        .get(CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0);
    limit.ensure_body(declared_length)?;
    let mut data = Vec::with_capacity(usize::try_from(declared_length)?.min(8 * 1024 * 1024));
    while let Some(chunk) = limit.timed_read(resp_body.data()).await? {
        let chunk = chunk.map_err(|e| anyhow!("h2 body: {e}"))?;
        limit.ensure_body((data.len() as u64).saturating_add(chunk.len() as u64))?;
        let _ = resp_body.flow_control().release_capacity(chunk.len());
        data.extend_from_slice(&chunk);
    }
    Ok((parts, data))
}
