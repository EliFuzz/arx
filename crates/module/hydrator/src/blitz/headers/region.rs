use url::Url;

pub(in crate::blitz) fn accept_language(languages: &[String], browser: &str) -> String {
    let (first_quality, quality_step) = if browser == "Firefox" { (0.5, 0.2) } else { (0.9, 0.1) };
    let Some((primary, rest)) = languages.split_first() else {
        return format!("en-US,en;q={first_quality:.1}");
    };
    let mut parts = vec![primary.clone()];
    for (index, language) in rest.iter().enumerate() {
        let quality = first_quality - index as f64 * quality_step;
        if quality <= 0.0 {
            break;
        }
        parts.push(format!("{language};q={quality:.1}"));
    }
    parts.join(",")
}

pub(in crate::blitz) fn region_languages_for_url(url: &str) -> Option<Vec<String>> {
    let host = Url::parse(url).ok()?.host_str()?.to_ascii_lowercase();
    let host = host.trim_start_matches("www.");
    let tld = &host[host.rfind('.')?..];
    let langs: &[&str] = match tld {
        ".fr" => &["fr-FR", "fr", "en-US", "en"],
        ".de" => &["de-DE", "de", "en-US", "en"],
        ".jp" => &["ja-JP", "ja", "en-US", "en"],
        ".it" => &["it-IT", "it", "en-US", "en"],
        ".es" => &["es-ES", "es", "en-US", "en"],
        ".nl" => &["nl-NL", "nl", "en-US", "en"],
        ".pl" => &["pl-PL", "pl", "en-US", "en"],
        ".se" => &["sv-SE", "sv", "en-US", "en"],
        ".no" => &["nb-NO", "no", "en-US", "en"],
        ".dk" => &["da-DK", "da", "en-US", "en"],
        ".fi" => &["fi-FI", "fi", "en-US", "en"],
        ".pt" => &["pt-PT", "pt", "en-US", "en"],
        ".br" => &["pt-BR", "pt", "en-US", "en"],
        ".mx" => &["es-MX", "es", "en-US", "en"],
        ".tr" => &["tr-TR", "tr", "en-US", "en"],
        ".cn" => &["zh-CN", "zh", "en-US", "en"],
        ".ru" => &["ru-RU", "ru", "en-US", "en"],
        ".kr" => &["ko-KR", "ko", "en-US", "en"],
        ".tw" => &["zh-TW", "zh", "en-US", "en"],
        ".vn" => &["vi-VN", "vi", "en-US", "en"],
        _ => return None,
    };
    Some(langs.iter().map(|s| s.to_string()).collect())
}

pub(in crate::blitz) fn apply_region_accept_language(
    headers: &mut [(String, String)],
    url: &str,
    browser: &str,
) {
    let Some(langs) = region_languages_for_url(url) else { return };
    let value = accept_language(&langs, browser);
    if let Some((_, existing)) =
        headers.iter_mut().find(|(name, _)| name.eq_ignore_ascii_case("accept-language"))
    {
        *existing = value;
    }
}
