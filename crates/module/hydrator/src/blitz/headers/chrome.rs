use crate::blitz::UserAgent;
use crate::blitz::headers::{accept_language, is_mobile, owned_headers};

pub(in crate::blitz) fn chrome_headers(
    profile: &UserAgent,
    high_entropy: bool,
) -> Vec<(String, String)> {
    let mobile = is_mobile(profile);
    let mut headers = vec![
        ("sec-ch-ua", sec_ch_ua(profile)),
        ("sec-ch-ua-mobile", flag(mobile)),
        ("sec-ch-ua-platform", format!("\"{}\"", profile.os_name)),
    ];
    if high_entropy {
        let version = &profile.browser_version;
        headers.extend([
            ("sec-ch-ua-arch", format!("\"{}\"", profile.cpu_architecture)),
            ("sec-ch-ua-bitness", format!("\"{}\"", profile.cpu_bitness)),
            (
                "sec-ch-ua-full-version-list",
                format!(
                    "\"Google Chrome\";v=\"{version}\", \"Not.A/Brand\";v=\"8.0.0.0\", \"Chromium\";v=\"{version}\""
                ),
            ),
            ("sec-ch-ua-full-version", format!("\"{version}\"")),
            ("sec-ch-ua-model", format!("\"{}\"", profile.ua_model)),
            (
                "sec-ch-ua-platform-version",
                format!("\"{}\"", platform_version(&profile.os_name, &profile.os_version)),
            ),
            ("sec-ch-ua-wow64", flag(profile.ua_wow64)),
            ("sec-ch-ua-form-factors", if mobile { "\"Mobile\"" } else { "\"Desktop\"" }.into()),
            ("sec-ch-device-memory", quantize_memory(f64::from(profile.device_memory)).to_string()),
        ]);
    }
    headers.extend([
        ("upgrade-insecure-requests", "1".into()),
        ("user-agent", profile.user_agent.clone()),
        ("accept", "text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,image/apng,*/*;q=0.8,application/signed-exchange;v=b3;q=0.7".into()),
        ("sec-fetch-site", "none".into()),
        ("sec-fetch-mode", "navigate".into()),
        ("sec-fetch-user", "?1".into()),
        ("sec-fetch-dest", "document".into()),
        ("accept-encoding", "gzip, deflate, br, zstd".into()),
        ("accept-language", accept_language(&profile.languages, &profile.browser_name)),
        ("priority", "u=0, i".into()),
    ]);
    owned_headers(headers)
}

fn flag(enabled: bool) -> String {
    if enabled { "?1" } else { "?0" }.to_owned()
}

fn sec_ch_ua(profile: &UserAgent) -> String {
    let major = profile.browser_version.split('.').next().unwrap_or("148");
    format!("\"Google Chrome\";v=\"{major}\", \"Not.A/Brand\";v=\"8\", \"Chromium\";v=\"{major}\"")
}

pub(in crate::blitz) fn quantize_memory(gb: f64) -> f64 {
    const SPEC: [f64; 6] = [0.25, 0.5, 1.0, 2.0, 4.0, 8.0];
    SPEC.into_iter().rev().find(|value| *value <= gb).unwrap_or(SPEC[0])
}

pub(in crate::blitz) fn platform_version(os_name: &str, os_version: &str) -> String {
    if os_version.split('.').count() >= 3 {
        return os_version.to_owned();
    }
    match os_name {
        "Linux" => String::new(),
        "Windows" | "macOS" | "Android" => {
            match os_version.split('.').collect::<Vec<_>>().as_slice() {
                [major] => format!("{major}.0.0"),
                [major, minor] => format!("{major}.{minor}.0"),
                _ => os_version.to_owned(),
            }
        }
        _ => os_version.to_owned(),
    }
}
