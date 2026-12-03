//! # kyanite_scene
//!
//! Scenes for Kyanite: where entities are, which components they have, and the strict JSON files
//! (`*.scene.json`, `*.prefab.json`, ADR 0006) that AI agents and the Studio write.
//!
//! - `transform/`: [`Transform`](prelude::Transform) (local), [`GlobalTransform`](prelude::GlobalTransform)
//!   (computed world transform) and [`TransformPropagationPlugin`]. Hierarchy uses `ChildOf` / `Children`.
//! - `identity/`: [`SceneEntityId`](prelude::SceneEntityId) and [`SceneEntityNote`], the file-side identity.
//! - `registry/`: [`ComponentRegistry`] and [`SceneAppExt`] (`app.register_component::<T>()`).
//! - `format/`: [`SceneFile`](prelude::SceneFile) parsing, checking, deterministic writing, schema export.
//! - `spawn/`: [`spawn_scene`], [`spawn_prefab`], [`capture_scene`].
//! - `plugin.rs`: [`ScenePlugin`](prelude::ScenePlugin), which adds all of the above.
//!
//! The file format is documented for users and agents in `docs/scene-format.md`.
//!
//! ```
//! use kyanite_app::App;
//! use kyanite_math::Vec3;
//! use kyanite_scene::{spawn_scene, prelude::*};
//!
//! let mut app = App::new();
//! app.add_plugin(ScenePlugin);
//! let text = r#"{
//!   "format_version": 1,
//!   "entities": [
//!     {"id": "player", "name": "Player", "components": {"Transform": {"position": [0.0, 1.0, 0.0]}}}
//!   ]
//! }"#;
//! let scene = SceneFile::from_json_str(text, "level.scene.json").unwrap();
//! let spawned = spawn_scene(app.world_mut(), &scene).unwrap();
//! app.update();
//! let player = spawned.entity("player").unwrap();
//! assert_eq!(app.world().get::<GlobalTransform>(player).unwrap().position(), Vec3::Y);
//! ```

mod format;
mod identity;
mod plugin;
mod registry;
mod spawn;
mod transform;

pub use format::{SCENE_FORMAT_VERSION, SceneEntity, SceneFile, export_scene_schema};
pub use identity::{SceneEntityId, SceneEntityNote};
pub use plugin::ScenePlugin;
pub use registry::{ComponentRegistration, ComponentRegistry, SceneAppExt};
pub use spawn::{SpawnedScene, capture_scene, spawn_prefab, spawn_scene};
pub use transform::{
    GlobalTransform, PropagationStack, Transform, TransformPropagationPlugin, propagate_transforms,
};

/// Gameplay-facing scene items. Re-exported by `kyanite::prelude`.
pub mod prelude {
    pub use crate::{GlobalTransform, SceneAppExt, SceneEntityId, SceneFile, ScenePlugin, Transform};
}
