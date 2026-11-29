use std::future::Future;
use std::sync::OnceLock;

use tokio::runtime::{Builder, Runtime};

pub fn block_on<F>(future: F) -> F::Output
where
    F: Future,
{
    static RUNTIME: OnceLock<Runtime> = OnceLock::new();
    RUNTIME
        .get_or_init(|| {
            Builder::new_multi_thread().enable_io().build().expect("tokio runtime builds")
        })
        .block_on(future)
}
