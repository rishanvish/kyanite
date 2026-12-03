//! The deterministic scene writer: stable key order, 2-space indent, short numeric arrays on one line.

use std::path::Path;

use kyanite_core::{KyError, KyResult, codes};
use serde_json::{Number, Value};

use super::SceneFile;

/// Numeric arrays up to this length are written on one line (`[0.0, 1.0, 0.0]`).
const MAX_INLINE_NUMBERS: usize = 16;

impl SceneFile {
    /// The scene as pretty JSON, byte-for-byte deterministic: entity order and component order are
    /// kept, keys come in a fixed order, numeric arrays (vectors, colors) stay on one line, and
    /// floats are written in their shortest `f32` form (`0.1`, not `0.10000000149011612`).
    ///
    /// ```
    /// use kyanite_scene::{SceneEntity, prelude::*};
    /// let mut scene = SceneFile::new();
    /// let mut player = SceneEntity::new("player");
    /// player.components.insert("Transform".into(), serde_json::json!({"position": [0.0, 1.5, 0.0]}));
    /// scene.entities.push(player);
    /// let text = scene.to_json_string_pretty();
    /// assert!(text.contains("\"position\": [0.0, 1.5, 0.0]"));
    /// assert_eq!(SceneFile::from_json_str(&text, "x").unwrap(), scene);
    /// ```
    pub fn to_json_string_pretty(&self) -> String {
        // Serializing plain data to a `Value` cannot fail (string keys, no custom serializer).
        let value = serde_json::to_value(self).unwrap_or(Value::Null);
        let mut out = String::with_capacity(1024);
        write_value(&mut out, &value, 0);
        out.push('\n');
        out
    }

    /// Writes [`SceneFile::to_json_string_pretty`] to `path` (`KY0001` on failure).
    ///
    /// ```
    /// use kyanite_scene::prelude::*;
    /// let path = std::env::temp_dir().join("kyanite_scene_doc_save.scene.json");
    /// SceneFile::new().save(&path).unwrap();
    /// assert_eq!(SceneFile::load(&path).unwrap(), SceneFile::new());
    /// ```
    pub fn save(&self, path: impl AsRef<Path>) -> KyResult<()> {
        let path = path.as_ref();
        std::fs::write(path, self.to_json_string_pretty()).map_err(|error| {
            KyError::new(&codes::core::IO_FAILURE, format!("cannot write scene `{}`", path.display()))
                .with_source(error)
        })
    }
}

fn write_value(out: &mut String, value: &Value, indent: usize) {
    match value {
        Value::Object(map) if map.is_empty() => out.push_str("{}"),
        Value::Object(map) => {
            out.push_str("{\n");
            for (position, (key, item)) in map.iter().enumerate() {
                push_indent(out, indent + 1);
                write_leaf(out, &Value::String(key.clone()));
                out.push_str(": ");
                write_value(out, item, indent + 1);
                out.push_str(if position + 1 < map.len() { ",\n" } else { "\n" });
            }
            push_indent(out, indent);
            out.push('}');
        }
        Value::Array(items) if items.is_empty() => out.push_str("[]"),
        Value::Array(items) if items.len() <= MAX_INLINE_NUMBERS && items.iter().all(Value::is_number) => {
            out.push('[');
            for (position, item) in items.iter().enumerate() {
                if position > 0 {
                    out.push_str(", ");
                }
                write_leaf(out, item);
            }
            out.push(']');
        }
        Value::Array(items) => {
            out.push_str("[\n");
            for (position, item) in items.iter().enumerate() {
                push_indent(out, indent + 1);
                write_value(out, item, indent + 1);
                out.push_str(if position + 1 < items.len() { ",\n" } else { "\n" });
            }
            push_indent(out, indent);
            out.push(']');
        }
        leaf => write_leaf(out, leaf),
    }
}

fn write_leaf(out: &mut String, value: &Value) {
    match value {
        Value::Number(number) => out.push_str(&format_number(number)),
        // Strings, booleans and null: serde_json's own escaping. Cannot fail for these.
        other => out.push_str(&serde_json::to_string(other).unwrap_or_default()),
    }
}

fn format_number(number: &Number) -> String {
    match number.as_f64() {
        Some(float) if number.is_f64() => {
            let narrow = float as f32;
            let text = if f64::from(narrow) == float { narrow.to_string() } else { float.to_string() };
            if text.contains(['.', 'e', 'E']) { text } else { format!("{text}.0") }
        }
        _ => number.to_string(),
    }
}

fn push_indent(out: &mut String, indent: usize) {
    for _ in 0..indent {
        out.push_str("  ");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floats_use_shortest_f32_form() {
        let widened = Number::from_f64(f64::from(0.1_f32)).unwrap();
        assert_eq!(format_number(&widened), "0.1");
        assert_eq!(format_number(&Number::from_f64(2.0).unwrap()), "2.0");
        assert_eq!(format_number(&Number::from(3)), "3");
        assert_eq!(format_number(&Number::from_f64(0.1).unwrap()), "0.1");
    }

    #[test]
    fn layout() {
        let mut out = String::new();
        let value = serde_json::json!({"a": [1.0, 2.0], "b": {}, "c": [{"d": "x"}], "e": []});
        write_value(&mut out, &value, 0);
        assert_eq!(
            out,
            "{\n  \"a\": [1.0, 2.0],\n  \"b\": {},\n  \"c\": [\n    {\n      \"d\": \"x\"\n    }\n  ],\n  \"e\": []\n}"
        );
    }
}
