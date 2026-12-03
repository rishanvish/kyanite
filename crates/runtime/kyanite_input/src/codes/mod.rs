//! Platform-independent names for keys, mouse buttons and gamepad controls.
//!
//! - `key_code.rs`: [`KeyCode`].
//! - `mouse_button.rs`: [`MouseButton`].
//! - `gamepad_codes.rs`: [`GamepadButton`], [`GamepadAxis`], [`GamepadStick`].

mod gamepad_codes;
mod key_code;
mod mouse_button;

pub use gamepad_codes::{GamepadAxis, GamepadButton, GamepadStick};
pub use key_code::KeyCode;
pub use mouse_button::MouseButton;
