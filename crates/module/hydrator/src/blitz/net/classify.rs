use crate::blitz::cookies::{parse_http_date, unix_now};
use crate::blitz::http::header_value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::blitz) enum ChallengeVerdict {
    Pass,
    RenderIncomplete,
    EdgeBlock,
    SensorFail,
    ChallengeIncomplete,
}

impl ChallengeVerdict {
    pub(in crate::blitz) fn is_challenge(self) -> bool {
        matches!(self, Self::EdgeBlock | Self::SensorFail | Self::ChallengeIncomplete)
    }
}

const INTERSTITIAL_MAX_BYTES: usize = 30 * 1024;
const BLOCKED_WORD_MAX_BYTES: usize = 5 * 1024;
const THIN_BODY_MAX_BYTES: usize = 1000;
const SENSOR_SPLIT_BYTES: usize = 50 * 1024;

const MANAGED_CHALLENGE_MARKERS: &[&str] = &["cf-browser-verification", "_cf_chl_opt"];

const UNAMBIGUOUS_MARKERS: &[&str] = &["/_sec/cp_challenge", "ddcaptchaencoded"];

const AWSWAF_MARKERS: &[&str] = &["gokuprops", "awswafcookiedomainlist"];
const AWSWAF_ACTIVE_LOADER: &[&str] =
    &["token.awswaf.com", "awswafintegration", "checkforcerefresh"];

const SMALL_BODY_MARKERS: &[&str] = &[
    "just a moment",
    "checking your browser",
    "captcha-delivery.com",
    "press &amp; hold",
    "pardon our interruption",
    "_abck",
    "_kpsdk",
    "ips.js",
    "_pxhd",
    "px-captcha",
    "403 forbidden",
    "access denied",
];

const SENSOR_COSIGNAL: &[&str] = &[
    "sensor_data",
    "bm-verify",
    "sec-if-cpt-container",
    "sec-cpt-if",
    "/_sec/cp_challenge",
    "pardon our interruption",
];

const INTERACTIVE_COSIGNAL: &[&str] = &[
    "api2/bframe",
    "api2/anchor",
    "hcaptcha.com",
    "cf-turnstile",
    "challenges.cloudflare.com/turnstile",
    "i'm not a robot",
    "\u{2019}m not a robot",
    "verify you are human",
    "are you a robot",
    "select all images",
    "recaptcha challenge",
];

pub(in crate::blitz) fn contains_insensitive(haystack: &str, needle: &str) -> bool {
    find_insensitive(haystack, needle).is_some()
}

pub(in crate::blitz) fn find_insensitive(haystack: &str, needle: &str) -> Option<usize> {
    if needle.is_empty() || needle.len() > haystack.len() {
        return None;
    }
    haystack
        .as_bytes()
        .windows(needle.len())
        .position(|window| window.eq_ignore_ascii_case(needle.as_bytes()))
}

fn contains_any_insensitive(haystack: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| contains_insensitive(haystack, needle))
}

fn has_small_body_marker(body: &str) -> bool {
    contains_any_insensitive(body, SMALL_BODY_MARKERS)
        || (contains_insensitive(body, "akam/13")
            && contains_any_insensitive(body, SENSOR_COSIGNAL))
        || (contains_insensitive(body, "captcha")
            && contains_any_insensitive(body, INTERACTIVE_COSIGNAL))
}

pub(in crate::blitz) fn engine_classify(body: &str) -> ChallengeVerdict {
    let length = body.len();
    let is_managed = contains_any_insensitive(body, MANAGED_CHALLENGE_MARKERS);
    let is_challenge = is_managed
        || contains_any_insensitive(body, UNAMBIGUOUS_MARKERS)
        || (contains_any_insensitive(body, AWSWAF_MARKERS)
            && contains_any_insensitive(body, AWSWAF_ACTIVE_LOADER))
        || (length < INTERSTITIAL_MAX_BYTES && has_small_body_marker(body))
        || (length < BLOCKED_WORD_MAX_BYTES && contains_insensitive(body, "blocked"));
    match (is_challenge, length) {
        (true, length) if length < SENSOR_SPLIT_BYTES => ChallengeVerdict::EdgeBlock,
        (true, _) if is_managed => ChallengeVerdict::ChallengeIncomplete,
        (true, _) => ChallengeVerdict::SensorFail,
        (false, length) if length < THIN_BODY_MAX_BYTES => ChallengeVerdict::RenderIncomplete,
        (false, _) => ChallengeVerdict::Pass,
    }
}

pub(in crate::blitz) fn is_challenged_response(status: u16, headers: &[(String, String)]) -> bool {
    matches!(status, 401 | 403 | 429 | 503)
        || header_value(headers, "cf-mitigated")
            .is_some_and(|value| value.trim().eq_ignore_ascii_case("challenge"))
}

pub(in crate::blitz) fn retry_after_secs(headers: &[(String, String)]) -> Option<u64> {
    let raw = header_value(headers, "retry-after")?.trim();
    raw.parse()
        .ok()
        .or_else(|| parse_http_date(raw).map(|timestamp| timestamp.saturating_sub(unix_now())))
}

pub(in crate::blitz) fn body_has_challenge_marker(body: &str) -> bool {
    engine_classify(body).is_challenge()
}

pub(in crate::blitz) fn is_interstitial_challenge(html: &str) -> bool {
    html.len() < 50_000
        && html.contains("captcha-delivery.com")
        && (html.len() < 8_000
            || ["'cid'", "\"cid\"", "'rt'", "\"rt\"", "dd={", "interstitial"]
                .iter()
                .any(|marker| html.contains(marker)))
}

pub(in crate::blitz) fn is_interstitial_solved(cookies: &str, body: &str) -> bool {
    cookies.contains("datadome=") && !is_interstitial_challenge(body)
}

pub(in crate::blitz) fn is_seccpt_solved(cookies: &str, body: &str) -> bool {
    cookies.contains("sec_cpt=")
        && cookies.contains("~3~")
        && !body.contains("sec-if-cpt-container")
        && !body.contains("sec-cpt-if")
}

pub(in crate::blitz) fn is_awswaf_challenge(html: &str) -> bool {
    html.len() < 4096 && html.contains("AwsWafIntegration") && html.contains("gokuProps")
}

pub(in crate::blitz) fn is_awswaf_solved(cookies: &str, body: &str) -> bool {
    cookies.contains("aws-waf-token=") && !is_awswaf_challenge(body)
}
