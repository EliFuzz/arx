pub(in crate::blitz) fn default_path(request_path: &str) -> String {
    match request_path.rfind('/') {
        Some(index) if index > 0 && request_path.starts_with('/') => {
            request_path[..index].to_owned()
        }
        _ => "/".to_owned(),
    }
}

pub(in crate::blitz) fn path_matches(request_path: &str, cookie_path: &str) -> bool {
    request_path == cookie_path
        || (request_path.starts_with(cookie_path)
            && (cookie_path.ends_with('/')
                || request_path.as_bytes().get(cookie_path.len()) == Some(&b'/')))
}
