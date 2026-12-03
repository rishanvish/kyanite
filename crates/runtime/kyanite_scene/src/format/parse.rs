//! Reading scene files: JSON text → checked [`SceneFile`].

use std::path::Path;

use kyanite_core::{KyError, KyResult, codes};
use serde_json::error::Category;

use super::SceneFile;
use super::structure_check::check_structure;

impl SceneFile {
    /// Parses and checks a scene. `source_name` (usually the file path) prefixes error positions.
    ///
    /// Errors: `KY0002` (JSON syntax), `KY2003` (field does not match the schema, wrong
    /// `format_version`), `KY2005` (duplicate id), `KY2006` (unknown parent id or parent cycle).
    /// Messages contain `source:line:column` and the JSON path. Component names and values are
    /// checked later against the registry ([`SceneFile::validate`], [`crate::spawn_scene`]).
    ///
    /// ```
    /// use kyanite_scene::prelude::*;
    /// let text = r#"{"format_version": 1, "entities": [{"id": "player", "components": {}}]}"#;
    /// let scene = SceneFile::from_json_str(text, "level.scene.json").unwrap();
    /// assert_eq!(scene.entities[0].id, "player");
    ///
    /// let error = SceneFile::from_json_str(r#"{"format_version": 1, "entitys": []}"#, "bad.scene.json")
    ///     .unwrap_err();
    /// assert_eq!(error.code().to_string(), "KY2003");
    /// assert!(error.detail().starts_with("bad.scene.json:1:"));
    /// ```
    pub fn from_json_str(text: &str, source_name: &str) -> KyResult<SceneFile> {
        let mut deserializer = serde_json::Deserializer::from_str(text);
        let parsed: Result<SceneFile, _> = serde_path_to_error::deserialize(&mut deserializer);
        let mut scene = match parsed {
            Ok(scene) => scene,
            Err(error) => {
                let path = error.path().to_string();
                return Err(json_error(error.inner(), source_name, &path));
            }
        };
        deserializer.end().map_err(|error| json_error(&error, source_name, "."))?;
        scene.source_name = Some(source_name.to_owned());
        check_structure(&scene)?;
        Ok(scene)
    }

    /// Reads and parses a scene file (see [`SceneFile::from_json_str`]). A missing file is `KY2001`,
    /// another read failure `KY0001`.
    ///
    /// ```
    /// use kyanite_scene::prelude::*;
    /// let error = SceneFile::load("does/not/exist.scene.json").unwrap_err();
    /// assert_eq!(error.code().to_string(), "KY2001");
    /// ```
    pub fn load(path: impl AsRef<Path>) -> KyResult<SceneFile> {
        let path = path.as_ref();
        let text = std::fs::read_to_string(path).map_err(|error| {
            let info = if error.kind() == std::io::ErrorKind::NotFound {
                &codes::assets::ASSET_FILE_NOT_FOUND
            } else {
                &codes::core::IO_FAILURE
            };
            KyError::new(info, format!("cannot read scene `{}`", path.display())).with_source(error)
        })?;
        Self::from_json_str(&text, &path.display().to_string())
    }
}

fn json_error(error: &serde_json::Error, source_name: &str, path: &str) -> KyError {
    let position = format!("{source_name}:{}:{}", error.line(), error.column());
    let full_message = error.to_string();
    let message = strip_position(&full_message);
    match error.classify() {
        Category::Data => KyError::new(
            &codes::assets::SCENE_INVALID,
            format!("{position}: at `{path}`: {message}"),
        ),
        Category::Syntax | Category::Eof | Category::Io => KyError::new(
            &codes::core::TEXT_PARSE_FAILURE,
            format!("{position}: invalid JSON: {message}"),
        )
        .with_fix("Fix the JSON syntax at the reported line and column (scene files are strict JSON: no comments, no trailing commas)."),
    }
}

/// serde_json appends " at line L column C" to its messages; the position is already in front.
fn strip_position(message: &str) -> &str {
    match message.rfind(" at line ") {
        Some(index) => &message[..index],
        None => message,
    }
}
