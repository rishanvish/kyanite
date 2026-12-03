//! The scene / prefab file format (ADR 0006): strict JSON, checked, written deterministically.
//!
//! - `scene_file.rs`: [`SceneFile`], [`SceneEntity`], [`SCENE_FORMAT_VERSION`].
//! - `parse.rs`: `SceneFile::from_json_str` / `SceneFile::load` (positions + JSON paths in errors).
//! - `structure_check.rs`: version, unique ids, known parents, no cycles.
//! - `component_check.rs`: `SceneFile::validate` against a component registry.
//! - `writer.rs`: `SceneFile::to_json_string_pretty` / `SceneFile::save`.
//! - `schema_export.rs`: [`export_scene_schema`], the full JSON Schema for editors and agents.

mod component_check;
mod parse;
mod scene_file;
mod schema_export;
mod structure_check;
mod writer;

pub(crate) use component_check::prepare_components;
pub use scene_file::{SCENE_FORMAT_VERSION, SceneEntity, SceneFile};
pub use schema_export::export_scene_schema;
pub(crate) use structure_check::check_structure;
