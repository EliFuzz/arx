use crate::blitz::net::set_header;
use anyhow::{Result, anyhow};
use serde::Deserialize;
use url::Url;

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(in crate::blitz) struct FetchOptions {
    pub(in crate::blitz) credentials: Option<String>,
    pub(in crate::blitz) mode: Option<String>,
    pub(in crate::blitz) redirect: Option<String>,
    pub(in crate::blitz) cache: Option<String>,
    pub(in crate::blitz) referrer: Option<String>,
}

impl FetchOptions {
    pub(in crate::blitz) fn sends_credentials(&self, same_origin: bool) -> bool {
        match self.credentials.as_deref() {
            Some("include") => true,
            Some("omit") => false,
            _ => same_origin,
        }
    }

    pub(in crate::blitz) fn cache_headers(&self) -> Vec<(String, String)> {
        match self.cache.as_deref() {
            Some("no-store" | "reload" | "no-cache") => vec![
                ("cache-control".to_owned(), "no-cache".to_owned()),
                ("pragma".to_owned(), "no-cache".to_owned()),
            ],
            _ => Vec::new(),
        }
    }

    pub(in crate::blitz) fn check_target(&self, url: &Url, page_url: &Url) -> Result<()> {
        if self.mode.as_deref() == Some("same-origin") && url.origin() != page_url.origin() {
            return Err(anyhow!("cross-origin request blocked by same-origin mode"));
        }
        Ok(())
    }

    pub(in crate::blitz) fn follows_redirect(&self) -> Result<bool> {
        match self.redirect.as_deref() {
            Some("error") => Err(anyhow!("unexpected redirect")),
            Some("manual") => Ok(false),
            _ => Ok(true),
        }
    }

    pub(in crate::blitz) fn apply_headers(
        &self,
        headers: &mut Vec<(String, String)>,
        page_url: &Url,
    ) -> Result<()> {
        set_header(headers, "sec-fetch-mode", self.mode.as_deref().unwrap_or("cors"));
        match self.referrer.as_deref() {
            None | Some("about:client") => {}
            Some("") => headers.retain(|(name, _)| name != "referer"),
            Some(referrer) => {
                let referrer = page_url.join(referrer)?;
                if referrer.origin() != page_url.origin() {
                    return Err(anyhow!("referrer must be same-origin with the page"));
                }
                set_header(headers, "referer", referrer.as_str());
            }
        }
        Ok(())
    }
}
