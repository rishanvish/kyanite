//! The JSON Schema of scene files, including every registered component's schema.

use schemars::SchemaGenerator;
use serde_json::{Map, Value, json};

use super::SceneFile;
use crate::registry::ComponentRegistry;

/// The full JSON Schema (draft 2020-12) of a scene file for this registry: the `components`
/// object of each entity accepts exactly the registered components, each with its own schema.
/// Write it next to your scenes (e.g. `scene.schema.json`) and point `"$schema"` at it so editors
/// and agents validate files while writing them.
///
/// ```
/// use kyanite_scene::{ComponentRegistry, export_scene_schema, prelude::*};
/// let mut registry = ComponentRegistry::default();
/// registry.register::<Transform>();
/// let schema = export_scene_schema(&registry);
/// let components = &schema["$defs"]["SceneEntity"]["properties"]["components"];
/// assert!(components["properties"]["Transform"].is_object());
/// assert_eq!(components["additionalProperties"], false);
/// ```
pub fn export_scene_schema(registry: &ComponentRegistry) -> Value {
    let mut generator = SchemaGenerator::default();
    let mut properties = Map::new();
    for registration in registry.iter() {
        let mut subschema = registration.subschema(&mut generator).to_value();
        if let Value::Object(object) = &mut subschema
            && !object.contains_key("description")
        {
            object.insert(
                "description".into(),
                Value::String(format!("Component `{}`.", registration.type_name())),
            );
        }
        properties.insert(registration.name().to_owned(), subschema);
    }
    let mut root = generator.into_root_schema_for::<SceneFile>().to_value();
    let components = json!({
        "description": "Components keyed by registered component name.",
        "type": "object",
        "properties": properties,
        "additionalProperties": false,
    });
    if let Some(slot) = root.pointer_mut("/$defs/SceneEntity/properties/components") {
        *slot = components;
    }
    root
}
