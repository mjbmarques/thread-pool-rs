use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug)]
pub struct Job {
    pub id: u64,
    pub closure: Box<dyn FnOnce() + Send + 'static>
}


static NEXT_JOB_ID: AtomicU64 = AtomicU64::new(1);
impl Job {
    pub fn new(closure: Box<dyn FnOnce() + Send + 'static>) -> Job {
        Self {
            id: NEXT_JOB_ID.fetch_add(1, Ordering::Relaxed),
            closure: closure
        }
    }
}