use crate::blitz::UserAgent;
use serde_json::json;

pub(in crate::blitz) fn profile_init_script(profile: &UserAgent) -> String {
    let profile = json!({
        "navigator": {
            "userAgent": profile.user_agent,
            "platform": profile.platform,
            "language": profile.language,
            "languages": profile.languages,
        },
        "window": {
            "innerWidth": profile.inner_width,
            "innerHeight": profile.inner_height,
        },
        "media": {
            "prefers-color-scheme": "light",
        },
    });
    format!("globalThis.__cfProfile={profile};")
}
