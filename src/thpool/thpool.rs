use crate::thpool::job::Job;
use crate::thpool::worker::Worker;

#[derive(Debug)]
pub struct ThreadPool {
    inner: Inner,
}

#[derive(Debug)]
pub struct Inner {
    worker_capacity: u32,
    active_workers: u32,
    workers: Vec<Worker>,
    jobs: Vec<Job>
}

#[derive(Debug)]
pub enum ThPoolError {
    Invalid,
    Unknown,
}

impl ThreadPool {

    pub fn new(worker_capacity: u32) -> ThreadPool {
        Self {
            inner: Inner {
                worker_capacity,
                active_workers: 0,
                workers: Vec::new()
            }
        }
    }

    pub fn execute(&mut self, closure: Job) -> Result<u64, ThPoolError> {
        let new_worker: Worker = Worker::new();
        self.inner.jobs.push(closure);
        Ok(1)
    }

    // pub fn submit<F, T>(&self, job: F) -> Result<JobHandle<T>, PoolError>
    // where
    //     F: FnOnce() -> T + Send + 'static,
    //     T: Send + 'static {}
}