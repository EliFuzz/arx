use std::collections::HashSet;

static BLOCK_DOMAINS: phf::Set<&'static str> = include!(concat!(env!("OUT_DIR"), "/deny_list.rs"));

pub(in crate::blitz) fn is_blocked_host(host: &str, deny: &HashSet<Box<str>>) -> bool {
    let normalized = host.trim().trim_end_matches('.').to_ascii_lowercase();
    !normalized.is_empty()
        && (suffix_match(&normalized, |suffix| deny.contains(suffix))
            || suffix_match(&normalized, |suffix| BLOCK_DOMAINS.contains(suffix)))
}

fn suffix_match(host: &str, is_listed: impl Fn(&str) -> bool) -> bool {
    is_listed(host)
        || host.match_indices('.').any(|(dot_index, _)| is_listed(&host[dot_index + 1..]))
}
