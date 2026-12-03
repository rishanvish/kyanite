//! Moving scenes between files and the world.
//!
//! - `spawned_scene.rs`: [`SpawnedScene`], the id → entity map returned by spawning.
//! - `spawn_scene.rs`: [`spawn_scene`] and [`spawn_prefab`] (checked, all-or-nothing).
//! - `capture.rs`: [`capture_scene`], world → scene file.

mod capture;
mod spawn_scene;
mod spawned_scene;

pub use capture::capture_scene;
pub use spawn_scene::{spawn_prefab, spawn_scene};
pub use spawned_scene::SpawnedScene;
