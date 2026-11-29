use anyhow::{Error, Result};
use std::future::Future;
use std::panic::resume_unwind;
use std::pin::Pin;
use std::thread::available_parallelism;
use tokio::runtime::Builder;
use tokio::select;
use tokio::sync::mpsc::error::TryRecvError::{Disconnected, Empty};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::task::{JoinError, JoinSet};

type BoxFuture<T> = Pin<Box<dyn Future<Output = T> + Send + 'static>>;

pub struct TaskPool<T> {
    limit: usize,
    tx: Option<UnboundedSender<BoxFuture<T>>>,
    rx: UnboundedReceiver<BoxFuture<T>>,
    set: JoinSet<T>,
}

impl<T: Send + 'static> TaskPool<T> {
    pub fn new(limit: usize) -> Self {
        let (tx, rx) = unbounded_channel();
        Self { limit: limit.max(1), tx: Some(tx), rx, set: JoinSet::new() }
    }

    pub fn spawn<F>(&mut self, future: F)
    where
        F: Future<Output = T> + Send + 'static,
    {
        if let Some(tx) = &self.tx {
            let _ = tx.send(Box::pin(future));
        }
        self.spawn_ready();
    }

    pub async fn join_next(&mut self) -> Option<Result<T, JoinError>> {
        self.spawn_ready();
        if self.set.is_empty() {
            return None;
        }
        let result = self.set.join_next().await;
        self.spawn_ready();
        result
    }

    pub fn len(&self) -> usize {
        self.set.len() + self.rx.len()
    }

    pub fn is_empty(&self) -> bool {
        self.set.is_empty() && self.rx.len() == 0
    }

    pub fn abort_all(&mut self) {
        self.tx = None;
        self.rx.close();
        while self.rx.try_recv().is_ok() {}
        self.set.abort_all();
    }

    fn spawn_ready(&mut self) {
        while self.set.len() < self.limit {
            match self.rx.try_recv() {
                Ok(future) => self.set.spawn(future),
                Err(Empty | Disconnected) => break,
            };
        }
    }

    fn handle(&self) -> TaskPoolHandle<T> {
        TaskPoolHandle { tx: self.tx.as_ref().expect("task pool closed").clone() }
    }

    fn close(&mut self) {
        self.tx = None;
    }

    pub async fn run_tasks<P, PF, C, CF>(
        limit: usize,
        producer: P,
        mut consumer: C,
    ) -> Result<(), JoinError>
    where
        P: FnOnce(TaskPoolHandle<T>) -> PF,
        PF: Future<Output = ()>,
        C: FnMut(T) -> CF,
        CF: Future<Output = ()>,
    {
        let mut pool = TaskPool::<T>::new(limit);
        let mut producer_fut = Box::pin(producer(pool.handle()));
        let mut producing = true;
        let mut receiving = true;
        loop {
            select! {
                biased;
                _ = &mut producer_fut, if producing => {
                    producing = false;
                    pool.close();
                }
                maybe = pool.rx.recv(), if receiving && pool.set.len() < pool.limit => {
                    match maybe {
                        Some(future) => {
                            pool.set.spawn(future);
                        }
                        None => receiving = false,
                    }
                }
                joined = pool.set.join_next(), if !pool.set.is_empty() => {
                    match joined {
                        Some(Ok(value)) => consumer(value).await,
                        Some(Err(error)) if error.is_panic() => {
                            resume_unwind(error.into_panic())
                        }
                        Some(Err(error)) => return Err(error),
                        None => {}
                    }
                }
                else => break,
            }
            if !producing && !receiving && pool.set.is_empty() {
                break;
            }
        }
        Ok(())
    }

    pub fn run_threads<P, PF, C, CF>(producer: P, consumer: C) -> Result<()>
    where
        P: FnOnce(TaskPoolHandle<T>) -> PF,
        PF: Future<Output = ()>,
        C: FnMut(T) -> CF,
        CF: Future<Output = ()>,
    {
        let runtime = Builder::new_multi_thread().enable_io().build()?;
        let limit = available_parallelism().map(|value| value.get()).unwrap_or(1);
        runtime.block_on(Self::run_tasks(limit, producer, consumer)).map_err(Error::from)?;
        Ok(())
    }
}

pub struct TaskPoolHandle<T> {
    tx: UnboundedSender<BoxFuture<T>>,
}

impl<T: Send + 'static> TaskPoolHandle<T> {
    pub fn spawn<F>(&self, future: F)
    where
        F: Future<Output = T> + Send + 'static,
    {
        let _ = self.tx.send(Box::pin(future));
    }
}

impl<T> Clone for TaskPoolHandle<T> {
    fn clone(&self) -> Self {
        Self { tx: self.tx.clone() }
    }
}
