use anyhow::{Result, ensure};
use std::collections::HashSet;
use std::sync::Arc;
use url::Url;

#[derive(Clone, Default)]
pub struct Config {
    pub limit: Limit,
    pub deny: Arc<HashSet<Box<str>>>,
    pub user_agents: Arc<Vec<UserAgent>>,
}

#[derive(Clone)]
pub struct Limit {
    pub redirects: u32,
    pub connect_timeout_sec: u64,
    pub read_timeout_sec: u64,
    pub document_timeout_sec: u64,
    pub document_size_mb: u64,
    pub response_headers: u32,
    pub url_length_kb: u64,
}

impl Default for Limit {
    fn default() -> Self {
        Self {
            redirects: 10,
            connect_timeout_sec: 3,
            read_timeout_sec: 3,
            document_timeout_sec: 60,
            document_size_mb: 8,
            response_headers: 100,
            url_length_kb: 8,
        }
    }
}

impl Limit {
    pub(in crate::blitz) fn document_size_bytes(&self) -> u64 {
        self.document_size_mb * 1024 * 1024
    }

    pub(in crate::blitz) fn ensure_url_length(&self, url: &Url) -> Result<()> {
        ensure!(
            url.as_str().len() as u64 <= self.url_length_kb * 1024,
            "url exceeds the configured length limit"
        );
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct UserAgent {
    pub user_agent: String,
    pub browser_name: String,
    pub browser_version: String,
    pub os_name: String,
    pub os_version: String,
    pub platform: String,
    pub cpu_architecture: String,
    pub cpu_bitness: String,
    pub ua_model: String,
    pub ua_wow64: bool,
    pub device_memory: u8,
    pub language: String,
    pub languages: Vec<String>,
    pub proxy: Option<String>,
    pub inner_width: u32,
    pub inner_height: u32,
    pub enforce_csp: bool,
}
