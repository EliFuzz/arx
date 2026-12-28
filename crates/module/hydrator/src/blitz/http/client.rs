use crate::blitz::browser::WebStorage;
use crate::blitz::net::{
    ConnectionPool, CookieJar, DnsCache, IoStream, LimitExceeded, ProxyConfig, RawResponse,
    ResponseLimit, chrome_connector, h2_handshake, h2_request,
};
use crate::blitz::{Config, Limit, UserAgent};
use anyhow::Result;
use boring2::ssl::SslConnector;
use http::Method;
use http::response::Parts;
use std::collections::HashSet;
use std::sync::{Arc, RwLock};
use tokio::spawn;
use tokio::sync::Mutex;
use tokio_boring2::SslStream;

type H1OnlyHosts = HashSet<(Arc<str>, u16)>;

#[derive(Clone)]
pub(in crate::blitz) struct Client {
    pub(in crate::blitz) profile: UserAgent,
    pub(in crate::blitz) limit: Limit,
    pub(in crate::blitz) dns: DnsCache,
    pub(in crate::blitz) pool: ConnectionPool,
    pub(in crate::blitz) connector: Arc<SslConnector>,
    pub(in crate::blitz) proxy: Option<ProxyConfig>,
    pub(in crate::blitz) cookies: Arc<Mutex<CookieJar>>,
    pub(in crate::blitz) accept_ch: Arc<Mutex<HashSet<String>>>,
    pub(in crate::blitz) storage: Arc<WebStorage>,
    h1_only: Arc<RwLock<H1OnlyHosts>>,
}

impl Client {
    pub(in crate::blitz) fn new(config: &Config, profile: &UserAgent) -> Result<Self> {
        Ok(Self {
            profile: profile.clone(),
            limit: config.limit.clone(),
            dns: DnsCache::default(),
            pool: ConnectionPool::default(),
            connector: Arc::new(chrome_connector(profile)?),
            proxy: ProxyConfig::resolve(profile.proxy.as_deref())?,
            cookies: Arc::new(Mutex::new(CookieJar::new())),
            accept_ch: Arc::new(Mutex::new(HashSet::new())),
            storage: Arc::new(WebStorage::default()),
            h1_only: Arc::new(RwLock::new(HashSet::new())),
        })
    }

    pub(in crate::blitz) async fn h1_only_contains(&self, host: &str, port: u16) -> bool {
        let set = self.h1_only.read().expect("h1_only lock");
        set.contains(&(Arc::<str>::from(host), port))
    }

    pub(in crate::blitz) async fn h1_only_insert(&self, host: &str, port: u16) {
        let mut set = self.h1_only.write().expect("h1_only lock");
        if set.len() < 512 {
            set.insert((Arc::<str>::from(host), port));
        }
    }

    pub async fn pooled_h2_exchange(
        &self,
        (host, port): (&str, u16),
        method: &Method,
        uri: &str,
        headers: &[(String, String)],
        body: Option<&[u8]>,
    ) -> Result<Option<RawResponse>> {
        let Some(mut sender) = self.pool.get_and_touch(host, port).await else {
            return Ok(None);
        };
        match h2_request(
            &mut sender,
            method.as_str(),
            uri,
            headers,
            body,
            ResponseLimit::from(&self.limit),
        )
        .await
        {
            Ok((parts, data)) => Ok(Some(raw_response(parts, data))),
            Err(error) if error.is::<LimitExceeded>() => Err(error),
            Err(_) => {
                self.pool.evict(host, port).await;
                Ok(None)
            }
        }
    }

    pub(in crate::blitz) async fn h2_exchange(
        &self,
        (host, port): (&str, u16),
        tls: SslStream<Box<dyn IoStream>>,
        method: &Method,
        uri: &str,
        headers: &[(String, String)],
        body: Option<&[u8]>,
    ) -> Result<RawResponse> {
        let limit = ResponseLimit::from(&self.limit);
        let (mut sender, conn) = h2_handshake(tls, &self.profile).await?;
        spawn(async move {
            let _ = conn.await;
        });
        let (parts, data) =
            h2_request(&mut sender, method.as_str(), uri, headers, body, limit).await?;
        self.pool.put(host, port, sender).await;
        Ok(raw_response(parts, data))
    }
}

fn raw_response(parts: Parts, body: Vec<u8>) -> RawResponse {
    let headers = parts
        .headers
        .iter()
        .map(|(name, value)| (name.to_string(), value.to_str().unwrap_or_default().to_owned()))
        .collect();
    RawResponse { status: parts.status.as_u16(), headers, body }
}
