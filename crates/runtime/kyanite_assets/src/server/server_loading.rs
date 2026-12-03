//! Starting loads: background requests, blocking loads and hot reloads.

use std::any::TypeId;
use std::sync::Arc;

use kyanite_core::KyResult;

use super::load_job::{CompletedLoad, LoadJob};
use super::sync::{lock, read, write};
use super::tracking::LoadTicket;
use super::worker_pool::WorkerPool;
use super::{AssetServer, LoadState};
use crate::loader::ErasedLoader;
use crate::{Asset, AssetPath, Handle, LoadContext};

impl AssetServer {
    /// Starts a background load of `path` as `T` unless already requested; returns the raw id.
    pub(super) fn request_background<T: Asset>(&self, path: &AssetPath) -> u64 {
        let type_id = TypeId::of::<T>();
        let mut tracking = lock(&self.tracking);
        if let Some((raw_id, _)) = tracking.get(type_id, path) {
            return raw_id;
        }
        let ticket = tracking.begin(type_id, std::any::type_name::<T>(), path);
        drop(tracking);
        self.start(ticket.clone());
        ticket.raw_id
    }

    /// Loads on this thread; the result is applied at the next `PreUpdate`.
    pub(super) fn load_now<T: Asset>(&self, path: AssetPath) -> KyResult<Handle<T>> {
        let type_id = TypeId::of::<T>();
        let ticket = {
            let mut tracking = lock(&self.tracking);
            if let Some((raw_id, LoadState::Loaded)) = tracking.get(type_id, &path) {
                return Ok(Handle::with_id(Some(path), raw_id));
            }
            tracking.begin(type_id, std::any::type_name::<T>(), &path)
        };
        let completed = match self.prepare(ticket.clone()) {
            Ok(job) => job.run(),
            Err(error) => CompletedLoad { ticket, result: Err(error) },
        };
        match completed.result {
            Ok(asset) => {
                let raw_id = completed.ticket.raw_id;
                let _ =
                    self.completed_sender.send(CompletedLoad { ticket: completed.ticket, result: Ok(asset) });
                Ok(Handle::with_id(Some(path), raw_id))
            }
            Err(error) => {
                lock(&self.tracking).fail(&completed.ticket, error.report());
                Err(error)
            }
        }
    }

    /// Reloads every asset type loaded from `path` (hot reload).
    pub(super) fn reload(&self, path: &AssetPath) {
        let tickets = lock(&self.tracking).begin_reloads(path);
        if !tickets.is_empty() {
            tracing::info!("reloading changed asset `{path}`");
        }
        for ticket in tickets {
            self.start(ticket);
        }
    }

    /// Adds a loader (the most recent wins for a shared extension and type).
    pub(crate) fn add_loader(&self, loader: Arc<dyn ErasedLoader>) {
        write(&self.loaders).add(loader);
    }

    /// Validates, finds the loader and submits the job, or records and logs the failure.
    fn start(&self, ticket: LoadTicket) {
        match self.prepare(ticket.clone()) {
            Ok(job) => self.workers().submit(job),
            Err(error) => {
                tracing::error!("{error}");
                lock(&self.tracking).fail(&ticket, error.report());
            }
        }
    }

    fn prepare(&self, ticket: LoadTicket) -> KyResult<LoadJob> {
        ticket.path.validate()?;
        let loader = read(&self.loaders).find(ticket.type_id, ticket.type_name, &ticket.path)?;
        let context = LoadContext::new(self.root.clone(), ticket.path.clone());
        Ok(LoadJob { loader, context, ticket })
    }

    fn workers(&self) -> &WorkerPool {
        self.workers.get_or_init(|| WorkerPool::start(self.completed_sender.clone()))
    }
}
