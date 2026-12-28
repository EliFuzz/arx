use crate::blitz::browser::is_blocked_host;
use anyhow::{Result, anyhow, ensure};
use std::collections::HashSet;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use url::Url;

pub(in crate::blitz) fn ensure_fetchable(url: &Url, deny: &HashSet<Box<str>>) -> Result<()> {
    validate_url(url)?;
    ensure!(!url.host_str().is_some_and(|host| is_blocked_host(host, deny)), "blocked host");
    Ok(())
}

pub(in crate::blitz) fn validate_url(url: &Url) -> Result<()> {
    ensure!(matches!(url.scheme(), "http" | "https"), "unsupported scheme: {}", url.scheme());
    ensure!(
        url.username().is_empty() && url.password().is_none(),
        "credentials in url are not allowed"
    );
    let host = url.host_str().ok_or_else(|| anyhow!("missing host"))?;
    if let Ok(ip) = host.parse::<IpAddr>() {
        validate_ip(ip)?;
    }
    Ok(())
}

pub(in crate::blitz) fn validate_ip(ip: IpAddr) -> Result<()> {
    let blocked = match ip {
        IpAddr::V4(v4) => is_blocked_v4(v4),
        IpAddr::V6(v6) => is_blocked_v6(v6),
    };
    ensure!(!blocked, "blocked target: {ip}");
    Ok(())
}

fn is_blocked_v4(ip: Ipv4Addr) -> bool {
    ip.is_loopback()
        || ip.is_private()
        || ip.is_link_local()
        || ip.is_multicast()
        || ip.is_unspecified()
        || ip.is_broadcast()
        || ip.is_documentation()
        || (ip.octets()[0] == 100 && (64..=127).contains(&ip.octets()[1]))
}

fn is_blocked_v6(ip: Ipv6Addr) -> bool {
    ip.is_loopback()
        || ip.is_unspecified()
        || ip.is_multicast()
        || ip.is_unique_local()
        || ip.is_unicast_link_local()
        || ip.to_ipv4_mapped().is_some_and(is_blocked_v4)
}
