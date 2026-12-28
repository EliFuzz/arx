use crate::blitz::UserAgent;
use crate::blitz::browser::validate_ip;
use crate::blitz::net::{IoStream, ProxyConfig, connect_proxy};
use anyhow::{Result, anyhow, ensure};
use boring2::ssl::SslConnector;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::net::{TcpStream, lookup_host};
use tokio::sync::Mutex;
use tokio::time::{sleep, timeout};

const HAPPY_EYEBALLS_DELAY: Duration = Duration::from_millis(250);
const DNS_TTL: Duration = Duration::from_secs(300);

#[derive(Clone, Default)]
pub(in crate::blitz) struct DnsCache {
    inner: Arc<Mutex<HashMap<(String, u16), DnsEntry>>>,
}

struct DnsEntry {
    addrs: Vec<SocketAddr>,
    resolved_at: Instant,
}

impl DnsCache {
    pub(in crate::blitz) async fn resolve(&self, host: &str, port: u16) -> Result<Vec<SocketAddr>> {
        let cached =
            self.inner.lock().await.get(&(host.to_owned(), port)).and_then(|entry| {
                (entry.resolved_at.elapsed() < DNS_TTL).then(|| entry.addrs.clone())
            });
        if let Some(addrs) = cached {
            return Ok(addrs);
        }
        let addrs = lookup_filtered(host, port).await?;
        let mut cache = self.inner.lock().await;
        if cache.len() >= 512 {
            cache.retain(|_, entry| entry.resolved_at.elapsed() < DNS_TTL);
        }
        cache.insert(
            (host.to_owned(), port),
            DnsEntry { addrs: addrs.clone(), resolved_at: Instant::now() },
        );
        Ok(addrs)
    }
}

async fn lookup_filtered(host: &str, port: u16) -> Result<Vec<SocketAddr>> {
    let addrs: Vec<SocketAddr> = lookup_host(format!("{host}:{port}"))
        .await
        .map_err(|e| anyhow!("dns lookup {host}: {e}"))?
        .filter(|addr| validate_ip(addr.ip()).is_ok())
        .collect();
    ensure!(!addrs.is_empty(), "blocked target: {host}");
    Ok(addrs)
}

pub(in crate::blitz) async fn resolve_filtered(
    host: &str,
    port: u16,
    dns: Option<&DnsCache>,
) -> Result<Vec<SocketAddr>> {
    match dns {
        Some(cache) => cache.resolve(host, port).await,
        None => lookup_filtered(host, port).await,
    }
}

pub(in crate::blitz) async fn connect_via_proxy(
    host: &str,
    port: u16,
    connect_timeout: Duration,
    dns: Option<&DnsCache>,
    proxy: Option<&ProxyConfig>,
    connector: &SslConnector,
    profile: &UserAgent,
) -> Result<Box<dyn IoStream>> {
    if let Some(proxy) = proxy {
        return timeout(
            connect_timeout,
            connect_proxy(host, port, connect_timeout, dns, proxy, connector, profile),
        )
        .await
        .map_err(|_| anyhow!("proxy connect timed out"))?;
    }
    let tcp = connect_with_cache(host, port, connect_timeout, dns, &profile.os_name).await?;
    Ok(Box::new(tcp))
}

pub(in crate::blitz) async fn connect_with_cache(
    host: &str,
    port: u16,
    connect_timeout: Duration,
    dns: Option<&DnsCache>,
    os_name: &str,
) -> Result<TcpStream> {
    let addrs = resolve_filtered(host, port, dns).await?;
    let (ipv6, ipv4): (Vec<_>, Vec<_>) = addrs.into_iter().partition(|a| a.is_ipv6());
    let stream = timeout(connect_timeout, happy_eyeballs(&ipv6, &ipv4))
        .await
        .map_err(|_| anyhow!("connect {host}:{port} timed out"))??;
    stream.set_nodelay(true).map_err(|e| anyhow!("tcp nodelay: {e}"))?;
    let _ = stream.set_ttl(if os_name == "Windows" { 128 } else { 64 });
    Ok(stream)
}

async fn happy_eyeballs(ipv6: &[SocketAddr], ipv4: &[SocketAddr]) -> Result<TcpStream> {
    if ipv6.is_empty() || ipv4.is_empty() {
        return try_addrs(if ipv6.is_empty() { ipv4 } else { ipv6 }).await;
    }
    tokio::select! {
        result = try_addrs(ipv6) => match result {
            Ok(stream) => Ok(stream),
            Err(_) => try_addrs(ipv4).await,
        },
        result = async {
            sleep(HAPPY_EYEBALLS_DELAY).await;
            try_addrs(ipv4).await
        } => result,
    }
}

async fn try_addrs(addrs: &[SocketAddr]) -> Result<TcpStream> {
    let mut last = None;
    for addr in addrs {
        match TcpStream::connect(addr).await {
            Ok(stream) => return Ok(stream),
            Err(e) => last = Some(e),
        }
    }
    Err(anyhow!(
        "all addresses failed: {}",
        last.map(|error| error.to_string()).unwrap_or_else(|| "no addresses".to_owned())
    ))
}
