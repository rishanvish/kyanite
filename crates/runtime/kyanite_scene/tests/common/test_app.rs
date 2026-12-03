//! A test app with `ScenePlugin` and a game component, `Health`.
#![allow(dead_code)]

use std::path::PathBuf;

use kyanite_app::prelude::*;
use kyanite_scene::prelude::*;
use serde::{Deserialize, Serialize};

/// Hit points of a character.
#[derive(Component, Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Health {
    /// Current hit points.
    pub current: f32,
    /// Maximum hit points.
    pub max: f32,
}

/// An app with `ScenePlugin` and `Health` registered.
pub fn test_app() -> App {
    let mut app = App::new();
    app.add_plugin(ScenePlugin);
    app.register_component::<Health>();
    app
}

/// Path of `tests/data/small_level.scene.json`.
pub fn small_level_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/small_level.scene.json")
}
