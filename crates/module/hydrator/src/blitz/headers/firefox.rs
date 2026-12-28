use crate::blitz::UserAgent;
use crate::blitz::headers::{accept_language, owned_headers};

pub(in crate::blitz) fn firefox_headers(profile: &UserAgent) -> Vec<(String, String)> {
    owned_headers([
        ("user-agent", profile.user_agent.clone()),
        ("accept", "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8".into()),
        ("accept-language", accept_language(&profile.languages, &profile.browser_name)),
        ("accept-encoding", "gzip, deflate, br, zstd".into()),
        ("upgrade-insecure-requests", "1".into()),
        ("sec-fetch-dest", "document".into()),
        ("sec-fetch-mode", "navigate".into()),
        ("sec-fetch-site", "none".into()),
        ("sec-fetch-user", "?1".into()),
    ])
}
