//! Spawning scenes and prefabs into a world: everything is checked before anything is spawned.

use std::collections::HashSet;

use indexmap::IndexMap;
use kyanite_core::{KyError, KyResult, codes};
use kyanite_ecs::prelude::{ChildOf, Entity, Name, World};

use super::SpawnedScene;
use crate::format::{SceneFile, check_structure, prepare_components};
use crate::identity::{SceneEntityId, SceneEntityNote};
use crate::registry::{ComponentRegistry, PreparedInsert};

/// Spawns every entity of `scene` with its components (looked up in the world's
/// [`ComponentRegistry`]), a [`SceneEntityId`], its `Name`, its note, and `ChildOf` for `parent`.
///
/// **All or nothing**: ids, parents, component names and values are all checked first; on error
/// nothing is spawned. Errors: `KY2003`, `KY2004`, `KY2005` (also when an id already exists in the
/// world), `KY2006`.
///
/// ```
/// use kyanite_app::App;
/// use kyanite_scene::{spawn_scene, prelude::*};
///
/// let mut app = App::new();
/// app.add_plugin(ScenePlugin);
/// let text = r#"{"format_version": 1, "entities": [
///     {"id": "room", "components": {"Transform": {"position": [0.0, 0.0, -4.0]}}},
///     {"id": "lamp", "parent": "room", "name": "Lamp", "components": {"Transform": {}}}
/// ]}"#;
/// let scene = SceneFile::from_json_str(text, "room.scene.json").unwrap();
/// let spawned = spawn_scene(app.world_mut(), &scene).unwrap();
/// app.update();
/// let lamp = spawned.entity("lamp").unwrap();
/// assert_eq!(app.world().get::<GlobalTransform>(lamp).unwrap().position().z, -4.0);
/// ```
pub fn spawn_scene(world: &mut World, scene: &SceneFile) -> KyResult<SpawnedScene> {
    spawn_with_prefix(world, scene, None, "")
}

/// Spawns a prefab (same format as a scene) as an instance: every id becomes `id_prefix` + id, so
/// several instances stay unique, and the prefab's root entities become children of `parent`.
///
/// ```
/// use kyanite_ecs::prelude::*;
/// use kyanite_scene::{spawn_prefab, prelude::*};
///
/// let mut world = World::new();
/// let text = r#"{"format_version": 1, "entities": [{"id": "coin"}, {"id": "sparkle", "parent": "coin"}]}"#;
/// let prefab = SceneFile::from_json_str(text, "coin.prefab.json").unwrap();
/// let level = world.spawn_empty().id();
/// let first = spawn_prefab(&mut world, &prefab, Some(level), "coin_1/").unwrap();
/// let second = spawn_prefab(&mut world, &prefab, Some(level), "coin_2/").unwrap();
/// let coin = second.entity("coin_2/coin").unwrap();
/// assert_eq!(world.get::<ChildOf>(coin).unwrap().parent(), level);
/// assert!(first.entity("coin_1/sparkle").is_some());
/// ```
pub fn spawn_prefab(
    world: &mut World,
    prefab: &SceneFile,
    parent: Option<Entity>,
    id_prefix: &str,
) -> KyResult<SpawnedScene> {
    spawn_with_prefix(world, prefab, parent, id_prefix)
}

fn spawn_with_prefix(
    world: &mut World,
    scene: &SceneFile,
    parent: Option<Entity>,
    id_prefix: &str,
) -> KyResult<SpawnedScene> {
    check_structure(scene)?;
    let prepared = match world.get_resource::<ComponentRegistry>() {
        Some(registry) => prepare_components(scene, registry)?,
        None => prepare_components(scene, &ComponentRegistry::default())?,
    };
    check_ids_free(world, scene, id_prefix)?;
    if let Some(parent) = parent
        && world.get_entity(parent).is_err()
    {
        return Err(KyError::new(
            &codes::assets::UNKNOWN_ENTITY_REFERENCE,
            format!("{}: the parent entity {parent} does not exist", scene.display_source()),
        )
        .with_fix("Pass a live entity (or `None`) as the prefab's parent."));
    }
    Ok(spawn_checked(world, scene, prepared, parent, id_prefix))
}

/// Fails with `KY2005` if an id of the scene (after prefixing) is already used in the world.
fn check_ids_free(world: &mut World, scene: &SceneFile, id_prefix: &str) -> KyResult<()> {
    let mut query = world.query::<&SceneEntityId>();
    let existing: HashSet<&str> = query.iter(world).map(SceneEntityId::as_str).collect();
    if existing.is_empty() {
        return Ok(());
    }
    for (index, entity) in scene.entities.iter().enumerate() {
        let final_id = format!("{id_prefix}{}", entity.id);
        if existing.contains(final_id.as_str()) {
            return Err(KyError::new(
                &codes::assets::DUPLICATE_ENTITY_NAME,
                format!(
                    "{}: at `{}.id`: an entity with id \"{final_id}\" already exists in the world",
                    scene.display_source(),
                    entity.label(index)
                ),
            )
            .with_fix(
                "Despawn the previous instance first, or spawn it as a prefab with a different `id_prefix`.",
            ));
        }
    }
    Ok(())
}

fn spawn_checked(
    world: &mut World,
    scene: &SceneFile,
    prepared: Vec<Vec<PreparedInsert>>,
    parent: Option<Entity>,
    id_prefix: &str,
) -> SpawnedScene {
    let mut entities = IndexMap::with_capacity(scene.entities.len());
    for (entity_data, inserts) in scene.entities.iter().zip(prepared) {
        let final_id = format!("{id_prefix}{}", entity_data.id);
        let mut entity = world.spawn(SceneEntityId::new(final_id.clone()));
        if let Some(name) = &entity_data.name {
            entity.insert(Name::new(name.clone()));
        }
        if let Some(note) = &entity_data.note {
            entity.insert(SceneEntityNote(note.clone()));
        }
        for insert in inserts {
            insert(&mut entity);
        }
        entities.insert(final_id, entity.id());
    }
    // Parents are linked in file order, so `Children` lists keep the file's order.
    for entity_data in &scene.entities {
        let child = entities[&format!("{id_prefix}{}", entity_data.id)];
        let parent_entity = match &entity_data.parent {
            Some(parent_id) => Some(entities[&format!("{id_prefix}{parent_id}")]),
            None => parent,
        };
        if let Some(parent_entity) = parent_entity {
            world.entity_mut(child).insert(ChildOf(parent_entity));
        }
    }
    SpawnedScene { entities }
}
