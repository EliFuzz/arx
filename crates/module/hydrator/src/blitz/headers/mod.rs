mod chrome;
mod dispatch;
mod firefox;
mod region;
mod safari;
mod site;
mod subresource;

pub(in crate::blitz) use crate::blitz::headers::chrome::chrome_headers;
pub(in crate::blitz) use crate::blitz::headers::dispatch::{
    nav_headers_for_url, nav_headers_upgraded,
};
pub(in crate::blitz) use crate::blitz::headers::firefox::firefox_headers;
pub(in crate::blitz) use crate::blitz::headers::region::{
    accept_language, apply_region_accept_language,
};
pub(in crate::blitz) use crate::blitz::headers::safari::safari_headers;
pub(in crate::blitz) use crate::blitz::headers::site::is_mobile;
pub(in crate::blitz) use crate::blitz::headers::subresource::{
    is_script_forbidden, owned_headers, script_headers_for_url, set_header, strip_redirect_headers,
    subresource_headers_for_url,
};
