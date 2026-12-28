use std::collections::HashMap;
use std::future::Future;
use std::mem::take;
use std::sync::{Arc, Mutex};
use tokio::runtime::Handle;
use tokio::task::AbortHandle;

pub(in crate::blitz) const MAX_PENDING_REQUESTS: usize = 256;

type PendingTasks = Arc<Mutex<HashMap<u64, AbortHandle>>>;

struct Registration {
    id: u64,
    pending: PendingTasks,
}

impl Drop for Registration {
    fn drop(&mut self) {
        self.pending.lock().expect("pending request tasks lock").remove(&self.id);
    }
}

pub(in crate::blitz) struct RequestTasks {
    runtime: Handle,
    pending: PendingTasks,
}

impl RequestTasks {
    pub(in crate::blitz) fn new(runtime: Handle) -> Self {
        Self { runtime, pending: PendingTasks::default() }
    }

    pub(in crate::blitz) fn spawn(
        &self,
        id: u64,
        task: impl Future<Output = ()> + Send + 'static,
    ) -> bool {
        let mut pending = self.pending.lock().expect("pending request tasks lock");
        if pending.len() >= MAX_PENDING_REQUESTS || pending.contains_key(&id) {
            return false;
        }
        let registration = Registration { id, pending: Arc::clone(&self.pending) };
        let handle = self.runtime.spawn(async move {
            let _registration = registration;
            task.await;
        });
        pending.insert(id, handle.abort_handle());
        true
    }

    pub(in crate::blitz) fn cancel(&self, id: u64) {
        let handle = self.pending.lock().expect("pending request tasks lock").remove(&id);
        if let Some(handle) = handle {
            handle.abort();
        }
    }
}

impl Drop for RequestTasks {
    fn drop(&mut self) {
        let pending = take(&mut *self.pending.lock().expect("pending request tasks lock"));
        for handle in pending.into_values() {
            handle.abort();
        }
    }
}
