use std::future::Future;
use std::sync::OnceLock;
use std::sync::mpsc::channel;
use tokio::runtime::Runtime;
use tokio::sync::Semaphore;

pub(in crate::blitz) struct Engine {
    io_runtime: Runtime,
    pub(in crate::blitz) page_slots: Semaphore,
    pub(in crate::blitz) request_slots: Semaphore,
}

impl Engine {
    fn new() -> Self {
        let io_runtime = Runtime::new().expect("failed to start the web engine's tokio runtime");
        Self { io_runtime, page_slots: Semaphore::new(4), request_slots: Semaphore::new(64) }
    }

    pub(in crate::blitz) fn get() -> &'static Engine {
        static ENGINE: OnceLock<Engine> = OnceLock::new();
        ENGINE.get_or_init(Engine::new)
    }

    pub(in crate::blitz) fn run_blocking<F, T>(&'static self, future: F) -> T
    where
        F: Future<Output = T> + Send + 'static,
        T: Send + 'static,
    {
        let (tx, rx) = channel();
        self.io_runtime.spawn(async move {
            let _ = tx.send(future.await);
        });
        rx.recv().expect("engine task dropped its result sender")
    }
}
