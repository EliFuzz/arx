use crate::blitz::Limit;
use anyhow::{Result, anyhow};
use std::error::Error;
use std::fmt::{Display, Formatter, Result as FormatResult};
use std::future::Future;
use std::time::Duration;
use tokio::time::timeout;

#[derive(Clone, Copy)]
pub(in crate::blitz) struct ResponseLimit {
    pub(in crate::blitz) body_bytes: u64,
    pub(in crate::blitz) headers: usize,
    pub(in crate::blitz) read_timeout: Duration,
}

#[derive(Debug, PartialEq)]
pub(in crate::blitz) enum LimitExceeded {
    Body,
    Headers,
}

impl Display for LimitExceeded {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
        formatter.write_str(match self {
            Self::Body => "response too large",
            Self::Headers => "too many response headers",
        })
    }
}

impl Error for LimitExceeded {}

impl From<&Limit> for ResponseLimit {
    fn from(limit: &Limit) -> Self {
        Self {
            body_bytes: limit.document_size_bytes(),
            headers: limit.response_headers as usize,
            read_timeout: Duration::from_secs(limit.read_timeout_sec),
        }
    }
}

impl ResponseLimit {
    pub(in crate::blitz) async fn timed_read<T>(self, read: impl Future<Output = T>) -> Result<T> {
        timeout(self.read_timeout, read).await.map_err(|_| anyhow!("read timed out"))
    }

    pub(in crate::blitz) fn ensure_headers(self, count: usize) -> Result<(), LimitExceeded> {
        (count <= self.headers).then_some(()).ok_or(LimitExceeded::Headers)
    }

    pub(in crate::blitz) fn ensure_body(self, bytes: u64) -> Result<(), LimitExceeded> {
        (bytes <= self.body_bytes).then_some(()).ok_or(LimitExceeded::Body)
    }
}
