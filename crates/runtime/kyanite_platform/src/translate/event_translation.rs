//! Window event translation: one winit `WindowEvent` to at most one input command (pure function).

use kyanite_input::InputCommand;
use winit::event::WindowEvent;

use super::{cursor_command, keyboard_command, mouse_button_command, scroll_command};

/// The input command carried by a window event, if any. Losing focus releases everything held,
/// so keys never stay stuck after alt-tab.
///
/// ```
/// use kyanite_platform::translate::window_event_command;
/// use winit::event::WindowEvent;
/// assert_eq!(window_event_command(&WindowEvent::Focused(false)), Some(kyanite_input::InputCommand::ReleaseAll));
/// assert_eq!(window_event_command(&WindowEvent::Focused(true)), None);
/// ```
pub fn window_event_command(event: &WindowEvent) -> Option<InputCommand> {
    match event {
        WindowEvent::KeyboardInput { event, .. } => {
            keyboard_command(event.physical_key, event.state, event.repeat)
        }
        WindowEvent::MouseInput { state, button, .. } => mouse_button_command(*button, *state),
        WindowEvent::CursorMoved { position, .. } => Some(cursor_command(*position)),
        WindowEvent::MouseWheel { delta, .. } => Some(scroll_command(*delta)),
        WindowEvent::Focused(false) => Some(InputCommand::ReleaseAll),
        _ => None,
    }
}
