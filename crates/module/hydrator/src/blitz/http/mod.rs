mod client;
mod cors;
mod document;
mod exchange;
mod options;
mod request;
mod subresource;

pub(in crate::blitz) use crate::blitz::http::client::Client;
pub(in crate::blitz) use crate::blitz::http::cors::{
    check_response, exposed_headers, preflight, requires_preflight,
};
pub(in crate::blitz) use crate::blitz::http::document::{
    FetchedDocument, decode_body, decode_text, fetch_document, fetch_script_body,
};
pub(in crate::blitz) use crate::blitz::http::exchange::{
    cookie_header, decompressed_body, is_client_hints_upgraded, redirect_switches_to_get,
    redirect_target, send_and_store_session, subresource_request_headers,
};
pub(in crate::blitz) use crate::blitz::http::options::FetchOptions;
pub(in crate::blitz) use crate::blitz::http::request::{header_value, request_once};
pub(in crate::blitz) use crate::blitz::http::subresource::{
    SubresourceRequest, SubresourceResponse, fetch_subresource,
};
