//! Scene-file representation of a `Handle`: the asset path string.

use std::borrow::Cow;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::Handle;
use crate::{Asset, AssetPath};

impl<T: Asset> Serialize for Handle<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self.path() {
            Some(path) => serializer.serialize_str(path.as_str()),
            None => Err(serde::ser::Error::custom(
                "this asset was created at runtime with `Assets::add` and has no file path, so it cannot be saved in a scene; save it to a file under `assets/` and use its path",
            )),
        }
    }
}

impl<'de, T: Asset> Deserialize<'de> for Handle<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let path = AssetPath::new(String::deserialize(deserializer)?);
        if let Err(error) = path.validate() {
            return Err(serde::de::Error::custom(format!(
                "error[{}]: {}; fix: {}",
                error.code(),
                error.detail(),
                error.fix()
            )));
        }
        Ok(Handle::from_path(path))
    }
}

impl<T: Asset> JsonSchema for Handle<T> {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("AssetPath")
    }

    fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "type": "string",
            "minLength": 1,
            "description": "Path of an asset file relative to the project's `assets/` folder, with forward slashes and no `..` (e.g. `models/ship.glb`).",
            "examples": ["models/ship.glb"]
        })
    }
}
