use base64::Engine;
use base64::engine::general_purpose::STANDARD_NO_PAD;
use boring2::hash::{MessageDigest, hash};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::blitz) enum Source {
    All,
    None_,
    Self_,
    StrictDynamic,
    UnsafeInline,
    UnsafeEval,
    UnsafeHashes,
    Scheme(String),
    Host(HostSource),
    Nonce(String),
    Hash(HashAlgorithm, String),
}

const KEYWORDS: [(&str, Source); 7] = [
    ("*", Source::All),
    ("'none'", Source::None_),
    ("'self'", Source::Self_),
    ("'strict-dynamic'", Source::StrictDynamic),
    ("'unsafe-inline'", Source::UnsafeInline),
    ("'unsafe-eval'", Source::UnsafeEval),
    ("'unsafe-hashes'", Source::UnsafeHashes),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::blitz) enum HashAlgorithm {
    Sha256,
    Sha384,
    Sha512,
}

impl HashAlgorithm {
    const PREFIXES: [(&'static str, HashAlgorithm); 3] = [
        ("'sha256-", HashAlgorithm::Sha256),
        ("'sha384-", HashAlgorithm::Sha384),
        ("'sha512-", HashAlgorithm::Sha512),
    ];

    pub(in crate::blitz) fn digest_base64(self, text: &str) -> String {
        let digest = match self {
            Self::Sha256 => MessageDigest::sha256(),
            Self::Sha384 => MessageDigest::sha384(),
            Self::Sha512 => MessageDigest::sha512(),
        };
        let bytes = hash(digest, text.as_bytes()).map(|digest| digest.to_vec()).unwrap_or_default();
        STANDARD_NO_PAD.encode(bytes)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::blitz) struct HostSource {
    pub(in crate::blitz) scheme: Option<String>,
    pub(in crate::blitz) host: HostPattern,
    pub(in crate::blitz) port: Option<PortPattern>,
    pub(in crate::blitz) path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::blitz) enum HostPattern {
    Wildcard(String),
    Exact(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::blitz) enum PortPattern {
    Wildcard,
    Exact(u16),
}

impl Source {
    pub(in crate::blitz) fn parse(token: &str) -> Option<Source> {
        if let Some((_, keyword)) =
            KEYWORDS.iter().find(|(name, _)| name.eq_ignore_ascii_case(token))
        {
            return Some(keyword.clone());
        }
        if let Some(nonce) = quoted_value(token, "'nonce-") {
            return Some(Source::Nonce(nonce.to_owned()));
        }
        for (prefix, algorithm) in HashAlgorithm::PREFIXES {
            if let Some(digest) = quoted_value(token, prefix) {
                let normalized = digest.trim_end_matches('=').replace('-', "+").replace('_', "/");
                return Some(Source::Hash(algorithm, normalized));
            }
        }
        if let Some(scheme) = token.strip_suffix(':').filter(|scheme| is_scheme(scheme)) {
            return Some(Source::Scheme(scheme.to_ascii_lowercase()));
        }
        if !token.starts_with('\'') {
            return parse_host(token).map(Source::Host);
        }
        None
    }
}

fn quoted_value<'a>(token: &'a str, prefix: &str) -> Option<&'a str> {
    let head = token.get(..prefix.len())?;
    if !head.eq_ignore_ascii_case(prefix) {
        return None;
    }
    token[prefix.len()..].strip_suffix('\'').filter(|value| !value.is_empty())
}

fn is_scheme(text: &str) -> bool {
    !text.is_empty()
        && text.chars().all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '-' || c == '.')
}

fn parse_host(token: &str) -> Option<HostSource> {
    let (scheme, rest) = match token.split_once("://") {
        Some((scheme, rest)) if is_scheme(scheme) => (Some(scheme.to_ascii_lowercase()), rest),
        _ => (None, token),
    };
    let (host_port, path) = match rest.find('/') {
        Some(index) => (&rest[..index], Some(rest[index..].to_owned())),
        None => (rest, None),
    };
    if path.as_deref().is_some_and(|path| path.contains(['?', '#'])) {
        return None;
    }
    let (host_part, port) = match host_port.rsplit_once(':') {
        Some((host, "*")) => (host, Some(PortPattern::Wildcard)),
        Some((host, number)) => (host, Some(PortPattern::Exact(number.parse().ok()?))),
        None => (host_port, None),
    };
    let host = match host_part.strip_prefix("*.") {
        _ if host_part == "*" => HostPattern::Exact("*".to_owned()),
        Some(suffix) => HostPattern::Wildcard(suffix.to_ascii_lowercase()),
        None => HostPattern::Exact(host_part.to_ascii_lowercase()),
    };
    let (HostPattern::Exact(name) | HostPattern::Wildcard(name)) = &host;
    let valid = name == "*"
        || (!name.is_empty()
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.'));
    valid.then_some(HostSource { scheme, host, port, path })
}
