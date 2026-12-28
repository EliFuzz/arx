use crate::blitz::UserAgent;
use crate::blitz::headers::{
    apply_region_accept_language, chrome_headers, firefox_headers, safari_headers,
};

pub(in crate::blitz) fn nav_headers_upgraded(
    profile: &UserAgent,
    upgraded: bool,
) -> Vec<(String, String)> {
    match profile.browser_name.as_str() {
        "Firefox" => firefox_headers(profile),
        "Safari" => safari_headers(profile),
        _ => chrome_headers(profile, upgraded),
    }
}

pub(in crate::blitz) fn nav_headers_for_url(
    profile: &UserAgent,
    url: &str,
    upgraded: bool,
) -> Vec<(String, String)> {
    let mut headers = nav_headers_upgraded(profile, upgraded);
    apply_region_accept_language(&mut headers, url, &profile.browser_name);
    headers
}
