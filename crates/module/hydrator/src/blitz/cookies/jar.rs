use crate::blitz::cookies::{Cookie, domain_matches, parse_set_cookie, path_matches, unix_now};
use std::collections::HashMap;
use url::Url;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Caller {
    Network,
    Script,
}

#[derive(Debug, Clone, Default)]
pub(in crate::blitz) struct CookieJar {
    cookies: HashMap<String, Vec<Cookie>>,
}

impl CookieJar {
    pub(in crate::blitz) fn new() -> Self {
        Self::default()
    }

    pub(in crate::blitz) fn set_cookies(&mut self, url: &Url, set_cookie_headers: &[&str]) {
        for header in set_cookie_headers {
            self.store(url, header, Caller::Network);
        }
    }

    pub(in crate::blitz) fn set_script_cookie(&mut self, url: &Url, cookie: &str) {
        self.store(url, cookie, Caller::Script);
    }

    pub(in crate::blitz) fn cookies_for(&mut self, url: &Url) -> Option<String> {
        self.matching(url, Caller::Network)
    }

    pub(in crate::blitz) fn script_cookies_for(&mut self, url: &Url) -> Option<String> {
        self.matching(url, Caller::Script)
    }

    fn store(&mut self, url: &Url, header: &str, caller: Caller) {
        let Some(request_domain) = url.host_str().map(str::to_lowercase) else {
            return;
        };
        let Some(cookie) = parse_set_cookie(header, &request_domain, url.path()) else {
            return;
        };
        if caller == Caller::Script
            && (cookie.http_only || cookie.secure && url.scheme() != "https")
        {
            return;
        }

        let store_domain = match &cookie.domain {
            Some(domain) if domain_matches(&request_domain, domain) => domain.clone(),
            _ => request_domain,
        };

        let bucket = self.cookies.entry(store_domain.clone()).or_default();
        let is_replaced =
            |existing: &Cookie| existing.name == cookie.name && existing.path == cookie.path;
        if caller == Caller::Script
            && bucket.iter().any(|existing| existing.http_only && is_replaced(existing))
        {
            return;
        }
        bucket.retain(|existing| !is_replaced(existing));

        if cookie.expires.is_some_and(|expires| expires <= unix_now()) {
            if bucket.is_empty() {
                self.cookies.remove(&store_domain);
            }
            return;
        }
        bucket.push(cookie);
    }

    fn matching(&mut self, url: &Url, caller: Caller) -> Option<String> {
        let request_domain = url.host_str()?.to_lowercase();
        let request_domain = request_domain.as_str();
        let request_path = url.path();
        let is_secure = url.scheme() == "https";

        self.evict_expired(unix_now());

        let pairs: Vec<String> = self
            .cookies
            .iter()
            .filter(|(stored_domain, _)| domain_matches(request_domain, stored_domain))
            .flat_map(|(stored_domain, cookies)| {
                cookies.iter().filter(move |cookie| {
                    (cookie.domain.is_some() || request_domain == stored_domain.as_str())
                        && (is_secure || !cookie.secure)
                        && !(cookie.http_only && caller == Caller::Script)
                        && path_matches(request_path, &cookie.path)
                })
            })
            .map(|cookie| format!("{}={}", cookie.name, cookie.value))
            .collect();

        (!pairs.is_empty()).then(|| pairs.join("; "))
    }

    fn evict_expired(&mut self, now: u64) {
        self.cookies.retain(|_, cookies| {
            cookies.retain(|cookie| cookie.expires.is_none_or(|expires| expires > now));
            !cookies.is_empty()
        });
    }
}
