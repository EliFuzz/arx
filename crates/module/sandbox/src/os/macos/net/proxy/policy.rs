use crate::config::NetworkConfigItem;
use crate::config::NetworkProtocol::{Http, MachLookup, Socket, UnixSocket};
use crate::os::macos::net::proxy::net::{canonical_host, dial, local_host, resolve};
use crate::os::macos::utils::escape;
use crate::os::unix::fs::path::resolve_path;
use anyhow::{Context, Result, bail};
use hyper::Uri;
use hyper::http::uri::Authority;
use std::collections::{HashMap, HashSet};
use std::env::var;
use std::path::Path;
use std::str::FromStr;
use std::sync::Arc;
use tokio::net::TcpStream;

pub(in crate::os::macos) struct Policy {
    rules: HashMap<String, HashSet<Option<u16>>>,
    pub(in crate::os::macos::net::proxy) local: Arc<HashSet<String>>,
}

pub(in crate::os::macos::net::proxy) struct Target {
    pub(in crate::os::macos::net::proxy) host: String,
    pub(in crate::os::macos::net::proxy) port: Option<u16>,
}

impl Policy {
    pub(in crate::os::macos) async fn build(
        items: Option<&[NetworkConfigItem]>,
        cwd: &Path,
    ) -> Result<(Self, String)> {
        let mut rules: HashMap<String, HashSet<Option<u16>>> = HashMap::new();
        let mut local = HashSet::new();
        let mut sbpl = HashSet::new();
        let home = var("HOME").context("HOME not set")?;
        for item in items.unwrap_or_default() {
            if item.address.is_empty() {
                bail!("network.allow address must not be empty");
            }
            match &item.protocol {
                Http | Socket => {
                    let target = Target::parse(&item.address)?;
                    if local_host(&target.host) {
                        local.insert(target.host.clone());
                    }
                    rules.entry(target.host).or_default().insert(target.port);
                }
                MachLookup => {
                    sbpl.insert(format!(
                        "(allow mach-lookup (global-name \"{}\"))",
                        escape(&item.address)
                    ));
                }
                UnixSocket => {
                    let path = resolve_path(&item.address, cwd, &home).await;
                    sbpl.insert(format!(
                        "(allow network-outbound (remote unix-socket (path-literal \"{}\")))",
                        escape(&path.to_string_lossy())
                    ));
                }
            }
        }
        let sbpl = sbpl.into_iter().collect::<Vec<_>>().join("\n");
        Ok((Self { rules, local: Arc::new(local) }, sbpl))
    }

    pub(in crate::os::macos) fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    pub(in crate::os::macos::net::proxy) fn allowed(&self, host: &str, port: u16) -> bool {
        let host = canonical_host(host);
        let Some(ports) = self.rules.get(&*host) else {
            return false;
        };
        ports.contains(&Some(port)) || ports.contains(&None)
    }

    pub(in crate::os::macos::net::proxy) async fn connect(
        &self,
        host: &str,
        port: u16,
    ) -> Result<TcpStream> {
        if !self.allowed(host, port) {
            bail!("destination denied");
        }
        Ok(dial(&resolve(host, port, &self.local).await?).await?)
    }
}

impl Target {
    pub(in crate::os::macos::net::proxy) fn scheme_to_port(uri: &Uri) -> Result<u16> {
        Ok(match uri.scheme_str() {
            Some("http") => 80,
            Some("https") => 443,
            Some("socks5") | Some("socks5h") | Some("socks4") | Some("socks4a") => 1080,
            None => 80,
            _ => bail!("network.allow address is not supported"),
        })
    }

    pub(in crate::os::macos::net::proxy) fn is_tls(uri: &Uri) -> bool {
        uri.scheme_str() == Some("https")
    }

    pub(in crate::os::macos::net::proxy) fn parse(address: &str) -> Result<Self> {
        if address.chars().any(char::is_control) || address.contains('@') {
            bail!("network.allow contains forbidden characters");
        }
        let (authority, port) = if address.contains("://") {
            let uri = Uri::from_str(address).context("invalid network.allow URL")?;
            if uri.path_and_query().is_some_and(|pq| pq.as_str() != "/") {
                bail!("network.allow URL must not contain a path or query");
            }
            let authority = uri.authority().context("network.allow URL has no authority")?.clone();
            let port = authority.port_u16().or(Some(Self::scheme_to_port(&uri)?));
            (authority, port)
        } else {
            let authority =
                Authority::from_str(address).context("invalid network.allow authority")?;
            let port = authority.port_u16();
            (authority, port)
        };
        Ok(Self { host: canonical_host(authority.host()).into_owned(), port })
    }

    pub(in crate::os::macos::net::proxy) fn authority(&self) -> String {
        let host =
            if self.host.contains(':') { format!("[{}]", self.host) } else { self.host.clone() };
        match self.port {
            Some(port) => format!("{host}:{port}"),
            None => host,
        }
    }

    pub(in crate::os::macos::net::proxy) fn uri(&self, original: &Uri, tls: bool) -> Result<Uri> {
        let path = original.path_and_query().map(|pq| pq.as_str()).unwrap_or("/");
        Ok(format!("{}://{}{}", if tls { "https" } else { "http" }, self.authority(), path)
            .parse()?)
    }
}
