pub(in crate::blitz) fn domain_matches(request_domain: &str, cookie_domain: &str) -> bool {
    let request = request_domain.trim_start_matches('.').to_lowercase();
    let cookie = cookie_domain.trim_start_matches('.').to_lowercase();
    request == cookie || request.ends_with(&format!(".{cookie}"))
}
