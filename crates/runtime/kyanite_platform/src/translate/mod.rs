//! Pure translation of winit events to `kyanite_input` commands (desktop only). Kept free of
//! side effects so it is testable without a display.
//!
//! - `key_translation.rs`: [`key_code_from_winit`], [`keyboard_command`].
//! - `pointer_translation.rs`: mouse buttons, cursor, wheel and raw motion.
//! - `event_translation.rs`: [`window_event_command`], one window event to one command.

mod event_translation;
mod key_translation;
mod pointer_translation;

pub use event_translation::window_event_command;
pub use key_translation::{key_code_from_winit, keyboard_command};
pub use pointer_translation::{
    PIXELS_PER_SCROLL_LINE, cursor_command, motion_command, mouse_button_command, mouse_button_from_winit,
    scroll_command,
};
