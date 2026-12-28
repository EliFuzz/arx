use crate::blitz::csp::{CheckCtx, Directive, HostPattern, HostSource, PortPattern, Source};
use percent_encoding::percent_decode_str;
use url::Url;

const NETWORK_SCHEMES: [&str; 5] = ["http", "https", "ws", "wss", "ftp"];
const SCHEME_UPGRADES: [(&str, &str); 5] =
    [("http", "https"), ("ws", "wss"), ("ws", "http"), ("ws", "https"), ("wss", "https")];

pub(in crate::blitz) fn match_sources(sources: &[Source], ctx: &CheckCtx<'_>) -> bool {
    match ctx.inline_source {
        Some(text) => match_inline(sources, ctx, text),
        None => match_url(sources, ctx),
    }
}

fn match_inline(sources: &[Source], ctx: &CheckCtx<'_>, text: &str) -> bool {
    let attribute = ctx.directive == Directive::ScriptSrcAttr;
    let nonce_matches = !attribute && has_matching_nonce(sources, ctx);
    let hash_matches = sources.iter().any(|source| match source {
        Source::Hash(algorithm, digest) => algorithm.digest_base64(text) == *digest,
        _ => false,
    });
    if nonce_matches || (hash_matches && (!attribute || sources.contains(&Source::UnsafeHashes))) {
        return true;
    }
    let strict = strict_dynamic(sources, ctx);
    if strict && !attribute && !ctx.parser_inserted {
        return true;
    }
    let nonce_or_hash_present = !attribute
        && sources.iter().any(|source| matches!(source, Source::Nonce(_) | Source::Hash(..)));
    sources.contains(&Source::UnsafeInline) && !strict && !nonce_or_hash_present
}

fn strict_dynamic(sources: &[Source], ctx: &CheckCtx<'_>) -> bool {
    ctx.directive.is_script() && sources.contains(&Source::StrictDynamic)
}

fn match_url(sources: &[Source], ctx: &CheckCtx<'_>) -> bool {
    if ctx.directive.is_script() {
        if has_matching_nonce(sources, ctx) {
            return true;
        }
        if strict_dynamic(sources, ctx) {
            return !ctx.parser_inserted;
        }
    }
    sources.iter().any(|source| match_url_source(source, ctx))
}

fn has_matching_nonce(sources: &[Source], ctx: &CheckCtx<'_>) -> bool {
    sources
        .iter()
        .any(|source| matches!(source, Source::Nonce(nonce) if Some(nonce.as_str()) == ctx.nonce))
}

fn match_url_source(source: &Source, ctx: &CheckCtx<'_>) -> bool {
    match source {
        Source::All => {
            NETWORK_SCHEMES.contains(&ctx.url.scheme())
                || ctx.url.scheme() == ctx.page_origin.scheme()
        }
        Source::Self_ => {
            scheme_matches(ctx.page_origin.scheme(), ctx.url.scheme())
                && ctx.url.host_str() == ctx.page_origin.host_str()
                && ctx.url.port_or_known_default() == ctx.page_origin.port_or_known_default()
        }
        Source::Scheme(scheme) => scheme_matches(scheme, ctx.url.scheme()),
        Source::Host(host_source) => match_host_source(host_source, ctx),
        _ => false,
    }
}

fn scheme_matches(source_scheme: &str, url_scheme: &str) -> bool {
    source_scheme == url_scheme
        || SCHEME_UPGRADES.iter().any(|(from, to)| *from == source_scheme && *to == url_scheme)
}

fn match_host_source(source: &HostSource, ctx: &CheckCtx<'_>) -> bool {
    let scheme = source.scheme.as_deref().unwrap_or_else(|| ctx.page_origin.scheme());
    scheme_matches(scheme, ctx.url.scheme())
        && match_host(&source.host, ctx.url)
        && match_port(source.port.as_ref(), ctx.url)
        && (ctx.after_redirect || match_path(source.path.as_deref(), ctx.url))
}

fn match_host(pattern: &HostPattern, url: &Url) -> bool {
    let Some(host) = url.host_str() else { return false };
    match pattern {
        HostPattern::Exact(name) => name == "*" || host.eq_ignore_ascii_case(name),
        HostPattern::Wildcard(suffix) => {
            host.len().checked_sub(suffix.len() + 1).is_some_and(|dot| {
                host.as_bytes()[dot] == b'.' && host[dot + 1..].eq_ignore_ascii_case(suffix)
            })
        }
    }
}

fn match_port(pattern: Option<&PortPattern>, url: &Url) -> bool {
    match pattern {
        Some(PortPattern::Wildcard) => true,
        Some(PortPattern::Exact(port)) => url.port_or_known_default() == Some(*port),
        None => url.port().is_none(),
    }
}

fn match_path(pattern: Option<&str>, url: &Url) -> bool {
    let Some(pattern) = pattern else { return true };
    let decoded_path = percent_decode_str(url.path()).decode_utf8_lossy();
    let decoded_pattern = percent_decode_str(pattern).decode_utf8_lossy();
    if decoded_pattern.ends_with('/') {
        decoded_path.starts_with(decoded_pattern.as_ref())
    } else {
        decoded_path == decoded_pattern
    }
}
