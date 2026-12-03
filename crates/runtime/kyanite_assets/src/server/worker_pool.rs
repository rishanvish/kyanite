//! A few std threads that run load jobs in the background.

use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};

use super::load_job::{CompletedLoad, LoadJob};
use super::sync::lock;

/// Loads are mostly I/O and decoding; a few threads are enough for small games.
const MAX_WORKERS: usize = 4;

/// Threads stop when the pool (and so the job sender) is dropped with the `AssetServer`.
pub(crate) struct WorkerPool {
    jobs: Sender<LoadJob>,
    completed: Sender<CompletedLoad>,
    worker_count: usize,
}

impl WorkerPool {
    pub(crate) fn start(completed: Sender<CompletedLoad>) -> Self {
        let (jobs, job_receiver) = mpsc::channel::<LoadJob>();
        let job_receiver = Arc::new(Mutex::new(job_receiver));
        let wanted = std::thread::available_parallelism().map_or(2, usize::from).clamp(1, MAX_WORKERS);
        let mut worker_count = 0;
        for index in 0..wanted {
            let receiver = Arc::clone(&job_receiver);
            let sender = completed.clone();
            let spawned = std::thread::Builder::new()
                .name(format!("kyanite-assets-{index}"))
                .spawn(move || worker_loop(&receiver, &sender));
            match spawned {
                Ok(_) => worker_count += 1,
                Err(error) => tracing::warn!("could not start asset loading thread {index}: {error}"),
            }
        }
        if worker_count == 0 {
            tracing::warn!("no asset loading thread could start; assets load on the main thread");
        }
        Self { jobs, completed, worker_count }
    }

    /// Runs the job on a worker, or right here if no worker is available.
    pub(crate) fn submit(&self, job: LoadJob) {
        if self.worker_count == 0 {
            let _ = self.completed.send(job.run());
            return;
        }
        if let Err(mpsc::SendError(job)) = self.jobs.send(job) {
            let _ = self.completed.send(job.run());
        }
    }
}

fn worker_loop(jobs: &Mutex<Receiver<LoadJob>>, completed: &Sender<CompletedLoad>) {
    loop {
        let next = lock(jobs).recv();
        let Ok(job) = next else { return };
        if completed.send(job.run()).is_err() {
            return;
        }
    }
}
