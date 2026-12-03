//! Components that link a runtime entity back to its scene-file entry.
//!
//! - `scene_entity_id.rs`: [`SceneEntityId`], the entity's `"id"` in the file.
//! - `scene_entity_note.rs`: [`SceneEntityNote`], the entity's optional `"note"`.

mod scene_entity_id;
mod scene_entity_note;

pub use scene_entity_id::SceneEntityId;
pub use scene_entity_note::SceneEntityNote;
