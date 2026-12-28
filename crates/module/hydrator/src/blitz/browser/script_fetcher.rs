use blitz_script::{FetchError, ScriptFetcher};
use futures_util::future::BoxFuture;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::runtime::Handle;
use tokio::task::JoinHandle;
use url::Url;

pub(in crate::blitz) type ScriptLoad =
    Arc<dyn Fn(Url) -> BoxFuture<'static, Option<String>> + Send + Sync>;

pub(in crate::blitz) struct PrefetchingScriptFetcher {
    runtime: Handle,
    load: ScriptLoad,
    prefetched: RefCell<HashMap<Url, JoinHandle<Option<String>>>>,
}

impl PrefetchingScriptFetcher {
    pub(in crate::blitz) fn new(runtime: Handle, load: ScriptLoad) -> Self {
        Self { runtime, load, prefetched: RefCell::new(HashMap::new()) }
    }

    pub(in crate::blitz) fn prefetch(&self, urls: impl IntoIterator<Item = Url>) {
        let mut prefetched = self.prefetched.borrow_mut();
        for url in urls {
            prefetched.entry(url.clone()).or_insert_with(|| self.spawn_load(url));
        }
    }

    fn spawn_load(&self, url: Url) -> JoinHandle<Option<String>> {
        self.runtime.spawn((self.load)(url))
    }
}

impl ScriptFetcher for PrefetchingScriptFetcher {
    fn fetch(&self, url: &Url) -> Result<String, FetchError> {
        let pending = self
            .prefetched
            .borrow_mut()
            .remove(url)
            .unwrap_or_else(|| self.spawn_load(url.clone()));
        self.runtime
            .block_on(pending)
            .ok()
            .flatten()
            .ok_or_else(|| FetchError::InvalidData(format!("{url} could not be loaded")))
    }
}
