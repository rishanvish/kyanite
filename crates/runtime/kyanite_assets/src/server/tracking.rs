//! Bookkeeping of every requested (type, path) pair: id, state and load generation.

use std::any::TypeId;
use std::collections::HashMap;

use kyanite_core::ErrorReport;

use super::LoadState;
use crate::AssetPath;
use crate::handle::allocate_raw_id;

/// Identifies one load attempt. A result whose generation is not the latest is stale and dropped,
/// so an old reload finishing late never overwrites a newer one.
#[derive(Clone, Debug)]
pub(crate) struct LoadTicket {
    pub(crate) type_id: TypeId,
    pub(crate) type_name: &'static str,
    pub(crate) path: AssetPath,
    pub(crate) raw_id: u64,
    pub(crate) generation: u32,
}

struct Tracked {
    raw_id: u64,
    type_name: &'static str,
    state: LoadState,
    generation: u32,
}

#[derive(Default)]
pub(crate) struct Tracking {
    entries: HashMap<(TypeId, AssetPath), Tracked>,
}

impl Tracking {
    /// Id and state of a requested asset.
    pub(crate) fn get(&self, type_id: TypeId, path: &AssetPath) -> Option<(u64, &LoadState)> {
        self.entries.get(&(type_id, path.clone())).map(|tracked| (tracked.raw_id, &tracked.state))
    }

    /// Starts a new load attempt (first load or reload). A loaded asset stays `Loaded` while
    /// it reloads.
    pub(crate) fn begin(&mut self, type_id: TypeId, type_name: &'static str, path: &AssetPath) -> LoadTicket {
        let tracked = self.entries.entry((type_id, path.clone())).or_insert_with(|| Tracked {
            raw_id: allocate_raw_id(),
            type_name,
            state: LoadState::Loading,
            generation: 0,
        });
        tracked.generation = tracked.generation.wrapping_add(1);
        if tracked.state != LoadState::Loaded {
            tracked.state = LoadState::Loading;
        }
        LoadTicket {
            type_id,
            type_name,
            path: path.clone(),
            raw_id: tracked.raw_id,
            generation: tracked.generation,
        }
    }

    /// Starts a reload of every asset type loaded from `path`.
    pub(crate) fn begin_reloads(&mut self, path: &AssetPath) -> Vec<LoadTicket> {
        let keys: Vec<(TypeId, &'static str)> = self
            .entries
            .iter()
            .filter(|((_, tracked_path), _)| tracked_path == path)
            .map(|((type_id, _), tracked)| (*type_id, tracked.type_name))
            .collect();
        keys.into_iter().map(|(type_id, type_name)| self.begin(type_id, type_name, path)).collect()
    }

    /// Marks the attempt finished. Returns `false` if the ticket is stale.
    pub(crate) fn finish(&mut self, ticket: &LoadTicket) -> bool {
        match self.current(ticket) {
            Some(tracked) => {
                tracked.state = LoadState::Loaded;
                true
            }
            None => false,
        }
    }

    /// Marks the attempt failed (a loaded asset keeps its previous version and stays `Loaded`).
    /// Returns `false` if the ticket is stale.
    pub(crate) fn fail(&mut self, ticket: &LoadTicket, report: ErrorReport) -> bool {
        match self.current(ticket) {
            Some(tracked) => {
                if tracked.state != LoadState::Loaded {
                    tracked.state = LoadState::Failed(report);
                }
                true
            }
            None => false,
        }
    }

    fn current(&mut self, ticket: &LoadTicket) -> Option<&mut Tracked> {
        self.entries
            .get_mut(&(ticket.type_id, ticket.path.clone()))
            .filter(|tracked| tracked.generation == ticket.generation)
    }
}
