//! `SceneEntityNote`: the free-text `"note"` of a scene entity, kept so saving does not lose it.

use kyanite_ecs::bevy_ecs;
use kyanite_ecs::prelude::Component;

/// The entity's optional `"note"` from its scene file (scene files have no comments; agents and
/// humans explain an entity here). Kept at runtime so [`crate::capture_scene`] writes it back.
///
/// ```
/// use kyanite_ecs::prelude::*;
/// use kyanite_scene::SceneEntityNote;
///
/// let mut world = World::new();
/// let entity = world.spawn(SceneEntityNote("spawn point of wave 2".to_owned())).id();
/// assert!(world.get::<SceneEntityNote>(entity).is_some());
/// ```
#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub struct SceneEntityNote(pub String);
