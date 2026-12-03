//! Device state resources, updated once per frame (`PreUpdate`) from raw input.
//!
//! - `button_states.rs`: [`ButtonStates`], allocation-free pressed / just pressed / just released bit sets.
//! - `keyboard.rs`: [`Keyboard`].
//! - `mouse.rs`: [`Mouse`].
//! - `gamepads.rs`: [`Gamepads`], [`GamepadId`].

mod button_states;
mod gamepads;
mod keyboard;
mod mouse;

pub use button_states::ButtonStates;
pub use gamepads::{GamepadId, Gamepads};
pub use keyboard::Keyboard;
pub use mouse::Mouse;
