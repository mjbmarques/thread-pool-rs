
#[derive(Debug)]
pub struct Worker<F> {
    id: u64,
    state: WorkerState,
    job: F
}

#[derive(Debug)]
pub enum WorkerState {
    Invalid,
    NotStarted,
    Completed
}

impl<F> Worker<F> {
    pub fn new(id: u64, closure: F) -> Worker<F>
    where F: FnOnce() + Send + 'static {
            Self {
                id: id,
                state: WorkerState::NotStarted,
                job: closure
            }
    }
}