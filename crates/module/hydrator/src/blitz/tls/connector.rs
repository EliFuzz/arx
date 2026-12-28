use crate::blitz::UserAgent;
use crate::blitz::tls::{
    ALPN_PROTOS, FIREFOX_DELEGATED_CREDENTIALS, FIREFOX_RECORD_SIZE_LIMIT, HTTP1_ALPN_PROTOS,
    shuffled_chrome_extension_permutation, tls_arm,
};
use anyhow::{Error, Result, anyhow, ensure};
use boring2::ssl::{ConnectConfiguration, SslConnector, SslMethod, SslOptions, SslVersion};
use boring2::x509::X509;
use boring2::x509::store::{X509Store, X509StoreBuilder};
use foreign_types::ForeignTypeRef;
use std::fmt::Display;
use std::net::IpAddr;
use std::sync::OnceLock;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio_boring2::SslStream;

const ALPS_PAYLOAD: &[u8] = &[
    0x00, 0x00, 0x18, 0x04, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0x00,
    0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x60, 0x00, 0x00, 0x00, 0x06, 0x00, 0x04, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x89, 0x00, 0x00, 0x00, 0x00, 0x00,
];

fn global_root_store() -> X509Store {
    static STORE: OnceLock<X509Store> = OnceLock::new();
    STORE
        .get_or_init(|| {
            let mut store = X509StoreBuilder::new().expect("tls store");
            for cert_der in rustls_native_certs::load_native_certs().certs {
                if let Ok(cert) = X509::from_der(cert_der.as_ref()) {
                    let _ = store.add_cert(cert);
                }
            }
            store.build()
        })
        .clone()
}
pub(in crate::blitz) fn chrome_connector(profile: &UserAgent) -> Result<SslConnector> {
    let arm = tls_arm(profile);
    let mut builder = SslConnector::builder(SslMethod::tls()).map_err(tls_error)?;
    builder.set_cipher_list(arm.ciphers).map_err(tls_error)?;
    builder.set_curves(arm.curves).map_err(tls_error)?;
    builder.set_sigalgs_list(arm.sigalgs).map_err(tls_error)?;
    builder.set_alpn_protos(ALPN_PROTOS).map_err(tls_error)?;
    builder.set_min_proto_version(Some(arm.min_version)).map_err(tls_error)?;
    builder.set_max_proto_version(Some(SslVersion::TLS1_3)).map_err(tls_error)?;
    builder.set_grease_enabled(arm.grease);
    builder.set_permute_extensions(false);
    builder.enable_ocsp_stapling();
    builder.enable_signed_cert_timestamps();
    builder.set_key_shares_limit(2);
    if arm.firefox_extensions {
        builder.set_delegated_credentials(FIREFOX_DELEGATED_CREDENTIALS).map_err(tls_error)?;
        builder.set_record_size_limit(FIREFOX_RECORD_SIZE_LIMIT);
    }
    for alg in arm.cert_compression {
        builder.add_cert_compression_alg(*alg).map_err(tls_error)?;
    }
    if arm.no_ticket {
        builder.set_options(SslOptions::NO_TICKET);
    }
    builder.set_cert_store(global_root_store());
    let connector = builder.build();
    let permutation = arm
        .fixed_permutation
        .map(<[u8]>::to_vec)
        .unwrap_or_else(shuffled_chrome_extension_permutation);
    unsafe {
        boring_sys2::SSL_CTX_set_extension_permutation(
            connector.context().as_ptr(),
            permutation.as_ptr(),
            permutation.len(),
        );
    }
    Ok(connector)
}

fn tls_error(error: impl Display) -> Error {
    anyhow!("tls: {error}")
}

fn configure_connection(
    connector: &SslConnector,
    profile: &UserAgent,
    sni: &str,
) -> Result<ConnectConfiguration> {
    let mut config = connector.configure().map_err(tls_error)?;
    let arm = tls_arm(profile);
    config.set_enable_ech_grease(arm.ech_grease);
    if arm.alps {
        let added = unsafe {
            boring_sys2::SSL_add_application_settings(
                config.as_ptr(),
                b"h2".as_ptr(),
                2,
                ALPS_PAYLOAD.as_ptr(),
                ALPS_PAYLOAD.len(),
            )
        };
        ensure!(added == 1, "tls: failed to add ALPS settings");
        config.set_alps_use_new_codepoint(true);
    }
    if sni.parse::<IpAddr>().is_ok() {
        config.set_use_server_name_indication(false);
    } else {
        config.set_hostname(sni).map_err(tls_error)?;
    }
    Ok(config)
}

pub(in crate::blitz) async fn connect_tls<S: AsyncRead + AsyncWrite + Unpin>(
    connector: &SslConnector,
    profile: &UserAgent,
    domain: &str,
    stream: S,
    http1_only: bool,
) -> Result<SslStream<S>> {
    let sni = domain.trim_start_matches('[').trim_end_matches(']');
    let mut config = configure_connection(connector, profile, sni)?;
    if http1_only {
        config.set_alpn_protos(HTTP1_ALPN_PROTOS).map_err(tls_error)?;
    }
    tokio_boring2::connect(config, sni, stream)
        .await
        .map_err(|e| anyhow!("tls handshake failed: {e}"))
}

pub(in crate::blitz) fn negotiated_alpn<S>(stream: &SslStream<S>) -> Option<&[u8]> {
    stream.ssl().selected_alpn_protocol()
}
