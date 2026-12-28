use crate::blitz::csp::PolicySet;
use crate::blitz::net::{contains_insensitive, find_insensitive};

pub(in crate::blitz) fn collect_csp(headers: &[(String, String)], html: &str) -> PolicySet {
    let mut set = PolicySet::default();
    for (name, value) in headers {
        if name.eq_ignore_ascii_case("content-security-policy") {
            set.push_header(value);
        }
    }
    let scanned = &html[..html.floor_char_boundary(256 * 1024)];
    if let Some(head_end) = find_insensitive(scanned, "</head>") {
        collect_meta(&scanned[..head_end], &mut set);
    } else if scanned.len() == html.len() {
        collect_meta(scanned, &mut set);
    }
    set
}

fn collect_meta(head: &str, set: &mut PolicySet) {
    let mut pos = 0;
    while let Some(rel) = find_insensitive(&head[pos..], "<meta") {
        let tag_start = pos + rel;
        let tag_end = head[tag_start..].find('>').map(|idx| tag_start + idx).unwrap_or(head.len());
        let tag = &head[tag_start..tag_end];
        if contains_insensitive(tag, "http-equiv")
            && contains_insensitive(tag, "content-security-policy")
            && let Some(content) = attr_value(tag, "content")
        {
            set.push_meta(&content);
        }
        pos = tag_end + 1;
        if pos >= head.len() {
            break;
        }
    }
}

fn attr_value(tag: &str, attr: &str) -> Option<String> {
    let mut search = 0;
    while let Some(rel) = find_insensitive(&tag[search..], attr) {
        let pos = search + rel;
        let boundary = tag[..pos].chars().next_back().is_none_or(|c| c.is_whitespace());
        let assigned = tag[pos + attr.len()..].trim_start().strip_prefix('=');
        if let Some(value) = assigned.filter(|_| boundary) {
            let value = value.trim_start();
            let quote = value.chars().next()?;
            if quote == '"' || quote == '\'' {
                return value[1..].split(quote).next().map(str::to_owned);
            }
            return value.split([' ', '\t', '\n', '\r', '>']).next().map(str::to_owned);
        }
        search = pos + attr.len();
        if search >= tag.len() {
            break;
        }
    }
    None
}
