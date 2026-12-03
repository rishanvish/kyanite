//! Desktop gamepads through gilrs (desktop only).
//!
//! - `gamepad_plugin.rs`: [`GamepadPlugin`] and the polling system.
//! - `gilrs_translation.rs`: pure gilrs → `kyanite_input` translation.

mod gamepad_plugin;
mod gilrs_translation;

pub use gamepad_plugin::GamepadPlugin;
