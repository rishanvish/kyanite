//! `SpawnedScene`: which entity was spawned for which scene id.

use indexmap::IndexMap;
use kyanite_ecs::prelude::Entity;

/// The entities created by [`crate::spawn_scene`] / [`crate::spawn_prefab`], keyed by their final
/// [`crate::prelude::SceneEntityId`] (for a prefab: `id_prefix` + the id in the file), in file order.
///
/// ```
/// use kyanite_ecs::prelude::*;
/// use kyanite_scene::{SceneEntity, spawn_scene, prelude::*};
///
/// let mut world = World::new();
/// let mut scene = SceneFile::new();
/// scene.entities.push(SceneEntity::new("player"));
/// let spawned = spawn_scene(&mut world, &scene).unwrap();
/// let player = spawned.entity("player").unwrap();
/// assert_eq!(world.get::<SceneEntityId>(player).unwrap().as_str(), "player");
/// assert_eq!(spawned.len(), 1);
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpawnedScene {
    pub(crate) entities: IndexMap<String, Entity>,
}

impl SpawnedScene {
    /// The entity spawned for scene id `id`.
    ///
    /// ```
    /// assert!(kyanite_scene::SpawnedScene::default().entity("player").is_none());
    /// ```
    pub fn entity(&self, id: &str) -> Option<Entity> {
        self.entities.get(id).copied()
    }

    /// `(id, entity)` pairs in file order.
    ///
    /// ```
    /// assert_eq!(kyanite_scene::SpawnedScene::default().iter().count(), 0);
    /// ```
    pub fn iter(&self) -> impl Iterator<Item = (&str, Entity)> {
        self.entities.iter().map(|(id, entity)| (id.as_str(), *entity))
    }

    /// Number of spawned entities.
    ///
    /// ```
    /// assert_eq!(kyanite_scene::SpawnedScene::default().len(), 0);
    /// ```
    pub fn len(&self) -> usize {
        self.entities.len()
    }

    /// Whether nothing was spawned.
    ///
    /// ```
    /// assert!(kyanite_scene::SpawnedScene::default().is_empty());
    /// ```
    pub fn is_empty(&self) -> bool {
        self.entities.is_empty()
    }
}
