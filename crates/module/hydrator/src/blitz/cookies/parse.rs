use crate::blitz::cookies::{default_path, domain_matches, parse_http_date, unix_now};

#[derive(Debug, Clone)]
pub(in crate::blitz) struct Cookie {
    pub(in crate::blitz) name: String,
    pub(in crate::blitz) value: String,
    pub(in crate::blitz) path: String,
    pub(in crate::blitz) domain: Option<String>,
    pub(in crate::blitz) secure: bool,
    pub(in crate::blitz) http_only: bool,
    pub(in crate::blitz) expires: Option<u64>,
}

pub(in crate::blitz) fn parse_set_cookie(
    header: &str,
    request_domain: &str,
    request_path: &str,
) -> Option<Cookie> {
    let mut parts = header.split(';');
    let (name, value) = parts.next()?.trim().split_once('=')?;
    let name = name.trim().to_owned();
    let value = value.trim().to_owned();
    if name.is_empty() {
        return None;
    }
    let mut path: Option<String> = None;
    let mut domain: Option<String> = None;
    let mut secure = false;
    let mut http_only = false;
    let mut max_age: Option<i64> = None;
    let mut expires_str: Option<String> = None;

    for attribute in parts {
        let attribute = attribute.trim();
        let (attribute_name, attribute_value) = attribute
            .split_once('=')
            .map(|(name, value)| (name.trim().to_lowercase(), Some(value.trim())))
            .unwrap_or_else(|| (attribute.to_lowercase(), None));

        match attribute_name.as_str() {
            "path" => path = attribute_value.map(str::to_owned),
            "max-age" => max_age = attribute_value.and_then(|value| value.parse().ok()),
            "expires" => expires_str = attribute_value.map(str::to_owned),
            "domain" => {
                let value =
                    attribute_value.unwrap_or_default().trim_start_matches('.').to_lowercase();
                if value.is_empty() {
                    continue;
                }
                if !domain_matches(request_domain, &value) {
                    return None;
                }
                domain = Some(value);
            }
            "secure" => secure = true,
            "httponly" => http_only = true,
            _ => {}
        }
    }

    let expires = match max_age {
        Some(max_age) => Some((unix_now() as i64 + max_age).max(0) as u64),
        None => expires_str.and_then(|value| parse_http_date(&value)),
    };

    Some(Cookie {
        name,
        value,
        path: path.unwrap_or_else(|| default_path(request_path)),
        domain,
        secure,
        http_only,
        expires,
    })
}
