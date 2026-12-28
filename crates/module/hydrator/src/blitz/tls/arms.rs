use crate::blitz::UserAgent;
use boring2::ssl::{CertCompressionAlgorithm, SslCurve, SslVersion};
use rand::prelude::SliceRandom;
use rand::rng;

const CIPHER_LIST: &str = "TLS_AES_128_GCM_SHA256:TLS_AES_256_GCM_SHA384:TLS_CHACHA20_POLY1305_SHA256:TLS_ECDHE_ECDSA_WITH_AES_128_GCM_SHA256:TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256:TLS_ECDHE_ECDSA_WITH_AES_256_GCM_SHA384:TLS_ECDHE_RSA_WITH_AES_256_GCM_SHA384:TLS_ECDHE_ECDSA_WITH_CHACHA20_POLY1305_SHA256:TLS_ECDHE_RSA_WITH_CHACHA20_POLY1305_SHA256:TLS_ECDHE_RSA_WITH_AES_128_CBC_SHA:TLS_ECDHE_RSA_WITH_AES_256_CBC_SHA:TLS_RSA_WITH_AES_128_GCM_SHA256:TLS_RSA_WITH_AES_256_GCM_SHA384:TLS_RSA_WITH_AES_128_CBC_SHA:TLS_RSA_WITH_AES_256_CBC_SHA";
const SIGALGS_LIST: &str = "ecdsa_secp256r1_sha256:rsa_pss_rsae_sha256:rsa_pkcs1_sha256:ecdsa_secp384r1_sha384:rsa_pss_rsae_sha384:rsa_pkcs1_sha384:rsa_pss_rsae_sha512:rsa_pkcs1_sha512";
const CIPHER_LIST_SAFARI_IOS: &str = "TLS_AES_128_GCM_SHA256:TLS_AES_256_GCM_SHA384:TLS_CHACHA20_POLY1305_SHA256:TLS_ECDHE_ECDSA_WITH_AES_256_GCM_SHA384:TLS_ECDHE_ECDSA_WITH_AES_128_GCM_SHA256:TLS_ECDHE_ECDSA_WITH_CHACHA20_POLY1305_SHA256:TLS_ECDHE_RSA_WITH_AES_256_GCM_SHA384:TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256:TLS_ECDHE_RSA_WITH_CHACHA20_POLY1305_SHA256:TLS_ECDHE_ECDSA_WITH_AES_256_CBC_SHA:TLS_ECDHE_ECDSA_WITH_AES_128_CBC_SHA:TLS_ECDHE_RSA_WITH_AES_256_CBC_SHA:TLS_ECDHE_RSA_WITH_AES_128_CBC_SHA:TLS_RSA_WITH_AES_256_GCM_SHA384:TLS_RSA_WITH_AES_128_GCM_SHA256:TLS_RSA_WITH_AES_256_CBC_SHA:TLS_RSA_WITH_AES_128_CBC_SHA:TLS_ECDHE_ECDSA_WITH_3DES_EDE_CBC_SHA:TLS_ECDHE_RSA_WITH_3DES_EDE_CBC_SHA:TLS_RSA_WITH_3DES_EDE_CBC_SHA";
const SIGALGS_LIST_SAFARI_IOS: &str = "ecdsa_secp256r1_sha256:rsa_pss_rsae_sha256:rsa_pkcs1_sha256:ecdsa_secp384r1_sha384:rsa_pss_rsae_sha384:rsa_pss_rsae_sha384:rsa_pkcs1_sha384:rsa_pss_rsae_sha512:rsa_pkcs1_sha512:rsa_pkcs1_sha1";
const CIPHER_LIST_FIREFOX: &str = "TLS_AES_128_GCM_SHA256:TLS_CHACHA20_POLY1305_SHA256:TLS_AES_256_GCM_SHA384:TLS_ECDHE_ECDSA_WITH_AES_128_GCM_SHA256:TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256:TLS_ECDHE_ECDSA_WITH_CHACHA20_POLY1305_SHA256:TLS_ECDHE_RSA_WITH_CHACHA20_POLY1305_SHA256:TLS_ECDHE_ECDSA_WITH_AES_256_GCM_SHA384:TLS_ECDHE_RSA_WITH_AES_256_GCM_SHA384:TLS_ECDHE_ECDSA_WITH_AES_256_CBC_SHA:TLS_ECDHE_ECDSA_WITH_AES_128_CBC_SHA:TLS_ECDHE_RSA_WITH_AES_128_CBC_SHA:TLS_ECDHE_RSA_WITH_AES_256_CBC_SHA:TLS_RSA_WITH_AES_128_GCM_SHA256:TLS_RSA_WITH_AES_256_GCM_SHA384:TLS_RSA_WITH_AES_128_CBC_SHA:TLS_RSA_WITH_AES_256_CBC_SHA";
const SIGALGS_LIST_FIREFOX: &str = "ecdsa_secp256r1_sha256:ecdsa_secp384r1_sha384:ecdsa_secp521r1_sha512:rsa_pss_rsae_sha256:rsa_pss_rsae_sha384:rsa_pss_rsae_sha512:rsa_pkcs1_sha256:rsa_pkcs1_sha384:rsa_pkcs1_sha512:ecdsa_sha1:rsa_pkcs1_sha1";
pub(in crate::blitz) const FIREFOX_DELEGATED_CREDENTIALS: &str =
    "ecdsa_secp256r1_sha256:ecdsa_secp384r1_sha384:ecdsa_secp521r1_sha512:ecdsa_sha1";
pub(in crate::blitz) const FIREFOX_RECORD_SIZE_LIMIT: u16 = 0x4001;
pub(in crate::blitz) const ALPN_PROTOS: &[u8] = b"\x02h2\x08http/1.1";
pub(in crate::blitz) const HTTP1_ALPN_PROTOS: &[u8] = b"\x08http/1.1";

const CURVES_DESKTOP: &[SslCurve] =
    &[SslCurve::X25519_MLKEM768, SslCurve::X25519, SslCurve::SECP256R1, SslCurve::SECP384R1];
const CURVES_SAFARI_IOS: &[SslCurve] =
    &[SslCurve::X25519, SslCurve::SECP256R1, SslCurve::SECP384R1, SslCurve::SECP521R1];
const CURVES_FIREFOX: &[SslCurve] = &[
    SslCurve::X25519_MLKEM768,
    SslCurve::X25519,
    SslCurve::SECP256R1,
    SslCurve::SECP384R1,
    SslCurve::SECP521R1,
    SslCurve::FFDHE2048,
    SslCurve::FFDHE3072,
];

const CHROME_EXTENSION_PERMUTATION: &[u8] = &[14, 1, 4, 11, 15, 2, 24, 21, 17, 0, 3, 5, 8, 7, 6, 9];
const SAFARI_IOS_EXTENSION_PERMUTATION: &[u8] = &[0, 2, 3, 4, 5, 7, 8, 9, 11, 14, 15, 17, 21];
const FIREFOX_EXTENSION_PERMUTATION: &[u8] = &[0, 2, 3, 4, 5, 6, 7, 8, 22, 14, 17, 9, 15, 25, 1];

pub(in crate::blitz) fn is_firefox(profile: &UserAgent) -> bool {
    profile.browser_name == "Firefox"
}

pub(in crate::blitz) fn is_ios(profile: &UserAgent) -> bool {
    profile.browser_name == "Safari" || profile.os_name == "iOS"
}

pub(in crate::blitz) struct TlsArm {
    pub(in crate::blitz) ciphers: &'static str,
    pub(in crate::blitz) sigalgs: &'static str,
    pub(in crate::blitz) curves: &'static [SslCurve],
    pub(in crate::blitz) min_version: SslVersion,
    pub(in crate::blitz) grease: bool,
    pub(in crate::blitz) cert_compression: &'static [CertCompressionAlgorithm],
    pub(in crate::blitz) no_ticket: bool,
    pub(in crate::blitz) firefox_extensions: bool,
    pub(in crate::blitz) fixed_permutation: Option<&'static [u8]>,
    pub(in crate::blitz) ech_grease: bool,
    pub(in crate::blitz) alps: bool,
}

const ARM_CHROME: TlsArm = TlsArm {
    ciphers: CIPHER_LIST,
    sigalgs: SIGALGS_LIST,
    curves: CURVES_DESKTOP,
    min_version: SslVersion::TLS1_2,
    grease: true,
    cert_compression: &[CertCompressionAlgorithm::Brotli],
    no_ticket: false,
    firefox_extensions: false,
    fixed_permutation: None,
    ech_grease: true,
    alps: true,
};

const ARM_SAFARI_IOS: TlsArm = TlsArm {
    ciphers: CIPHER_LIST_SAFARI_IOS,
    sigalgs: SIGALGS_LIST_SAFARI_IOS,
    curves: CURVES_SAFARI_IOS,
    min_version: SslVersion::TLS1,
    grease: true,
    cert_compression: &[CertCompressionAlgorithm::Zlib],
    no_ticket: true,
    firefox_extensions: false,
    fixed_permutation: Some(SAFARI_IOS_EXTENSION_PERMUTATION),
    ech_grease: false,
    alps: false,
};

const ARM_FIREFOX: TlsArm = TlsArm {
    ciphers: CIPHER_LIST_FIREFOX,
    sigalgs: SIGALGS_LIST_FIREFOX,
    curves: CURVES_FIREFOX,
    min_version: SslVersion::TLS1_2,
    grease: false,
    cert_compression: &[CertCompressionAlgorithm::Zlib, CertCompressionAlgorithm::Brotli],
    no_ticket: false,
    firefox_extensions: true,
    fixed_permutation: Some(FIREFOX_EXTENSION_PERMUTATION),
    ech_grease: true,
    alps: false,
};

pub(in crate::blitz) fn tls_arm(profile: &UserAgent) -> &'static TlsArm {
    if is_firefox(profile) {
        &ARM_FIREFOX
    } else if is_ios(profile) {
        &ARM_SAFARI_IOS
    } else {
        &ARM_CHROME
    }
}

pub(in crate::blitz) fn shuffled_chrome_extension_permutation() -> Vec<u8> {
    let mut permutation = CHROME_EXTENSION_PERMUTATION.to_vec();
    permutation.shuffle(&mut rng());
    permutation
}
