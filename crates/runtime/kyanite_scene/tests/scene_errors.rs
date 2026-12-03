//! Every error path of scene loading and spawning reports its stable code, position and fix.

mod common;

use common::test_app;
use kyanite_app::prelude::*;
use kyanite_core::KyError;
use kyanite_scene::prelude::*;
use kyanite_scene::{capture_scene, spawn_scene};

fn parse_error(text: &str) -> KyError {
    SceneFile::from_json_str(text, "level.scene.json").unwrap_err()
}

fn spawn_error(text: &str) -> (KyError, App) {
    let scene = SceneFile::from_json_str(text, "level.scene.json").unwrap();
    let mut app = test_app();
    let error = spawn_scene(app.world_mut(), &scene).unwrap_err();
    (error, app)
}

#[test]
fn invalid_json_syntax_is_ky0002_with_position() {
    let error = parse_error("{\n  \"format_version\": 1,\n  \"entities\": [,]\n}");
    assert_eq!(error.code().to_string(), "KY0002");
    assert!(error.detail().starts_with("level.scene.json:3:"), "{}", error.detail());
}

#[test]
fn trailing_characters_are_ky0002() {
    let error = parse_error(r#"{"format_version": 1} extra"#);
    assert_eq!(error.code().to_string(), "KY0002");
}

#[test]
fn unknown_field_is_ky2003_with_path_and_position() {
    let error =
        parse_error("{\n  \"format_version\": 1,\n  \"entities\": [{\"id\": \"a\", \"parnet\": \"b\"}]\n}");
    assert_eq!(error.code().to_string(), "KY2003");
    assert!(error.detail().starts_with("level.scene.json:3:"), "{}", error.detail());
    assert!(error.detail().contains("entities[0]"), "{}", error.detail());
    assert!(error.detail().contains("parent"), "expected fields are listed: {}", error.detail());
}

#[test]
fn wrong_type_and_missing_field_are_ky2003() {
    assert_eq!(parse_error(r#"{"format_version": "1"}"#).code().to_string(), "KY2003");
    let error = parse_error(r#"{"format_version": 1, "entities": [{"name": "x"}]}"#);
    assert_eq!(error.code().to_string(), "KY2003");
    assert!(error.detail().contains("id"), "{}", error.detail());
}

#[test]
fn unsupported_format_version_is_ky2003() {
    let error = parse_error(r#"{"format_version": 2, "entities": []}"#);
    assert_eq!(error.code().to_string(), "KY2003");
    assert!(error.detail().contains("format_version"));
}

#[test]
fn empty_id_is_ky2003() {
    assert_eq!(
        parse_error(r#"{"format_version": 1, "entities": [{"id": ""}]}"#).code().to_string(),
        "KY2003"
    );
}

#[test]
fn duplicate_id_is_ky2005() {
    let error = parse_error(r#"{"format_version": 1, "entities": [{"id": "coin"}, {"id": "coin"}]}"#);
    assert_eq!(error.code().to_string(), "KY2005");
    assert!(error.detail().contains("entities[1].id"), "{}", error.detail());
}

#[test]
fn unknown_parent_is_ky2006_listing_ids() {
    let error = parse_error(r#"{"format_version": 1, "entities": [{"id": "a", "parent": "ghost"}]}"#);
    assert_eq!(error.code().to_string(), "KY2006");
    assert!(error.detail().contains("ghost"));
    assert!(error.fix().contains("\"a\""), "{}", error.fix());
}

#[test]
fn parent_cycle_is_ky2006() {
    let error = parse_error(
        r#"{"format_version": 1, "entities": [
            {"id": "a", "parent": "c"}, {"id": "b", "parent": "a"}, {"id": "c", "parent": "b"}]}"#,
    );
    assert_eq!(error.code().to_string(), "KY2006");
    assert!(error.detail().contains("cycle"), "{}", error.detail());
    let self_parent = parse_error(r#"{"format_version": 1, "entities": [{"id": "a", "parent": "a"}]}"#);
    assert_eq!(self_parent.code().to_string(), "KY2006");
}

#[test]
fn unknown_component_is_ky2004_with_suggestion_and_spawns_nothing() {
    let (error, app) = spawn_error(
        r#"{"format_version": 1, "entities": [
            {"id": "ok", "components": {"Transform": {}}},
            {"id": "bad", "components": {"Helth": {"current": 1.0, "max": 1.0}}}]}"#,
    );
    assert_eq!(error.code().to_string(), "KY2004");
    assert!(error.detail().contains("entities[1]"), "{}", error.detail());
    assert!(error.fix().contains("Did you mean `Health`"), "{}", error.fix());
    assert!(error.fix().contains("Name, Transform"), "{}", error.fix());
    assert!(capture_scene(app.world()).entities.is_empty(), "all or nothing");
}

#[test]
fn bad_component_value_is_ky2003_with_inner_path() {
    let (error, _) = spawn_error(
        r#"{"format_version": 1, "entities": [{"id": "p", "components": {"Transform": {"position": [0.0, "up", 0.0]}}}]}"#,
    );
    assert_eq!(error.code().to_string(), "KY2003");
    assert!(error.detail().contains("components.Transform"), "{}", error.detail());
    assert!(error.detail().contains("position"), "{}", error.detail());
}

#[test]
fn unknown_field_inside_component_is_ky2003() {
    let (error, _) = spawn_error(
        r#"{"format_version": 1, "entities": [{"id": "p", "components": {"Transform": {"rotation": [0, 0, 0]}}}]}"#,
    );
    assert_eq!(error.code().to_string(), "KY2003");
    assert!(error.detail().contains("rotation_degrees"), "expected fields listed: {}", error.detail());
}

#[test]
fn name_field_and_name_component_together_is_ky2003() {
    let (error, _) = spawn_error(
        r#"{"format_version": 1, "entities": [{"id": "p", "name": "A", "components": {"Name": "B"}}]}"#,
    );
    assert_eq!(error.code().to_string(), "KY2003");
}

#[test]
fn spawning_the_same_scene_twice_is_ky2005() {
    let scene = SceneFile::from_json_str(r#"{"format_version": 1, "entities": [{"id": "a"}]}"#, "x").unwrap();
    let mut app = test_app();
    spawn_scene(app.world_mut(), &scene).unwrap();
    let error = spawn_scene(app.world_mut(), &scene).unwrap_err();
    assert_eq!(error.code().to_string(), "KY2005");
}

#[test]
fn missing_file_is_ky2001() {
    assert_eq!(SceneFile::load("nowhere/level.scene.json").unwrap_err().code().to_string(), "KY2001");
}

#[test]
fn validate_reports_component_errors_without_a_world() {
    let app = test_app();
    let registry = app.world().resource::<kyanite_scene::ComponentRegistry>();
    let scene = SceneFile::from_json_str(
        r#"{"format_version": 1, "entities": [{"id": "a", "components": {"Foo": 1}}]}"#,
        "x",
    )
    .unwrap();
    assert_eq!(scene.validate(registry).unwrap_err().code().to_string(), "KY2004");
}
