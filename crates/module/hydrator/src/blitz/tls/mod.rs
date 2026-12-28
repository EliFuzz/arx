mod arms;
mod connector;

pub(in crate::blitz) use crate::blitz::tls::arms::{
    ALPN_PROTOS, FIREFOX_DELEGATED_CREDENTIALS, FIREFOX_RECORD_SIZE_LIMIT, HTTP1_ALPN_PROTOS,
    is_firefox, is_ios, shuffled_chrome_extension_permutation, tls_arm,
};
pub(in crate::blitz) use crate::blitz::tls::connector::{
    chrome_connector, connect_tls, negotiated_alpn,
};
