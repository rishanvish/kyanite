//! Prefab instancing and the exported scene JSON Schema.

mod common;

use common::{small_level_path, test_app};
use kyanite_app::prelude::*;
use kyanite_math::Vec3;
use kyanite_scene::prelude::*;
use kyanite_scene::{ComponentRegistry, capture_scene, export_scene_schema, spawn_prefab};

const COIN_PREFAB: &str = r#"{
  "format_version": 1,
  "entities": [
    {"id": "coin", "name": "Coin", "components": {"Transform": {"position": [1.0, 0.0, 0.0]}}},
    {"id": "sparkle", "parent": "coin", "components": {"Transform": {"position": [0.0, 1.0, 0.0]}}}
  ]
}"#;

#[test]
fn prefab_instances_get_prefixed_ids_and_a_parent() {
    let prefab = SceneFile::from_json_str(COIN_PREFAB, "coin.prefab.json").unwrap();
    let mut app = test_app();
    let level = app.world_mut().spawn((SceneEntityId::new("level"), Transform::from_position(Vec3::Z))).id();
    let first = spawn_prefab(app.world_mut(), &prefab, Some(level), "a/").unwrap();
    let second = spawn_prefab(app.world_mut(), &prefab, Some(level), "b/").unwrap();
    app.update();

    let sparkle = second.entity("b/sparkle").unwrap();
    let position = app.world().get::<GlobalTransform>(sparkle).unwrap().position();
    assert_eq!(position, Vec3::new(1.0, 1.0, 1.0));
    assert_eq!(app.world().get::<ChildOf>(first.entity("a/coin").unwrap()).unwrap().parent(), level);

    let captured = capture_scene(app.world());
    let ids: Vec<&str> = captured.entities.iter().map(|entity| entity.id.as_str()).collect();
    assert_eq!(ids, ["level", "a/coin", "a/sparkle", "b/coin", "b/sparkle"]);
    assert_eq!(captured.entity("b/sparkle").unwrap().parent.as_deref(), Some("b/coin"));

    let error = spawn_prefab(app.world_mut(), &prefab, Some(level), "a/").unwrap_err();
    assert_eq!(error.code().to_string(), "KY2005");
}

#[test]
fn prefab_with_dead_parent_is_ky2006() {
    let prefab = SceneFile::from_json_str(COIN_PREFAB, "coin.prefab.json").unwrap();
    let mut app = test_app();
    let gone = app.world_mut().spawn_empty().id();
    app.world_mut().despawn(gone);
    let error = spawn_prefab(app.world_mut(), &prefab, Some(gone), "x/").unwrap_err();
    assert_eq!(error.code().to_string(), "KY2006");
}

#[test]
fn exported_schema_lists_registered_components() {
    let app = test_app();
    let schema = export_scene_schema(app.world().resource::<ComponentRegistry>());
    assert_eq!(schema["$schema"], "https://json-schema.org/draft/2020-12/schema");
    let components = &schema["$defs"]["SceneEntity"]["properties"]["components"];
    for name in ["Transform", "Name", "Health"] {
        assert!(components["properties"][name].is_object(), "{name} missing: {components}");
    }
    assert_eq!(components["additionalProperties"], false);
    assert_eq!(schema["properties"]["format_version"]["type"], "integer");
    let transform = &schema["$defs"]["Transform"];
    assert!(transform["properties"]["rotation_degrees"].is_object(), "{schema}");
    assert_eq!(transform["additionalProperties"], false);
}

#[test]
fn sample_scene_validates_against_registry() {
    let app = test_app();
    let scene = SceneFile::load(small_level_path()).unwrap();
    scene.validate(app.world().resource::<ComponentRegistry>()).unwrap();
}
