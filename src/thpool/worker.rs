use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::thread::JoinHandle;
use crate::thpool::job::Job;

#[derive(Debug)]
pub struct Worker {
    id: u64,
    state: WorkerState,
    my_job: Option<MyJob>

}

#[derive(Debug)]
#[derive(PartialEq)]
pub enum WorkerState {
    Invalid,
    Waiting,
    NotStarted,
    InProgress,
    Completed,
    Failed
}

pub enum WorkerError {
    InvalidState
}

#[derive(Debug)]
pub struct MyJob {
    job_id: u64,
    handler: JoinHandle<()>
}

static NEXT_WORKER_ID: AtomicU64 = AtomicU64::new(1);

impl Worker {

    pub fn new() -> Worker {
            Self {
                id: NEXT_WORKER_ID.fetch_add(1, Ordering::Relaxed),
                state: WorkerState::Waiting,
                my_job: None
            }
    }

    pub fn execute(&mut self, job: Job) -> Result<(), WorkerError> {

        if WorkerState::Waiting != self.state {
            return Err(WorkerError::InvalidState);
        }
        self.state = WorkerState::InProgress;
        let handler: JoinHandle<()> = thread::spawn(job.closure);
        self.my_job = Some(MyJob { job.job_id, handler });
        Ok(())
    }
}