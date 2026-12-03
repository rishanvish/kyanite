//! Window messages written by the window runner.

use kyanite_ecs::bevy_ecs;
use kyanite_ecs::prelude::Message;

/// The window's drawable area changed size (physical pixels). The renderer resizes its surface.
///
/// ```
/// use kyanite_app::prelude::*;
/// use kyanite_platform::WindowResized;
/// fn on_resize(mut resized: MessageReader<WindowResized>) {
///     for size in resized.read() {
///         let _aspect = size.width as f32 / size.height.max(1) as f32;
///     }
/// }
/// # let _ = on_resize;
/// ```
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowResized {
    /// New width in physical pixels (0 when minimized).
    pub width: u32,
    /// New height in physical pixels (0 when minimized).
    pub height: u32,
}

/// The user asked to close the window. The app then runs one last frame (so systems can read
/// this message, e.g. to save) and exits with `AppExit::Success`.
///
/// ```
/// use kyanite_app::prelude::*;
/// use kyanite_platform::WindowCloseRequested;
/// fn save_on_close(mut closing: MessageReader<WindowCloseRequested>) {
///     if closing.read().next().is_some() { /* save the game */ }
/// }
/// # let _ = save_on_close;
/// ```
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowCloseRequested;

/// The window gained or lost keyboard focus. On focus loss every held key and button is released.
///
/// ```
/// use kyanite_app::prelude::*;
/// use kyanite_platform::WindowFocusChanged;
/// fn pause_when_unfocused(mut focus: MessageReader<WindowFocusChanged>) {
///     for change in focus.read() {
///         if !change.focused { /* open the pause menu */ }
///     }
/// }
/// # let _ = pause_when_unfocused;
/// ```
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowFocusChanged {
    /// Whether the window now has focus.
    pub focused: bool,
}
