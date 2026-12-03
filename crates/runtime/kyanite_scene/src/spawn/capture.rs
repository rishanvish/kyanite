//! Saving: world → [`SceneFile`].

use std::any::TypeId;
use std::collections::HashSet;

use indexmap::IndexMap;
use kyanite_ecs::prelude::{ChildOf, Children, Entity, Name, World};

use crate::format::{SceneEntity, SceneFile};
use crate::identity::{SceneEntityId, SceneEntityNote};
use crate::registry::{ComponentRegistration, ComponentRegistry};

/// Builds a scene from every entity that has a [`SceneEntityId`]: its `Name` becomes `name`, its
/// [`SceneEntityNote`] `note`, its `ChildOf` `parent` (only if the parent also has an id, otherwise
/// it is saved as a root), and every **registered** component it has is saved under its JSON name,
/// in alphabetical order. Unregistered components (and `GlobalTransform`) are not saved.
///
/// Order is stable: parents before children, children in `Children` order, roots by entity.
/// `"$schema"` is left empty; set `scene.schema` before saving if you want one.
///
/// ```
/// use kyanite_app::App;
/// use kyanite_scene::{capture_scene, spawn_scene, prelude::*};
///
/// let mut app = App::new();
/// app.add_plugin(ScenePlugin);
/// let text = r#"{"format_version": 1, "entities": [{"id": "player", "name": "Player",
///     "components": {"Transform": {"position": [1.0, 0.0, 0.0]}}}]}"#;
/// let scene = SceneFile::from_json_str(text, "level.scene.json").unwrap();
/// spawn_scene(app.world_mut(), &scene).unwrap();
/// let saved = capture_scene(app.world());
/// assert_eq!(saved.entities[0].name.as_deref(), Some("Player"));
/// assert_eq!(saved.entities[0].components["Transform"]["position"], serde_json::json!([1.0, 0.0, 0.0]));
/// ```
pub fn capture_scene(world: &World) -> SceneFile {
    let mut scene = SceneFile::new();
    // `try_query` is `None` until `SceneEntityId` was used once in this world.
    let Some(mut query) = world.try_query::<(Entity, &SceneEntityId)>() else {
        return scene;
    };
    let scene_entities: HashSet<Entity> = query.iter(world).map(|(entity, _)| entity).collect();
    let mut roots: Vec<Entity> = scene_entities
        .iter()
        .copied()
        .filter(|&entity| {
            world.get::<ChildOf>(entity).is_none_or(|child_of| !scene_entities.contains(&child_of.parent()))
        })
        .collect();
    roots.sort_unstable();

    let empty_registry = ComponentRegistry::default();
    let registry = world.get_resource::<ComponentRegistry>().unwrap_or(&empty_registry);
    let mut saved: Vec<&ComponentRegistration> =
        registry.iter().filter(|registration| registration.type_id() != TypeId::of::<Name>()).collect();
    saved.sort_unstable_by(|left, right| left.name().cmp(right.name()));

    // Depth-first, parents first; reversed pushes keep children in their `Children` order.
    let mut stack: Vec<Entity> = roots.into_iter().rev().collect();
    while let Some(entity) = stack.pop() {
        scene.entities.push(capture_entity(world, entity, &saved));
        if let Some(children) = world.get::<Children>(entity) {
            stack.extend(children.iter().rev().filter(|child| scene_entities.contains(child)));
        }
    }
    scene
}

fn capture_entity(world: &World, entity: Entity, saved: &[&ComponentRegistration]) -> SceneEntity {
    let entity_ref = world.entity(entity);
    let id = entity_ref.get::<SceneEntityId>().map(|id| id.0.clone()).unwrap_or_default();
    let parent = entity_ref
        .get::<ChildOf>()
        .and_then(|child_of| world.get::<SceneEntityId>(child_of.parent()))
        .map(|parent_id| parent_id.0.clone());
    let mut components = IndexMap::new();
    for registration in saved {
        if let Some(value) = registration.read_as_json(&entity_ref) {
            components.insert(registration.name().to_owned(), value);
        }
    }
    SceneEntity {
        id,
        name: entity_ref.get::<Name>().map(|name| name.as_str().to_owned()),
        parent,
        note: entity_ref.get::<SceneEntityNote>().map(|note| note.0.clone()),
        components,
    }
}
