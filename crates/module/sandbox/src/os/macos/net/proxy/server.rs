use crate::os::macos::net::proxy::http::http;
use crate::os::macos::net::proxy::net::{Resolver, generate_ca, with_timeout};
use crate::os::macos::net::proxy::policy::Policy;
use crate::os::macos::net::proxy::socks::socks;
use anyhow::Result;
use http_mitm_proxy::MitmProxy;
use hyper::body::Incoming;
use hyper_rustls::HttpsConnector;
use hyper_rustls::HttpsConnectorBuilder;
use hyper_util::client::legacy::Client;
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::rt::TokioExecutor;
use rcgen::{Issuer, KeyPair};
use std::env::temp_dir;
use std::ffi::OsString;
use std::path::PathBuf;
use std::process;
use std::str::from_utf8;
use std::sync::Arc;
use std::time::Duration;
use subtle::ConstantTimeEq;
use tokio::fs::write;
use tokio::net::TcpListener;
use tokio::sync::OnceCell;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use tokio::task::JoinSet;

pub(in crate::os::macos::net::proxy) struct Credentials {
    user: Vec<u8>,
    password: Vec<u8>,
}

impl Credentials {
    pub(in crate::os::macos::net::proxy) fn matches(&self, user: &[u8], password: &[u8]) -> bool {
        bool::from(self.user.ct_eq(user)) & bool::from(self.password.ct_eq(password))
    }
}

#[derive(Clone)]
pub(in crate::os::macos::net::proxy) struct State {
    pub(in crate::os::macos::net::proxy) credentials: Arc<Credentials>,
    pub(in crate::os::macos::net::proxy) policy: Arc<Policy>,
    pub(in crate::os::macos::net::proxy) mitm: Arc<MitmProxy<Issuer<'static, KeyPair>>>,
    pub(in crate::os::macos::net::proxy) client:
        Client<HttpsConnector<HttpConnector<Resolver>>, Incoming>,
    pub(in crate::os::macos::net::proxy) timeout: Option<Duration>,
}

pub(in crate::os::macos) struct Proxy {
    port: u16,
    credentials: Arc<Credentials>,
    shutdown: oneshot::Sender<()>,
    handle: JoinHandle<()>,
}

static CA_CERT_PATH: OnceCell<PathBuf> = OnceCell::const_new();

async fn ca_cert_path() -> Result<&'static PathBuf> {
    CA_CERT_PATH
        .get_or_try_init(|| async {
            let (_, cert_pem) = generate_ca()?;
            let path = temp_dir().join(format!("arx-ca-{}.pem", process::id()));
            write(&path, cert_pem).await?;
            Ok(path)
        })
        .await
}

impl Proxy {
    pub(in crate::os::macos) async fn start(policy: Policy, timeout: Option<u64>) -> Result<Self> {
        let (issuer, _) = generate_ca()?;
        ca_cert_path().await?;

        let credentials = {
            let mut raw = [0u8; 48];
            getrandom::fill(&mut raw).expect("getrandom");
            let hex = |s: &[u8]| {
                s.iter()
                    .flat_map(|b| {
                        [
                            b"0123456789abcdef"[(b >> 4) as usize],
                            b"0123456789abcdef"[(b & 0xf) as usize],
                        ]
                    })
                    .collect()
            };
            Arc::new(Credentials { user: hex(&raw[..16]), password: hex(&raw[16..]) })
        };

        let policy = Arc::new(policy);
        let resolver = Resolver::new(policy.local.clone());
        let mut http_connector = HttpConnector::new_with_resolver(resolver);
        http_connector.enforce_http(false);
        let https = HttpsConnectorBuilder::new()
            .with_native_roots()?
            .https_or_http()
            .enable_http1()
            .enable_http2()
            .wrap_connector(http_connector);
        let client = Client::builder(TokioExecutor::new()).build(https);
        let mitm = Arc::new(MitmProxy::new(Some(issuer), None));

        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let port = listener.local_addr()?.port();
        let (shutdown, mut shutdown_signal) = oneshot::channel();

        let state = State {
            credentials: credentials.clone(),
            policy,
            mitm,
            client,
            timeout: timeout.map(Duration::from_secs),
        };

        let handle = tokio::spawn(async move {
            let mut connections = JoinSet::new();
            loop {
                tokio::select! {
                    _ = &mut shutdown_signal => break,
                    result = listener.accept() => {
                        let Ok((stream, _)) = result else { break };
                        let state = state.clone();
                        connections.spawn(async move {
                            let mut peek = [0u8; 1];
                            if let Ok(1) = with_timeout(state.timeout, stream.peek(&mut peek)).await {
                                match peek[0] {
                                    0x05 => {
                                        let _ = socks(stream, state).await;
                                    }
                                    _ => {
                                        let _ = http(stream, state).await;
                                    }
                                }
                            }
                        });
                    }
                    _ = connections.join_next(), if !connections.is_empty() => {}
                }
            }
            connections.shutdown().await;
        });

        Ok(Self { port, credentials, shutdown, handle })
    }

    pub(in crate::os::macos) fn port(&self) -> u16 {
        self.port
    }

    pub(in crate::os::macos) fn environment(&self) -> Vec<(OsString, OsString)> {
        let user = from_utf8(&self.credentials.user).unwrap();
        let password = from_utf8(&self.credentials.password).unwrap();
        let http_url = format!("http://{user}:{password}@localhost:{}", self.port);
        let socks_url = format!("socks5://{user}:{password}@localhost:{}", self.port);
        [
            ("http_proxy", http_url.as_str()),
            ("HTTP_PROXY", http_url.as_str()),
            ("https_proxy", http_url.as_str()),
            ("HTTPS_PROXY", http_url.as_str()),
            ("all_proxy", socks_url.as_str()),
            ("ALL_PROXY", socks_url.as_str()),
        ]
        .into_iter()
        .map(|(k, v)| (OsString::from(k), OsString::from(v)))
        .chain([
            (
                OsString::from("SSL_CERT_FILE"),
                CA_CERT_PATH.get().expect("CA cert").as_os_str().to_owned(),
            ),
            (
                OsString::from("NODE_EXTRA_CA_CERTS"),
                CA_CERT_PATH.get().expect("CA cert").as_os_str().to_owned(),
            ),
        ])
        .collect()
    }

    pub(in crate::os::macos) async fn close(self) {
        let _ = self.shutdown.send(());
        let _ = self.handle.await;
    }
}
