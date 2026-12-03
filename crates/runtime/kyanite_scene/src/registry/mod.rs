//! Which components scene files may contain, and how each converts from/to JSON.
//!
//! - `registration.rs`: [`ComponentRegistration`], one component type (name, schema, JSON codec).
//! - `component_registry.rs`: [`ComponentRegistry`], the resource holding them by name.
//! - `app_ext.rs`: [`SceneAppExt`], `app.register_component::<T>()`.

mod app_ext;
mod component_registry;
mod registration;

pub use app_ext::SceneAppExt;
pub use component_registry::ComponentRegistry;
pub use registration::ComponentRegistration;
pub(crate) use registration::PreparedInsert;
