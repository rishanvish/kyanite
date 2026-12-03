//! Mouse translation: winit buttons, cursor and wheel to `kyanite_input` commands (pure functions).

use kyanite_input::{InputCommand, MouseButton};
use kyanite_math::Vec2;
use winit::dpi::PhysicalPosition;
use winit::event::{ElementState, MouseButton as WinitMouseButton, MouseScrollDelta};

/// Pixel-precise scroll (touchpads) is converted to lines with this ratio.
pub const PIXELS_PER_SCROLL_LINE: f32 = 40.0;

/// Translates a winit mouse button. Extra buttons (`Other(n)`) return `None`.
///
/// ```
/// use kyanite_platform::translate::mouse_button_from_winit;
/// assert_eq!(mouse_button_from_winit(winit::event::MouseButton::Left), Some(kyanite_input::MouseButton::Left));
/// assert_eq!(mouse_button_from_winit(winit::event::MouseButton::Other(9)), None);
/// ```
pub fn mouse_button_from_winit(button: WinitMouseButton) -> Option<MouseButton> {
    Some(match button {
        WinitMouseButton::Left => MouseButton::Left,
        WinitMouseButton::Right => MouseButton::Right,
        WinitMouseButton::Middle => MouseButton::Middle,
        WinitMouseButton::Back => MouseButton::Back,
        WinitMouseButton::Forward => MouseButton::Forward,
        WinitMouseButton::Other(_) => return None,
    })
}

/// The input command for a winit mouse button event.
///
/// ```
/// use kyanite_platform::translate::mouse_button_command;
/// use winit::event::{ElementState, MouseButton};
/// let command = mouse_button_command(MouseButton::Right, ElementState::Released);
/// assert_eq!(command, Some(kyanite_input::InputCommand::MouseRelease(kyanite_input::MouseButton::Right)));
/// ```
pub fn mouse_button_command(button: WinitMouseButton, state: ElementState) -> Option<InputCommand> {
    let button = mouse_button_from_winit(button)?;
    Some(match state {
        ElementState::Pressed => InputCommand::MousePress(button),
        ElementState::Released => InputCommand::MouseRelease(button),
    })
}

/// The input command for a cursor move (window pixels, top-left origin).
///
/// ```
/// use kyanite_platform::translate::cursor_command;
/// let command = cursor_command(winit::dpi::PhysicalPosition::new(12.0, 34.0));
/// assert_eq!(command, kyanite_input::InputCommand::MouseMoveTo(kyanite_math::Vec2::new(12.0, 34.0)));
/// ```
pub fn cursor_command(position: PhysicalPosition<f64>) -> InputCommand {
    InputCommand::MouseMoveTo(Vec2::new(position.x as f32, position.y as f32))
}

/// The input command for a wheel event, in lines (Y positive = scrolling up).
///
/// ```
/// use kyanite_platform::translate::scroll_command;
/// use winit::event::MouseScrollDelta;
/// let command = scroll_command(MouseScrollDelta::LineDelta(0.0, 1.0));
/// assert_eq!(command, kyanite_input::InputCommand::MouseScroll(kyanite_math::Vec2::Y));
/// ```
pub fn scroll_command(delta: MouseScrollDelta) -> InputCommand {
    let lines = match delta {
        MouseScrollDelta::LineDelta(x, y) => Vec2::new(x, y),
        MouseScrollDelta::PixelDelta(pixels) => {
            Vec2::new(pixels.x as f32, pixels.y as f32) / PIXELS_PER_SCROLL_LINE
        }
    };
    InputCommand::MouseScroll(lines)
}

/// The input command for raw device motion (`DeviceEvent::MouseMotion`).
///
/// ```
/// use kyanite_platform::translate::motion_command;
/// assert_eq!(motion_command((2.0, -1.0)), kyanite_input::InputCommand::MouseMotion(kyanite_math::Vec2::new(2.0, -1.0)));
/// ```
pub fn motion_command(delta: (f64, f64)) -> InputCommand {
    InputCommand::MouseMotion(Vec2::new(delta.0 as f32, delta.1 as f32))
}
