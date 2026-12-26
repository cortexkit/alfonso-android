//! A thread that is there only as long as it has something to do, seen from the work loop.

use std::sync::mpsc::{Receiver, Sender, channel};

/// Begins the thread, which does all jobs that come until nobody can send any more. Says whether there is one.
pub(crate) type Begin<Job> = Box<dyn FnMut(Receiver<Job>) -> bool + Send>;

/// The loop's side of such a thread. Each job ends with one message to the loop, so the loop knows when nothing is left.
///
/// The next thread begins only when the last one has done everything. So the jobs of two threads never overtake each other.
pub(crate) struct Bench<Job> {
    begin: Begin<Job>,
    jobs: Option<Sender<Job>>,
    /// So many jobs were given and haven't ended.
    open: usize,
}

impl<Job> Bench<Job> {
    pub fn new(begin: Begin<Job>) -> Self {
        Self {
            begin,
            jobs: None,
            open: 0,
        }
    }

    /// Gives the job, or gives it back when the phone is out of threads.
    pub fn give(&mut self, job: Job) -> Result<(), Job> {
        if self.jobs.is_none() {
            let (jobs, to_do) = channel();
            self.jobs = (self.begin)(to_do).then_some(jobs);
        }
        let left = match &self.jobs {
            Some(jobs) => jobs.send(job).map_err(|error| error.0),
            None => Err(job),
        };
        if left.is_ok() {
            self.open += 1;
        }
        left
    }

    /// A job is under way.
    pub fn is_busy(&self) -> bool {
        self.open > 0
    }

    /// A job has ended.
    pub fn is_done(&mut self) {
        self.open = self.open.saturating_sub(1);
    }

    /// Lets the thread go if nothing is left for it. To be said at the end of each turn, when what follows from the last job was
    /// given already.
    pub fn rest(&mut self) {
        if self.open == 0 {
            self.jobs = None;
        }
    }
}
