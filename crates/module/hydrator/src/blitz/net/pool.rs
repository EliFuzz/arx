use bytes::Bytes;
use http2::client::SendRequest;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const IDLE_TIMEOUT: Duration = Duration::from_secs(300);
const MAX_ENTRIES: usize = 512;

struct PoolEntry {
    sender: SendRequest<Bytes>,
    last_used: Instant,
}

#[derive(Clone, Default)]
pub(in crate::blitz) struct ConnectionPool {
    inner: Arc<Mutex<HashMap<(String, u16), PoolEntry>>>,
}

impl ConnectionPool {
    pub(in crate::blitz) async fn get_and_touch(
        &self,
        host: &str,
        port: u16,
    ) -> Option<SendRequest<Bytes>> {
        let mut pool = self.inner.lock().expect("pool lock");
        let key = (host.to_owned(), port);
        let entry = pool.get_mut(&key)?;
        if entry.last_used.elapsed() >= IDLE_TIMEOUT {
            pool.remove(&key);
            return None;
        }
        entry.last_used = Instant::now();
        Some(entry.sender.clone())
    }

    pub(in crate::blitz) async fn put(&self, host: &str, port: u16, sender: SendRequest<Bytes>) {
        let mut pool = self.inner.lock().expect("pool lock");
        if pool.len() >= MAX_ENTRIES {
            pool.retain(|_, entry| entry.last_used.elapsed() < IDLE_TIMEOUT);
        }
        let key = (host.to_owned(), port);
        if pool.len() >= MAX_ENTRIES && !pool.contains_key(&key) {
            return;
        }
        pool.insert(key, PoolEntry { sender, last_used: Instant::now() });
    }

    pub(in crate::blitz) async fn evict(&self, host: &str, port: u16) {
        self.inner.lock().expect("pool lock").remove(&(host.to_owned(), port));
    }
}
