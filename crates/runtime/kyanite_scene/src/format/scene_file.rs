//! `SceneFile` and `SceneEntity`: the in-memory form of a `*.scene.json` / `*.prefab.json` file.

use std::collections::BTreeMap;

use indexmap::IndexMap;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The only scene format version this engine reads and writes.
///
/// ```
/// assert_eq!(kyanite_scene::SCENE_FORMAT_VERSION, 1);
/// ```
pub const SCENE_FORMAT_VERSION: u32 = 1;

/// A Kyanite scene or prefab file (`*.scene.json`, `*.prefab.json`).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(title = "Kyanite scene file", example = example_scene())]
pub struct SceneFile {
    /// Path or URL of the JSON Schema of this file (lets editors validate it). Optional.
    #[serde(rename = "$schema", default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    /// Version of the scene format. Must be `1`.
    pub format_version: u32,
    /// The entities, parents usually before their children. Order is kept when saving.
    #[serde(default)]
    pub entities: Vec<SceneEntity>,
    /// Where this scene was read from (for error messages); not part of the file.
    #[serde(skip)]
    #[schemars(skip)]
    pub(crate) source_name: Option<String>,
}

/// One entity of a scene file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SceneEntity {
    /// Unique id in the file, chosen freely (e.g. `"player"`, `"coin_1"`). Referenced by `parent`.
    pub id: String,
    /// Human-readable name (becomes the `Name` component). Optional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The `id` of the parent entity. Absent for a root entity.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    /// Free text explaining this entity (scene files have no comments). Optional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Components keyed by registered component name, e.g. `{"Transform": {"position": [0.0, 1.0, 0.0]}}`.
    #[serde(default)]
    #[schemars(with = "BTreeMap<String, Value>")]
    pub components: IndexMap<String, Value>,
}

impl SceneFile {
    /// An empty scene with the current format version.
    ///
    /// ```
    /// use kyanite_scene::prelude::*;
    /// let scene = SceneFile::new();
    /// assert_eq!(scene.format_version, kyanite_scene::SCENE_FORMAT_VERSION);
    /// assert!(scene.entities.is_empty());
    /// ```
    pub fn new() -> Self {
        Self { schema: None, format_version: SCENE_FORMAT_VERSION, entities: Vec::new(), source_name: None }
    }

    /// The entity with this `id`.
    ///
    /// ```
    /// use kyanite_scene::{SceneEntity, prelude::*};
    /// let mut scene = SceneFile::new();
    /// scene.entities.push(SceneEntity::new("player"));
    /// assert!(scene.entity("player").is_some());
    /// ```
    pub fn entity(&self, id: &str) -> Option<&SceneEntity> {
        self.entities.iter().find(|entity| entity.id == id)
    }

    /// Where the scene was read from (`None` if built in code).
    ///
    /// ```
    /// use kyanite_scene::prelude::*;
    /// let scene = SceneFile::from_json_str(r#"{"format_version": 1, "entities": []}"#, "a.scene.json").unwrap();
    /// assert_eq!(scene.source_name(), Some("a.scene.json"));
    /// ```
    pub fn source_name(&self) -> Option<&str> {
        self.source_name.as_deref()
    }

    /// The source name for messages (`"<scene>"` when built in code).
    pub(crate) fn display_source(&self) -> &str {
        self.source_name.as_deref().unwrap_or("<scene>")
    }
}

impl Default for SceneFile {
    fn default() -> Self {
        Self::new()
    }
}

/// Two scenes are equal when their file contents are equal (the source name is ignored).
impl PartialEq for SceneFile {
    fn eq(&self, other: &Self) -> bool {
        self.schema == other.schema
            && self.format_version == other.format_version
            && self.entities == other.entities
    }
}

impl SceneEntity {
    /// An entity with this id and nothing else.
    ///
    /// ```
    /// let entity = kyanite_scene::SceneEntity::new("coin_1");
    /// assert_eq!(entity.id, "coin_1");
    /// assert!(entity.components.is_empty());
    /// ```
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into(), name: None, parent: None, note: None, components: IndexMap::new() }
    }

    /// A human-readable label for messages: `entities[2] (id "player")`.
    pub(crate) fn label(&self, index: usize) -> String {
        format!("entities[{index}] (id \"{}\")", self.id)
    }
}

fn example_scene() -> Value {
    serde_json::json!({
        "$schema": "./scene.schema.json",
        "format_version": 1,
        "entities": [
            {"id": "world_root", "name": "World", "components": {"Transform": {}}},
            {
                "id": "player",
                "name": "Player",
                "parent": "world_root",
                "note": "Spawn point of the player",
                "components": {"Transform": {"position": [0.0, 1.0, 0.0], "rotation_degrees": [0.0, 90.0, 0.0]}}
            }
        ]
    })
}
