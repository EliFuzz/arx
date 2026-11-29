use anyhow::Result;
use hyper_util::client::legacy::connect::dns::Name;
use rcgen::{BasicConstraints, CertificateParams, IsCa};
use rcgen::{Issuer, KeyPair};
use std::borrow::Cow;
use std::collections::HashSet;
use std::future::Future;
use std::io;
use std::net::{IpAddr, SocketAddr};
use std::pin::Pin;
use std::sync::{Arc, LazyLock};
use std::task::{Context as TaskContext, Poll};
use std::time::Duration;
use std::vec::IntoIter;
use tokio::net::{TcpStream, lookup_host};
use tokio::task::JoinSet;
use tokio::time::timeout;
use tower_service::Service;

#[derive(Clone)]
pub(in crate::os::macos::net::proxy) struct Resolver {
    local: Arc<HashSet<String>>,
}

pub(in crate::os::macos::net::proxy) struct Addresses(IntoIter<SocketAddr>);

pub(in crate::os::macos::net::proxy) async fn with_timeout<T, F, E>(
    duration: Option<Duration>,
    future: F,
) -> Result<T>
where
    F: Future<Output = std::result::Result<T, E>>,
    E: Into<anyhow::Error>,
{
    match duration {
        Some(duration) => {
            Ok(timeout(duration, future).await.map_err(anyhow::Error::new)?.map_err(Into::into)?)
        }
        None => Ok(future.await.map_err(Into::into)?),
    }
}

impl Resolver {
    pub(in crate::os::macos::net::proxy) fn new(local: Arc<HashSet<String>>) -> Self {
        Self { local }
    }
}

impl Iterator for Addresses {
    type Item = SocketAddr;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.next()
    }
}

impl Service<Name> for Resolver {
    type Response = Addresses;
    type Error = io::Error;
    type Future = Pin<Box<dyn Future<Output = io::Result<Addresses>> + Send>>;

    fn poll_ready(&mut self, _: &mut TaskContext<'_>) -> Poll<Result<(), Self::Error>> {
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, name: Name) -> Self::Future {
        let local = self.local.clone();
        Box::pin(async move {
            resolve(name.as_str(), 0, &local).await.map(|addrs| Addresses(addrs.into_iter()))
        })
    }
}

pub(in crate::os::macos::net::proxy) async fn resolve(
    host: &str,
    port: u16,
    local: &HashSet<String>,
) -> io::Result<Vec<SocketAddr>> {
    let host = canonical_host(host);
    let local_allowed = local.contains(&*host);
    let addresses: Vec<_> = lookup_host((&*host, port))
        .await?
        .filter(|addr| local_allowed || public_ip(addr.ip()))
        .collect();
    if addresses.is_empty() {
        return Err(io::Error::new(io::ErrorKind::PermissionDenied, "private destination denied"));
    }
    Ok(addresses)
}

pub(in crate::os::macos::net::proxy) async fn dial(
    addresses: &[SocketAddr],
) -> io::Result<TcpStream> {
    let mut last_error = io::Error::new(io::ErrorKind::ConnectionRefused, "all addresses failed");
    let mut tasks: JoinSet<io::Result<TcpStream>> = JoinSet::new();
    for &addr in addresses {
        tasks.spawn(TcpStream::connect(addr));
    }
    while let Some(Ok(result)) = tasks.join_next().await {
        match result {
            Ok(stream) => {
                tasks.shutdown().await;
                stream.set_nodelay(true)?;
                return Ok(stream);
            }
            Err(e) => last_error = e,
        }
    }
    Err(last_error)
}

pub(in crate::os::macos::net::proxy) fn canonical_host(host: &str) -> Cow<'_, str> {
    let trimmed = host.trim_matches(['[', ']']);
    let trimmed = trimmed.trim_end_matches('.');
    if trimmed == trimmed.to_ascii_lowercase() {
        Cow::Borrowed(trimmed)
    } else {
        Cow::Owned(trimmed.to_ascii_lowercase())
    }
}

pub(in crate::os::macos::net::proxy) fn local_host(host: &str) -> bool {
    host == "localhost"
        || host.ends_with(".localhost")
        || host.ends_with(".local")
        || host.parse::<IpAddr>().is_ok_and(|ip| !public_ip(ip))
}

fn public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => {
            let [a, b, _, _] = ip.octets();
            !(ip.is_private()
                || ip.is_loopback()
                || ip.is_link_local()
                || ip.is_broadcast()
                || ip.is_documentation()
                || ip.is_unspecified()
                || ip.is_multicast()
                || a == 0
                || a >= 240
                || (a == 100 && (64..=127).contains(&b))
                || (a == 198 && (18..=19).contains(&b)))
        }
        IpAddr::V6(ip) => {
            if let Some(ip) = ip.to_ipv4_mapped() {
                return public_ip(IpAddr::V4(ip));
            }
            let first = ip.segments()[0];
            !(ip.is_unspecified()
                || ip.is_loopback()
                || ip.is_multicast()
                || (first & 0xfe00) == 0xfc00
                || (first & 0xffc0) == 0xfe80
                || (first & 0xffc0) == 0xfec0
                || ip.segments()[..2] == [0x2001, 0x0db8])
        }
    }
}

pub(in crate::os::macos::net::proxy) fn generate_ca()
-> Result<(Issuer<'static, KeyPair>, String), rcgen::Error> {
    static CA_PEM: LazyLock<(String, String)> = LazyLock::new(|| {
        let key = KeyPair::generate().expect("CA key generation");
        let mut params = CertificateParams::default();
        params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        let cert_pem = params.self_signed(&key).expect("CA self-sign").pem();
        (key.serialize_pem(), cert_pem)
    });

    let (key_pem, cert_pem) = &*CA_PEM;
    let key = KeyPair::from_pem(key_pem)?;
    Ok((Issuer::from_ca_cert_pem(cert_pem, key)?, cert_pem.clone()))
}
