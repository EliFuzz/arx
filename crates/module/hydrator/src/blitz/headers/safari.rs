use crate::blitz::UserAgent;
use crate::blitz::headers::{accept_language, owned_headers};

pub(in crate::blitz) fn safari_headers(profile: &UserAgent) -> Vec<(String, String)> {
    owned_headers([
        ("sec-fetch-dest", "document".into()),
        ("user-agent", profile.user_agent.clone()),
        ("accept", "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8".into()),
        ("sec-fetch-site", "none".into()),
        ("sec-fetch-mode", "navigate".into()),
        ("accept-language", accept_language(&profile.languages, &profile.browser_name)),
        ("priority", "u=0, i".into()),
        ("accept-encoding", "gzip, deflate, br".into()),
    ])
}
