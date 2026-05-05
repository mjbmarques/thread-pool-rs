use std::sync::atomic::{AtomicU64, Ordering};
use crate::thpool::worker::Worker;

#[derive(Debug)]
pub struct ThreadPool<F> {
    inner: Inner<F>,
}

#[derive(Debug)]
pub struct Inner<F> {
    worker_capacity: u32,
    active_workers: u32,
    workers: Vec<Worker<F>>
}

#[derive(Debug)]
pub enum ThPoolError {
    Invalid,
    Unknown,
}

static NEXT_WORKER_ID: AtomicU64 = AtomicU64::new(1);

impl<F> ThreadPool<F> {

    pub fn new(worker_capacity: u32) -> ThreadPool<F> {
        Self {
            inner: Inner {
                worker_capacity,
                active_workers: 0,
                workers: Vec::new()
            }
        }
    }

    pub fn execute(&mut self, closure: F) -> Result<u64, ThPoolError>
    where F: FnOnce() + Send + 'static {
        let new_worker: Worker<F> = Worker::new(NEXT_WORKER_ID.fetch_add(1, Ordering::Relaxed), closure);
        self.inner.workers.push(new_worker);
        Ok(1)
    }

    // pub fn submit<F, T>(&self, job: F) -> Result<JobHandle<T>, PoolError>
    // where
    //     F: FnOnce() -> T + Send + 'static,
    //     T: Send + 'static {}
}