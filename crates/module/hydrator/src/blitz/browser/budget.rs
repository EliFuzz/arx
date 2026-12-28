use crate::blitz::Limit;
use anyhow::{Result, anyhow, ensure};
use std::future::Future;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;
use tokio::sync::{Semaphore, SemaphorePermit};
use tokio::time::{Instant, timeout_at};
use tokio_util::sync::CancellationToken;

#[derive(Clone)]
pub(in crate::blitz) struct Budget {
    deadline: Instant,
    redirects_left: Arc<AtomicU32>,
    cancellation: CancellationToken,
}

impl Budget {
    pub(in crate::blitz) fn new(limit: &Limit) -> Self {
        Self {
            deadline: Instant::now() + Duration::from_secs(limit.document_timeout_sec),
            redirects_left: Arc::new(AtomicU32::new(limit.redirects)),
            cancellation: CancellationToken::new(),
        }
    }

    pub(in crate::blitz) fn with_cancellation(self, cancellation: CancellationToken) -> Self {
        Self { cancellation, ..self }
    }

    pub(in crate::blitz) fn with_fresh_redirects(&self, limit: &Limit) -> Self {
        Self { redirects_left: Arc::new(AtomicU32::new(limit.redirects)), ..self.clone() }
    }

    pub(in crate::blitz) fn remaining(&self) -> Result<Duration> {
        let remaining = self.deadline.saturating_duration_since(Instant::now());
        ensure!(!remaining.is_zero(), "fetch timed out");
        Ok(remaining)
    }

    pub(in crate::blitz) fn spend_redirect(&self) -> Result<()> {
        self.redirects_left
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |left| left.checked_sub(1))
            .map(drop)
            .map_err(|_| anyhow!("too many redirects"))
    }

    pub(in crate::blitz) async fn until_cancelled<T>(
        &self,
        future: impl Future<Output = Result<T>>,
    ) -> Result<T> {
        self.cancellation
            .run_until_cancelled(future)
            .await
            .unwrap_or_else(|| Err(anyhow!("fetch cancelled")))
    }

    pub(in crate::blitz) async fn run<T>(
        &self,
        future: impl Future<Output = Result<T>>,
    ) -> Result<T> {
        self.until_cancelled(async {
            timeout_at(self.deadline, future).await.map_err(|_| anyhow!("fetch timed out"))?
        })
        .await
    }

    pub(in crate::blitz) async fn acquire<'slots>(
        &self,
        slots: &'slots Semaphore,
    ) -> Result<SemaphorePermit<'slots>> {
        self.run(async { slots.acquire().await.map_err(|_| anyhow!("engine shutting down")) }).await
    }
}
