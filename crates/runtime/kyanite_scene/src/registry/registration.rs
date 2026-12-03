//! `ComponentRegistration`: how one component type is read from and written to scene JSON.

use std::any::TypeId;

use kyanite_core::{KyError, KyResult, codes};
use kyanite_ecs::bevy_ecs::world::{EntityRef, EntityWorldMut};
use kyanite_ecs::prelude::{Component, Name};
use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

/// A decoded component, ready to be inserted into an entity.
pub(crate) type PreparedInsert = Box<dyn FnOnce(&mut EntityWorldMut) + Send + Sync>;
type PrepareFn = fn(Value) -> Result<PreparedInsert, String>;
type ReadFn = for<'w> fn(&EntityRef<'w>) -> Option<Value>;
type SubschemaFn = fn(&mut SchemaGenerator) -> Schema;

/// One entry of the [`crate::ComponentRegistry`]: a component's JSON name, its JSON Schema and
/// the functions converting it from and to JSON.
///
/// ```
/// use kyanite_ecs::prelude::*;
/// use kyanite_scene::{ComponentRegistry, prelude::*};
///
/// let mut registry = ComponentRegistry::default();
/// registry.register::<Transform>();
/// let registration = registry.get("Transform").unwrap();
/// let mut world = World::new();
/// let mut entity = world.spawn_empty();
/// registration.insert_from_json(&mut entity, serde_json::json!({"position": [0.0, 2.0, 0.0]})).unwrap();
/// let json = registration.read_as_json(&entity.as_readonly()).unwrap();
/// assert_eq!(json["position"], serde_json::json!([0.0, 2.0, 0.0]));
/// ```
pub struct ComponentRegistration {
    name: String,
    type_id: TypeId,
    type_name: &'static str,
    schema: Value,
    prepare: PrepareFn,
    read: ReadFn,
    subschema: SubschemaFn,
}

impl ComponentRegistration {
    /// The registration of a serde component `T` under `name`.
    ///
    /// ```
    /// use kyanite_scene::{ComponentRegistration, prelude::*};
    /// let registration = ComponentRegistration::of::<Transform>("Transform");
    /// assert_eq!(registration.name(), "Transform");
    /// ```
    pub fn of<T>(name: &str) -> Self
    where
        T: Component + Serialize + DeserializeOwned + JsonSchema + Clone,
    {
        Self {
            name: name.to_owned(),
            type_id: TypeId::of::<T>(),
            type_name: std::any::type_name::<T>(),
            schema: schemars::schema_for!(T).to_value(),
            prepare: prepare_typed::<T>,
            read: read_typed::<T>,
            subschema: |generator| generator.subschema_for::<T>(),
        }
    }

    /// The registration of bevy's `Name`, written in JSON as a plain string.
    pub(crate) fn entity_name() -> Self {
        Self {
            name: "Name".to_owned(),
            type_id: TypeId::of::<Name>(),
            type_name: std::any::type_name::<Name>(),
            schema: schemars::schema_for!(String).to_value(),
            prepare: prepare_name,
            read: |entity| entity.get::<Name>().map(|name| Value::String(name.as_str().to_owned())),
            subschema: |generator| generator.subschema_for::<String>(),
        }
    }

    /// The name used as key in a scene's `"components"` object.
    ///
    /// ```
    /// use kyanite_scene::{ComponentRegistration, prelude::*};
    /// assert_eq!(ComponentRegistration::of::<Transform>("Pose").name(), "Pose");
    /// ```
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The full Rust type name (for messages).
    ///
    /// ```
    /// use kyanite_scene::{ComponentRegistration, prelude::*};
    /// assert!(ComponentRegistration::of::<Transform>("Transform").type_name().ends_with("Transform"));
    /// ```
    pub fn type_name(&self) -> &'static str {
        self.type_name
    }

    /// The Rust type of the component.
    ///
    /// ```
    /// use std::any::TypeId;
    /// use kyanite_scene::{ComponentRegistration, prelude::*};
    /// let registration = ComponentRegistration::of::<Transform>("Transform");
    /// assert_eq!(registration.type_id(), TypeId::of::<Transform>());
    /// ```
    pub fn type_id(&self) -> TypeId {
        self.type_id
    }

    /// The component's standalone JSON Schema (draft 2020-12).
    ///
    /// ```
    /// use kyanite_scene::{ComponentRegistration, prelude::*};
    /// let schema = ComponentRegistration::of::<Transform>("Transform").schema().clone();
    /// assert!(schema["properties"]["rotation_degrees"].is_object());
    /// ```
    pub fn schema(&self) -> &Value {
        &self.schema
    }

    /// Decodes `value` and inserts the component into `entity` (replacing a previous value).
    /// Fails with `KY2003` and the path of the bad field if `value` does not match the schema.
    ///
    /// ```
    /// use kyanite_ecs::prelude::*;
    /// use kyanite_scene::{ComponentRegistration, prelude::*};
    /// let registration = ComponentRegistration::of::<Transform>("Transform");
    /// let mut world = World::new();
    /// let mut entity = world.spawn_empty();
    /// let error = registration.insert_from_json(&mut entity, serde_json::json!({"size": 1})).unwrap_err();
    /// assert_eq!(error.code().to_string(), "KY2003");
    /// ```
    pub fn insert_from_json(&self, entity: &mut EntityWorldMut, value: Value) -> KyResult<()> {
        let insert = self.prepare(value).map_err(|message| {
            KyError::new(&codes::assets::SCENE_INVALID, format!("component `{}`: {message}", self.name))
        })?;
        insert(entity);
        Ok(())
    }

    /// Encodes the entity's component as JSON, or `None` if the entity does not have it.
    ///
    /// ```
    /// use kyanite_ecs::prelude::*;
    /// use kyanite_scene::{ComponentRegistration, prelude::*};
    /// let registration = ComponentRegistration::of::<Transform>("Transform");
    /// let mut world = World::new();
    /// let entity = world.spawn_empty().id();
    /// assert!(registration.read_as_json(&world.entity(entity)).is_none());
    /// ```
    pub fn read_as_json(&self, entity: &EntityRef) -> Option<Value> {
        (self.read)(entity)
    }

    /// Decodes `value` without touching any entity (validation before spawning).
    pub(crate) fn prepare(&self, value: Value) -> Result<PreparedInsert, String> {
        (self.prepare)(value)
    }

    /// Adds this component's schema to `generator` and returns a reference to it.
    pub(crate) fn subschema(&self, generator: &mut SchemaGenerator) -> Schema {
        (self.subschema)(generator)
    }
}

fn decode<T: DeserializeOwned>(value: Value) -> Result<T, String> {
    serde_path_to_error::deserialize(value).map_err(|error| {
        let path = error.path().to_string();
        if path == "." { error.inner().to_string() } else { format!("at `{path}`: {}", error.inner()) }
    })
}

fn prepare_typed<T: Component + DeserializeOwned>(value: Value) -> Result<PreparedInsert, String> {
    let component: T = decode(value)?;
    Ok(Box::new(move |entity: &mut EntityWorldMut| {
        entity.insert(component);
    }))
}

fn prepare_name(value: Value) -> Result<PreparedInsert, String> {
    let name: String = decode(value)?;
    Ok(Box::new(move |entity: &mut EntityWorldMut| {
        entity.insert(Name::new(name));
    }))
}

fn read_typed<T: Component + Serialize>(entity: &EntityRef) -> Option<Value> {
    let component = entity.get::<T>()?;
    match serde_json::to_value(component) {
        Ok(mut value) => {
            shorten_f32_floats(&mut value);
            Some(value)
        }
        Err(error) => {
            tracing::warn!("component `{}` could not be saved: {error}", std::any::type_name::<T>());
            None
        }
    }
}

/// `f32` fields become `f64` JSON numbers (`0.6_f32` → `0.6000000238418579`). Replace each float
/// that is exactly an `f32` by the `f64` of its shortest `f32` text (`0.6`), so captured values
/// equal values parsed from files.
fn shorten_f32_floats(value: &mut Value) {
    match value {
        Value::Number(number) if number.is_f64() => {
            let Some(float) = number.as_f64() else { return };
            let narrow = float as f32;
            if f64::from(narrow) == float
                && let Ok(short) = narrow.to_string().parse::<f64>()
                && let Some(shortened) = serde_json::Number::from_f64(short)
            {
                *number = shortened;
            }
        }
        Value::Array(items) => items.iter_mut().for_each(shorten_f32_floats),
        Value::Object(map) => map.values_mut().for_each(shorten_f32_floats),
        _ => {}
    }
}
