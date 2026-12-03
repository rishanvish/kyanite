//! The `PreUpdate` system that moves finished loads into `Assets<T>` and starts hot reloads.

use std::any::TypeId;
use std::time::Instant;

use kyanite_core::{KyError, codes};
use kyanite_ecs::prelude::{Mut, World};

use super::AssetServer;
use super::load_job::CompletedLoad;
use super::sync::{lock, read, write};
use crate::loader::ErasedAsset;
use crate::{Asset, AssetPath, Assets};

/// Inserts a decoded asset of a type known only by `TypeId` into its `Assets<T>`.
pub(crate) type ApplyFn = fn(&mut World, u64, AssetPath, ErasedAsset);

/// Exclusive system in `PreUpdate`: starts reloads of changed files, then applies every
/// finished load. Does not allocate when nothing happened.
pub(crate) fn apply_asset_changes(world: &mut World) {
    world.resource_scope(|world, server: Mut<AssetServer>| {
        server.reload_changed_files();
        server.apply_completed_loads(world);
    });
}

impl AssetServer {
    /// Makes finished loads of `T` go into `Assets<T>`.
    pub(crate) fn register_applier<T: Asset>(&self) {
        write(&self.appliers).insert(TypeId::of::<T>(), apply_loaded::<T>);
    }

    fn reload_changed_files(&self) {
        let mut watcher = lock(&self.watcher);
        let Some(watcher) = watcher.as_mut() else { return };
        for path in watcher.collect_settled(Instant::now()) {
            self.reload(path);
        }
    }

    fn apply_completed_loads(&self, world: &mut World) {
        loop {
            let next = lock(&self.completed_receiver).try_recv();
            let Ok(completed) = next else { return };
            self.apply_one(world, completed);
        }
    }

    fn apply_one(&self, world: &mut World, completed: CompletedLoad) {
        let CompletedLoad { ticket, result } = completed;
        match result {
            Ok(asset) => {
                if !lock(&self.tracking).finish(&ticket) {
                    return;
                }
                let applier = read(&self.appliers).get(&ticket.type_id).copied();
                match applier {
                    Some(apply) => apply(world, ticket.raw_id, ticket.path, asset),
                    None => tracing::error!(
                        "{}",
                        KyError::new(
                            &codes::core::INTERNAL_BUG,
                            format!("no storage for `{}`", ticket.type_name)
                        )
                    ),
                }
            }
            Err(error) => {
                if lock(&self.tracking).fail(&ticket, error.report()) {
                    tracing::error!("{error}");
                }
            }
        }
    }
}

fn apply_loaded<T: Asset>(world: &mut World, raw_id: u64, path: AssetPath, asset: ErasedAsset) {
    let Ok(asset) = asset.downcast::<T>() else {
        let detail = format!("loaded `{path}` has the wrong type");
        tracing::error!("{}", KyError::new(&codes::core::INTERNAL_BUG, detail));
        return;
    };
    match world.get_resource_mut::<Assets<T>>() {
        Some(mut assets) => assets.insert_loaded(raw_id, path, *asset),
        None => tracing::error!(
            "{}",
            KyError::new(
                &codes::gameplay::RESOURCE_MISSING,
                format!("`Assets<{}>` was removed", std::any::type_name::<T>())
            )
        ),
    }
}
