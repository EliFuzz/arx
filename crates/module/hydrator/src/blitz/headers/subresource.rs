use crate::blitz::UserAgent;
use crate::blitz::headers::{apply_region_accept_language, nav_headers_upgraded};
use http::Method;
use psl::domain_str;
use url::{Host, Url};

const SCRIPT_FORBIDDEN_HEADERS: [&str; 8] = [
    "accept-encoding",
    "connection",
    "content-length",
    "cookie",
    "host",
    "origin",
    "referer",
    "user-agent",
];
const REQUEST_BODY_HEADERS: [&str; 4] =
    ["content-encoding", "content-language", "content-location", "content-type"];
const SCRIPT_FORBIDDEN_PREFIXES: [&str; 2] = ["sec-", "proxy-"];

pub(in crate::blitz) fn subresource_headers_for_url(
    profile: &UserAgent,
    url: &Url,
    page_url: &Url,
    method: &Method,
    upgraded: bool,
    script_headers: &[(String, String)],
) -> Vec<(String, String)> {
    let mut headers = nav_headers_upgraded(profile, upgraded);
    headers.retain(|(name, _)| name != "upgrade-insecure-requests" && name != "sec-fetch-user");
    apply_region_accept_language(&mut headers, url.as_str(), &profile.browser_name);
    let same_origin = url.origin() == page_url.origin();
    set_header(&mut headers, "accept", "*/*");
    set_header(&mut headers, "sec-fetch-site", fetch_site(url, page_url, same_origin));
    set_header(&mut headers, "sec-fetch-mode", "cors");
    set_header(&mut headers, "sec-fetch-dest", "empty");
    if let Some((_, priority)) = headers.iter_mut().find(|(name, _)| name == "priority") {
        *priority = "u=1, i".to_owned();
    }
    if !same_origin || (method != Method::GET && method != Method::HEAD) {
        set_header(&mut headers, "origin", &page_url.origin().ascii_serialization());
    }
    set_header(&mut headers, "referer", &referer(page_url, same_origin));
    for (name, value) in script_headers {
        let name = name.to_ascii_lowercase();
        if !is_script_forbidden(&name) {
            set_header(&mut headers, &name, value);
        }
    }
    headers
}

pub(in crate::blitz) fn script_headers_for_url(
    profile: &UserAgent,
    url: &Url,
    page_url: &Url,
    upgraded: bool,
) -> Vec<(String, String)> {
    let mut headers =
        subresource_headers_for_url(profile, url, page_url, &Method::GET, upgraded, &[]);
    headers.retain(|(name, _)| name != "origin");
    set_header(&mut headers, "sec-fetch-mode", "no-cors");
    set_header(&mut headers, "sec-fetch-dest", "script");
    if let Some((_, priority)) = headers.iter_mut().find(|(name, _)| name == "priority") {
        *priority = "u=2".to_owned();
    }
    headers
}

pub(in crate::blitz) fn owned_headers(
    headers: impl IntoIterator<Item = (&'static str, String)>,
) -> Vec<(String, String)> {
    headers.into_iter().map(|(name, value)| (name.to_owned(), value)).collect()
}

pub(in crate::blitz) fn set_header(headers: &mut Vec<(String, String)>, name: &str, value: &str) {
    match headers.iter_mut().find(|(existing, _)| existing == name) {
        Some((_, existing_value)) => *existing_value = value.to_owned(),
        None => headers.push((name.to_owned(), value.to_owned())),
    }
}

pub(in crate::blitz) fn is_script_forbidden(name: &str) -> bool {
    SCRIPT_FORBIDDEN_HEADERS.contains(&name)
        || SCRIPT_FORBIDDEN_PREFIXES.iter().any(|prefix| name.starts_with(prefix))
}

pub(in crate::blitz) fn strip_redirect_headers(
    headers: &mut Vec<(String, String)>,
    from: &Url,
    to: &Url,
    drops_body: bool,
) {
    let cross_origin = from.origin() != to.origin();
    headers.retain(|(name, _)| {
        let name = name.to_ascii_lowercase();
        let leaks_credentials = cross_origin && name == "authorization";
        let describes_dropped_body = drops_body && REQUEST_BODY_HEADERS.contains(&name.as_str());
        !leaks_credentials && !describes_dropped_body
    });
}

pub(in crate::blitz) fn fetch_site(url: &Url, page_url: &Url, same_origin: bool) -> &'static str {
    if same_origin {
        "same-origin"
    } else if site(url) == site(page_url) {
        "same-site"
    } else {
        "cross-site"
    }
}

fn site(url: &Url) -> (&str, &str) {
    let host = match url.host() {
        Some(Host::Domain(domain)) => domain_str(domain).unwrap_or(domain),
        _ => url.host_str().unwrap_or_default(),
    };
    (url.scheme(), host)
}

pub(in crate::blitz) fn referer(page_url: &Url, same_origin: bool) -> String {
    if !same_origin {
        return format!("{}/", page_url.origin().ascii_serialization());
    }
    let mut full = page_url.clone();
    full.set_fragment(None);
    full.into()
}
