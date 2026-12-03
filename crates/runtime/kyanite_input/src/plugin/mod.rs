//! Wiring into the app.
//!
//! - `input_plugin.rs`: [`InputPlugin`], resources and systems.
//! - `input_systems.rs`: the `PreUpdate` systems and their ordering set [`InputSystems`].

mod input_plugin;
mod input_systems;

pub use input_plugin::InputPlugin;
pub use input_systems::InputSystems;
