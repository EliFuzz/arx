use crate::os::macos::net::proxy::policy::Target;
use crate::os::macos::net::proxy::server::{Credentials, State};
use anyhow::{Result, bail};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use bytes::Bytes;
use http_body_util::{BodyExt, Full, combinators::BoxBody};
use http_mitm_proxy::MitmProxy;
use hyper::HeaderMap;
use hyper::body::Incoming;
use hyper::header::{
    CONNECTION, CONTENT_LENGTH, HOST, PROXY_AUTHENTICATE, PROXY_AUTHORIZATION, TE, TRAILER,
    TRANSFER_ENCODING, UPGRADE,
};
use hyper::header::{HeaderName, HeaderValue};
use hyper::service::{HttpService, service_fn};
use hyper::{Method, Request, Response, StatusCode, Uri, Version};
use hyper_util::rt::TokioExecutor;
use hyper_util::rt::TokioIo;
use hyper_util::rt::TokioTimer;
use hyper_util::server::conn::auto::Builder;
use std::convert::Infallible;
use std::str::FromStr;
use tokio::net::TcpStream;

type Error = Box<dyn std::error::Error + Send + Sync>;
type Body = BoxBody<Bytes, Error>;

pub(in crate::os::macos::net::proxy) async fn http(stream: TcpStream, state: State) -> Result<()> {
    let mut builder = Builder::new(TokioExecutor::new());
    if let Some(timeout) = state.timeout {
        builder.http1().timer(TokioTimer::new()).header_read_timeout(timeout);
    }
    builder
        .serve_connection_with_upgrades(
            TokioIo::new(stream),
            service_fn(move |request| {
                let state = state.clone();
                async move {
                    let request = match authorize(request, &state) {
                        Ok(request) => request,
                        Err(status) => return Ok(response(status)),
                    };
                    let mitm = state.mitm.clone();
                    let timeout = state.timeout;
                    let inner = service_fn(move |request| {
                        let state = state.clone();
                        async move {
                            Ok::<_, Infallible>(
                                forward(request, state)
                                    .await
                                    .unwrap_or_else(|_| response(StatusCode::BAD_GATEWAY)),
                            )
                        }
                    });
                    let call = MitmProxy::wrap_service(mitm, inner).call(request);
                    match timeout {
                        Some(timeout) => match tokio::time::timeout(timeout, call).await {
                            Ok(response) => response,
                            Err(_) => Ok(response(StatusCode::GATEWAY_TIMEOUT)),
                        },
                        None => call.await,
                    }
                }
            }),
        )
        .await
        .map_err(|error| anyhow::anyhow!(error.to_string()))?;
    Ok(())
}

fn authorize(
    mut request: Request<Incoming>,
    state: &State,
) -> Result<Request<Incoming>, StatusCode> {
    if !authenticate(&request, &state.credentials) {
        return Err(StatusCode::PROXY_AUTHENTICATION_REQUIRED);
    }
    let target = match *request.method() {
        Method::CONNECT => connect_target(request.uri()),
        _ => request_target(&request).map(|(target, port, _)| (target, port)),
    };
    let Ok((target, default_port)) = target else {
        return Err(StatusCode::BAD_REQUEST);
    };
    if !state.policy.allowed(&target.host, target.port.unwrap_or(default_port)) {
        return Err(StatusCode::FORBIDDEN);
    }
    request.headers_mut().remove(PROXY_AUTHORIZATION);
    Ok(request)
}

async fn forward(mut request: Request<Incoming>, state: State) -> Result<Response<Body>> {
    let (target, port, tls) = request_target(&request)?;
    let port = target.port.unwrap_or(port);
    if !state.policy.allowed(&target.host, port) {
        bail!("destination denied");
    }
    strip_hop_headers(request.headers_mut());
    request.headers_mut().insert(HOST, HeaderValue::from_str(&target.authority())?);
    *request.uri_mut() = target.uri(request.uri(), tls)?;
    *request.version_mut() = Version::HTTP_11;
    let mut response = state.client.request(request).await?;
    strip_hop_headers(response.headers_mut());
    Ok(response.map(|body| body.map_err(|e| -> Error { Box::new(e) }).boxed()))
}

fn request_target(request: &Request<Incoming>) -> Result<(Target, u16, bool)> {
    let authority = request
        .uri()
        .authority()
        .map(|a| a.as_str())
        .or_else(|| request.headers().get(HOST).and_then(|host| host.to_str().ok()))
        .ok_or_else(|| anyhow::anyhow!("request has no authority"))?;
    let port = Target::scheme_to_port(request.uri())?;
    let tls = Target::is_tls(request.uri());
    Ok((Target::parse(authority)?, port, tls))
}

fn connect_target(uri: &Uri) -> Result<(Target, u16)> {
    let target = Target::parse(
        uri.authority().ok_or_else(|| anyhow::anyhow!("CONNECT has no authority"))?.as_str(),
    )?;
    let port = Target::scheme_to_port(uri)?;
    Ok((target, port))
}

fn authenticate(request: &Request<Incoming>, credentials: &Credentials) -> bool {
    let Some(value) = request.headers().get(PROXY_AUTHORIZATION) else {
        return false;
    };
    let Ok(value) = value.to_str() else {
        return false;
    };
    let Some((scheme, encoded)) = value.split_once(' ') else {
        return false;
    };
    if !scheme.eq_ignore_ascii_case("basic") {
        return false;
    }
    let Ok(decoded) = STANDARD.decode(encoded) else {
        return false;
    };
    decoded.iter().position(|byte| *byte == b':').is_some_and(|separator| {
        credentials.matches(&decoded[..separator], &decoded[separator + 1..])
    })
}

fn strip_hop_headers(headers: &mut HeaderMap) {
    let named = headers
        .get_all(CONNECTION)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','))
        .filter_map(|name| HeaderName::from_str(name.trim()).ok())
        .collect::<Vec<_>>();
    for name in named {
        headers.remove(name);
    }
    headers.remove(PROXY_AUTHORIZATION);
    headers.remove(PROXY_AUTHENTICATE);
    headers.remove(CONNECTION);
    headers.remove(UPGRADE);
    headers.remove(TE);
    headers.remove(TRAILER);
    headers.remove(TRANSFER_ENCODING);
}

fn response(status: StatusCode) -> Response<Body> {
    let empty =
        || Full::new(Bytes::new()).map_err(|never: Infallible| -> Error { match never {} }).boxed();
    let mut response = Response::builder()
        .status(status)
        .header(CONTENT_LENGTH, 0)
        .body(empty())
        .unwrap_or_else(|_| Response::new(empty()));
    if status == StatusCode::PROXY_AUTHENTICATION_REQUIRED {
        response
            .headers_mut()
            .insert(PROXY_AUTHENTICATE, HeaderValue::from_static("Basic realm=\"sandbox\""));
    }
    response
}
