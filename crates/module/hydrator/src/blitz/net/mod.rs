mod classify;
mod compression;
mod h1;
mod h1_body;
mod h2;
mod limits;
mod pool;
mod proxy;
mod proxy_handshake;
mod tcp;

pub(in crate::blitz) use crate::blitz::cookies::CookieJar;
pub(in crate::blitz) use crate::blitz::csp::collect_csp;
pub(in crate::blitz) use crate::blitz::headers::{
    is_script_forbidden, nav_headers_for_url, set_header, subresource_headers_for_url,
};
pub(in crate::blitz) use crate::blitz::net::classify::{
    ChallengeVerdict, body_has_challenge_marker, contains_insensitive, engine_classify,
    find_insensitive, is_awswaf_solved, is_challenged_response, is_interstitial_solved,
    is_seccpt_solved, retry_after_secs,
};
pub(in crate::blitz) use crate::blitz::net::compression::decompress;
pub(in crate::blitz) use crate::blitz::net::h1::{
    IoStream, RawResponse, send_request as h1_request,
};
pub(in crate::blitz) use crate::blitz::net::h2::{
    handshake as h2_handshake, send_request as h2_request,
};
pub(in crate::blitz) use crate::blitz::net::limits::{LimitExceeded, ResponseLimit};
pub(in crate::blitz) use crate::blitz::net::pool::ConnectionPool;
pub(in crate::blitz) use crate::blitz::net::proxy::{ProxyConfig, connect as connect_proxy};
pub(in crate::blitz) use crate::blitz::net::tcp::{
    DnsCache, connect_via_proxy, connect_with_cache, resolve_filtered,
};
pub(in crate::blitz) use crate::blitz::tls::{chrome_connector, connect_tls, negotiated_alpn};
