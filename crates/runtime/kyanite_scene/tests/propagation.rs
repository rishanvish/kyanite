//! `GlobalTransform` propagation through the `ChildOf` hierarchy.

use kyanite_app::prelude::*;
use kyanite_math::{Quat, Vec3};
use kyanite_scene::prelude::*;

fn app() -> App {
    let mut app = App::new();
    app.add_plugin(ScenePlugin);
    app
}

fn global(app: &App, entity: Entity) -> GlobalTransform {
    *app.world().get::<GlobalTransform>(entity).unwrap()
}

fn assert_close(actual: Vec3, expected: Vec3) {
    assert!((actual - expected).length() < 1e-4, "{actual} != {expected}");
}

#[test]
fn child_combines_parent_translation_rotation_and_scale() {
    let mut app = app();
    let parent_transform = Transform::from_position(Vec3::new(10.0, 0.0, 0.0))
        .with_rotation_degrees(Vec3::new(0.0, 90.0, 0.0))
        .with_uniform_scale(2.0);
    let parent = app.world_mut().spawn(parent_transform).id();
    let child =
        app.world_mut().spawn((Transform::from_position(Vec3::new(0.0, 0.0, -1.0)), ChildOf(parent))).id();
    app.update();
    // Local -Z of the child, rotated 90° around Y (→ -X), scaled by 2, offset by the parent.
    assert_close(global(&app, child).position(), Vec3::new(8.0, 0.0, 0.0));
    assert_close(global(&app, child).forward(), Vec3::NEG_X);
    assert_close(global(&app, parent).position(), Vec3::new(10.0, 0.0, 0.0));
}

#[test]
fn deep_hierarchy_is_correct_and_does_not_overflow_the_stack() {
    const DEPTH: usize = 5_000;
    let mut app = app();
    let mut parent = app.world_mut().spawn(Transform::IDENTITY).id();
    for _ in 0..DEPTH {
        parent = app.world_mut().spawn((Transform::from_position(Vec3::Y), ChildOf(parent))).id();
    }
    app.update();
    assert_close(global(&app, parent).position(), Vec3::new(0.0, DEPTH as f32, 0.0));
}

#[test]
fn changes_are_propagated_on_the_next_frame() {
    let mut app = app();
    let parent = app.world_mut().spawn(Transform::IDENTITY).id();
    let child = app.world_mut().spawn((Transform::from_position(Vec3::X), ChildOf(parent))).id();
    app.update();
    app.world_mut().get_mut::<Transform>(parent).unwrap().position = Vec3::new(0.0, 5.0, 0.0);
    app.update();
    assert_close(global(&app, child).position(), Vec3::new(1.0, 5.0, 0.0));
}

#[test]
fn child_of_a_parent_without_transform_is_a_root() {
    let mut app = app();
    let folder = app.world_mut().spawn(Name::new("Folder")).id();
    let child = app.world_mut().spawn((Transform::from_position(Vec3::Z), ChildOf(folder))).id();
    app.update();
    assert_close(global(&app, child).position(), Vec3::Z);
}

#[test]
fn looking_at_and_axes() {
    let transform =
        Transform::from_position(Vec3::new(0.0, 0.0, 0.0)).looking_at(Vec3::new(5.0, 0.0, 0.0), Vec3::Y);
    assert_close(transform.forward(), Vec3::X);
    assert_close(transform.up(), Vec3::Y);
    assert_close(transform.right(), Vec3::Z);
    let unchanged = Transform::IDENTITY.looking_at(Vec3::ZERO, Vec3::Y);
    assert_eq!(unchanged.rotation, Quat::IDENTITY);
}
