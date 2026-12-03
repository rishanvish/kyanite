//! Spatial components and their per-frame propagation.
//!
//! - `transform_component.rs`: [`Transform`], local position/rotation/scale.
//! - `transform_json.rs`: its scene-file form (Euler degrees, optional keys) and JSON Schema.
//! - `global_transform.rs`: [`GlobalTransform`], the computed world transform.
//! - `propagation.rs`: [`TransformPropagationPlugin`] and the [`propagate_transforms`] system.

mod global_transform;
mod propagation;
mod transform_component;
mod transform_json;

pub use global_transform::GlobalTransform;
pub use propagation::{PropagationStack, TransformPropagationPlugin, propagate_transforms};
pub use transform_component::Transform;
