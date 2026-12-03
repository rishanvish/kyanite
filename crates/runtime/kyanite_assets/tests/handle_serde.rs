//! Handles are written in scene files as their asset path string.

use kyanite_assets::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct TextLabel {
    text: Handle<TextAsset>,
}

#[test]
fn handle_round_trips_as_a_path_string() {
    let label: TextLabel = serde_json::from_str(r#"{ "text": "ui/title.txt" }"#).unwrap();
    assert_eq!(label.text.path().unwrap().as_str(), "ui/title.txt");
    assert!(!label.text.is_resolved());
    assert_eq!(serde_json::to_string(&label).unwrap(), r#"{"text":"ui/title.txt"}"#);
}

#[test]
fn escaping_path_in_a_scene_is_rejected_at_parse_time() {
    let error = serde_json::from_str::<TextLabel>(r#"{ "text": "../secret.txt" }"#).err().unwrap();
    let message = error.to_string();
    assert!(message.contains("KY2100"), "{message}");
    assert!(message.contains("line 1"), "{message}");
}

#[test]
fn runtime_created_handle_cannot_be_saved() {
    let mut texts = Assets::<TextAsset>::default();
    let label = TextLabel { text: texts.add(TextAsset { text: "generated".into() }) };
    let error = serde_json::to_string(&label).unwrap_err();
    assert!(error.to_string().contains("Assets::add"), "{error}");
}

#[test]
fn schema_of_a_handle_is_a_string() {
    let schema = schemars::schema_for!(TextLabel);
    let json = serde_json::to_value(&schema).unwrap();
    assert_eq!(json["properties"]["text"]["type"], "string");
}
