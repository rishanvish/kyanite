//! `SceneEntityId`: the stable id of an entity spawned from (or saved to) a scene file.

use kyanite_ecs::bevy_ecs;
use kyanite_ecs::prelude::Component;

/// The entity's `"id"` in its scene file (e.g. `"player"`, `"coin_1"`). Inserted by
/// [`crate::spawn_scene`]; only entities that have it are saved by [`crate::capture_scene`].
///
/// ```
/// use kyanite_ecs::prelude::*;
/// use kyanite_scene::prelude::*;
///
/// let mut world = World::new();
/// let entity = world.spawn(SceneEntityId::new("player")).id();
/// assert_eq!(world.get::<SceneEntityId>(entity).unwrap().as_str(), "player");
/// ```
#[derive(Component, Clone, Debug, PartialEq, Eq, Hash)]
pub struct SceneEntityId(pub String);

impl SceneEntityId {
    /// Creates an id.
    ///
    /// ```
    /// assert_eq!(kyanite_scene::prelude::SceneEntityId::new("door").0, "door");
    /// ```
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    /// The id as text.
    ///
    /// ```
    /// assert_eq!(kyanite_scene::prelude::SceneEntityId::new("door").as_str(), "door");
    /// ```
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
