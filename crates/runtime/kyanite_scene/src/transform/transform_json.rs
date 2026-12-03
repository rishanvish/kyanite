//! The JSON form of [`Transform`]: Euler angles in degrees, every key optional.

use std::borrow::Cow;

use kyanite_math::Vec3;
use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::Transform;
use super::transform_component::rotation_from_degrees;

/// Position, rotation and scale relative to the parent entity.
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(rename = "Transform")]
struct TransformJson {
    /// Position in meters `[x, y, z]` (Y up, -Z forward). Default `[0.0, 0.0, 0.0]`.
    #[serde(default = "zero")]
    position: [f32; 3],
    /// Rotation as Euler angles in degrees, applied in X, Y, Z order. Default `[0.0, 0.0, 0.0]`.
    #[serde(default = "zero")]
    rotation_degrees: [f32; 3],
    /// Scale factor per axis. Default `[1.0, 1.0, 1.0]`.
    #[serde(default = "one")]
    scale: [f32; 3],
}

fn zero() -> [f32; 3] {
    [0.0; 3]
}

fn one() -> [f32; 3] {
    [1.0; 3]
}

impl Serialize for Transform {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        TransformJson {
            position: self.position.to_array(),
            rotation_degrees: self.rotation_degrees().to_array(),
            scale: self.scale.to_array(),
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Transform {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let json = TransformJson::deserialize(deserializer)?;
        Ok(Self {
            position: Vec3::from_array(json.position),
            rotation: rotation_from_degrees(Vec3::from_array(json.rotation_degrees)),
            scale: Vec3::from_array(json.scale),
        })
    }
}

impl JsonSchema for Transform {
    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("Transform")
    }

    fn schema_id() -> Cow<'static, str> {
        Cow::Borrowed(concat!(module_path!(), "::Transform"))
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        TransformJson::json_schema(generator)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_keys_use_defaults() {
        let transform: Transform = serde_json::from_str(r#"{"position": [1.0, 2.0, 3.0]}"#).unwrap();
        assert_eq!(transform, Transform::from_position(Vec3::new(1.0, 2.0, 3.0)));
    }

    #[test]
    fn unknown_keys_are_rejected() {
        let error = serde_json::from_str::<Transform>(r#"{"rotation": [0, 0, 0]}"#).unwrap_err();
        assert!(error.to_string().contains("rotation_degrees"), "{error}");
    }

    #[test]
    fn serializes_degrees() {
        let transform = Transform::IDENTITY.with_rotation_degrees(Vec3::new(0.0, 45.0, 0.0));
        let json = serde_json::to_value(transform).unwrap();
        assert_eq!(json["rotation_degrees"], serde_json::json!([0.0, 45.0, 0.0]));
    }
}
