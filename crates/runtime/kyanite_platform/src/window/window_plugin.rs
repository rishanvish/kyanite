//! `WindowPlugin`: opens the desktop window and drives frames from its event loop.

use kyanite_app::{App, Plugin};
use kyanite_input::InputPlugin;

use super::{WindowCloseRequested, WindowFocusChanged, WindowResized};
use crate::WindowRunner;

/// Opens one desktop window (winit) and makes its event loop drive the app's frames.
///
/// - Installs a [`WindowRunner`]: `app.run()` opens the window, runs one frame per event-loop
///   iteration, and returns when the window is closed or a system calls `ExitRequest::request_exit`.
/// - Adds `kyanite_input::InputPlugin` if it is not there yet, and feeds it keyboard and mouse.
/// - Registers [`WindowResized`], [`WindowCloseRequested`] and [`WindowFocusChanged`].
/// - Inserts [`crate::PrimaryWindow`] once the window exists (before `Startup`).
///
/// `width` and `height` are in logical pixels (scaled by the OS display scale).
/// Desktop only: on Android the XR runner drives frames.
///
/// ```
/// use kyanite_app::prelude::*;
/// use kyanite_platform::WindowPlugin;
/// let mut app = App::new();
/// app.add_plugin(WindowPlugin { title: "Coin Rush".into(), ..WindowPlugin::default() });
/// // app.run(); // opens the window
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowPlugin {
    /// Window title.
    pub title: String,
    /// Initial width in logical pixels.
    pub width: u32,
    /// Initial height in logical pixels.
    pub height: u32,
    /// Whether the user can resize the window.
    pub resizable: bool,
    /// Whether the renderer should present with vertical sync (read from `PrimaryWindow::vsync`).
    pub vsync: bool,
}

impl Default for WindowPlugin {
    /// "Kyanite", 1280x720, resizable, vsync on.
    ///
    /// ```
    /// let plugin = kyanite_platform::WindowPlugin::default();
    /// assert_eq!((plugin.width, plugin.height), (1280, 720));
    /// ```
    fn default() -> Self {
        Self { title: "Kyanite".to_owned(), width: 1280, height: 720, resizable: true, vsync: true }
    }
}

impl Plugin for WindowPlugin {
    fn build(&self, app: &mut App) {
        if !app.has_plugin(std::any::type_name::<InputPlugin>()) {
            app.add_plugin(InputPlugin);
        }
        app.add_message::<WindowResized>()
            .add_message::<WindowCloseRequested>()
            .add_message::<WindowFocusChanged>();
        app.set_runner(WindowRunner::new(self.clone()));
    }
}
