//! Load → spawn → capture → write gives back the same file.

mod common;

use common::{Health, small_level_path, test_app};
use kyanite_app::prelude::*;
use kyanite_math::Vec3;
use kyanite_scene::{SceneEntity, capture_scene, spawn_scene};
use kyanite_scene::{SceneEntityNote, prelude::*};

#[test]
fn sample_file_round_trips_byte_for_byte() {
    let text = std::fs::read_to_string(small_level_path()).unwrap().replace("\r\n", "\n");
    let scene = SceneFile::from_json_str(&text, "small_level.scene.json").unwrap();
    assert_eq!(scene.to_json_string_pretty(), text, "the sample file is in canonical form");

    let mut app = test_app();
    let spawned = spawn_scene(app.world_mut(), &scene).unwrap();
    assert_eq!(spawned.len(), 4);
    let mut captured = capture_scene(app.world());
    captured.schema = scene.schema.clone();
    assert_eq!(captured.to_json_string_pretty(), text);
    assert_eq!(captured, scene);
}

#[test]
fn spawned_entities_have_components_hierarchy_and_identity() {
    let scene = SceneFile::load(small_level_path()).unwrap();
    let mut app = test_app();
    let spawned = spawn_scene(app.world_mut(), &scene).unwrap();
    let world = app.world();
    let player = spawned.entity("player").unwrap();
    let root = spawned.entity("world_root").unwrap();
    assert_eq!(world.get::<Health>(player), Some(&Health { current: 75.0, max: 100.0 }));
    assert_eq!(world.get::<Name>(player).unwrap().as_str(), "Player");
    assert_eq!(world.get::<ChildOf>(player).unwrap().parent(), root);
    assert_eq!(world.get::<SceneEntityId>(player).unwrap().as_str(), "player");
    assert!(world.get::<GlobalTransform>(player).is_some(), "required component inserted");
    assert_eq!(world.get::<SceneEntityNote>(root).unwrap().0, "Every level entity hangs under this root");
    let children: Vec<Entity> = world.get::<Children>(root).unwrap().iter().copied().collect();
    assert_eq!(children, [player, spawned.entity("coin_1").unwrap()], "file order kept");
}

#[test]
fn code_built_world_captures_and_reloads() {
    let mut app = test_app();
    let world = app.world_mut();
    let door =
        world.spawn((SceneEntityId::new("door"), Transform::from_position(Vec3::new(1.0, 0.0, 0.1)))).id();
    world.spawn((SceneEntityId::new("handle"), Name::new("Handle"), ChildOf(door), Transform::IDENTITY));
    world.spawn(Transform::IDENTITY); // no SceneEntityId: not saved
    let captured = capture_scene(app.world());
    assert_eq!(captured.entities.len(), 2);
    assert_eq!(captured.entities[1].parent.as_deref(), Some("door"));
    let text = captured.to_json_string_pretty();
    assert!(text.contains("\"position\": [1.0, 0.0, 0.1]"), "{text}");

    let reloaded = SceneFile::from_json_str(&text, "captured.scene.json").unwrap();
    let mut other = test_app();
    spawn_scene(other.world_mut(), &reloaded).unwrap();
    assert_eq!(capture_scene(other.world()), captured);
}

#[test]
fn name_component_is_accepted_when_no_name_field() {
    let mut scene = SceneFile::new();
    let mut entity = SceneEntity::new("sign");
    entity.components.insert("Name".into(), serde_json::json!("Welcome sign"));
    scene.entities.push(entity);
    let mut app = test_app();
    let spawned = spawn_scene(app.world_mut(), &scene).unwrap();
    let sign = spawned.entity("sign").unwrap();
    assert_eq!(app.world().get::<Name>(sign).unwrap().as_str(), "Welcome sign");
    assert_eq!(capture_scene(app.world()).entities[0].name.as_deref(), Some("Welcome sign"));
}
