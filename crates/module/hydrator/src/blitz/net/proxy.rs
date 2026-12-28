use crate::blitz::UserAgent;
use crate::blitz::net::proxy_handshake::{http_connect, socks5_handshake};
use crate::blitz::net::{DnsCache, IoStream, connect_with_cache, resolve_filtered};
use crate::blitz::tls::connect_tls;
use anyhow::{Result, anyhow};
use boring2::ssl::SslConnector;
use percent_encoding::percent_decode_str;
use std::env::var;
use std::net::IpAddr;
use std::time::Duration;
use url::Url;

#[derive(Debug, Clone, PartialEq)]
pub(in crate::blitz) enum ProxyAuth {
    None,
    UserPass(String, String),
}

#[derive(Debug, Clone, PartialEq)]
pub(in crate::blitz) enum ProxyConfig {
    Http { host: String, port: u16, auth: ProxyAuth, tls: bool },
    Socks5 { host: String, port: u16, auth: ProxyAuth },
}

impl ProxyConfig {
    pub(in crate::blitz) fn resolve(profile_proxy: Option<&str>) -> Result<Option<Self>> {
        if let Ok(env) = var("WEB_PROXY")
            && !env.is_empty()
        {
            return Self::parse(&env).map(Some);
        }
        match profile_proxy {
            Some(s) if !s.is_empty() => Self::parse(s).map(Some),
            _ => Ok(None),
        }
    }

    pub(in crate::blitz) fn parse(s: &str) -> Result<Self> {
        let url = Url::parse(s).map_err(|e| anyhow!("invalid proxy url: {e}"))?;
        let host = url.host_str().ok_or_else(|| anyhow!("proxy url has no host"))?.to_owned();
        let port = url
            .port()
            .or_else(|| match url.scheme() {
                "http" | "ws" => Some(80),
                "https" | "wss" => Some(443),
                "socks5" | "socks5h" => Some(1080),
                _ => None,
            })
            .ok_or_else(|| anyhow!("proxy url must include a port"))?;
        let auth = match (url.username(), url.password()) {
            ("", _) => ProxyAuth::None,
            (user, pass) => ProxyAuth::UserPass(decode(user)?, decode(pass.unwrap_or_default())?),
        };
        match url.scheme() {
            "http" => Ok(Self::Http { host, port, auth, tls: false }),
            "https" => Ok(Self::Http { host, port, auth, tls: true }),
            "socks5" | "socks5h" => Ok(Self::Socks5 { host, port, auth }),
            other => Err(anyhow!("unsupported proxy scheme {other}")),
        }
    }

    fn endpoint(&self) -> (&str, u16) {
        match self {
            Self::Http { host, port, .. } | Self::Socks5 { host, port, .. } => (host, *port),
        }
    }
}

fn decode(s: &str) -> Result<String> {
    percent_decode_str(s)
        .decode_utf8()
        .map(|c| c.into_owned())
        .map_err(|e| anyhow!("invalid proxy auth encoding: {e}"))
}

pub(in crate::blitz) async fn connect(
    target_host: &str,
    target_port: u16,
    timeout: Duration,
    dns: Option<&DnsCache>,
    proxy: &ProxyConfig,
    connector: &SslConnector,
    profile: &UserAgent,
) -> Result<Box<dyn IoStream>> {
    let target = resolve_filtered(target_host, target_port, dns)
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| anyhow!("no addresses for {target_host}"))?;
    let (host, port) = proxy.endpoint();
    let tcp = connect_with_cache(host, port, timeout, dns, &profile.os_name).await?;
    let mut stream: Box<dyn IoStream> = match proxy {
        ProxyConfig::Http { tls: true, .. } => {
            Box::new(connect_tls(connector, profile, host, tcp, true).await?)
        }
        _ => Box::new(tcp),
    };
    match proxy {
        ProxyConfig::Http { auth, .. } => {
            http_connect(&mut stream, target, auth).await?;
        }
        ProxyConfig::Socks5 { auth, .. } => {
            socks5_handshake(&mut stream, &socks5_address(target.ip()), target.port(), auth)
                .await?;
        }
    }
    Ok(stream)
}

pub(in crate::blitz) fn socks5_address(ip: IpAddr) -> Vec<u8> {
    match ip {
        IpAddr::V4(ipv4) => [&[0x01][..], &ipv4.octets()].concat(),
        IpAddr::V6(ipv6) => [&[0x04][..], &ipv6.octets()].concat(),
    }
}
