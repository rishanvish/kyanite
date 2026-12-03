//! # kyanite_platform
//!
//! Desktop platform layer: the OS window and its event loop (winit 0.30), and translation of
//! keyboard, mouse and gamepad (gilrs) events into `kyanite_input`. It knows nothing about
//! rendering: the renderer creates its surface from [`PrimaryWindow::handle`].
//!
//! - `window/`: [`WindowPlugin`], [`PrimaryWindow`], [`WindowHandleSource`] and window messages.
//! - `runner/`: [`WindowRunner`], frames driven by the event loop.
//! - `translate/`: pure winit → `kyanite_input::InputCommand` functions.
//! - `gamepad/`: [`GamepadPlugin`], gilrs → `kyanite_input::Gamepads`.
//!
//! **Android** (Meta Quest): the XR runner drives frames, so winit and gilrs are not compiled;
//! only [`WindowHandleSource`] and the window messages exist there.
//!
//! ```no_run
//! use kyanite_app::prelude::*;
//! use kyanite_platform::{GamepadPlugin, WindowPlugin};
//!
//! let mut app = App::new();
//! app.add_plugin(WindowPlugin { title: "My Game".into(), ..WindowPlugin::default() });
//! app.add_plugin(GamepadPlugin);
//! let exit = app.run(); // returns when the window is closed
//! assert!(exit.is_success());
//! ```

#[cfg(not(target_os = "android"))]
mod gamepad;
#[cfg(not(target_os = "android"))]
mod runner;
#[cfg(not(target_os = "android"))]
pub mod translate;
mod window;

#[cfg(not(target_os = "android"))]
pub use gamepad::GamepadPlugin;
#[cfg(not(target_os = "android"))]
pub use runner::WindowRunner;
#[cfg(not(target_os = "android"))]
pub use window::{PrimaryWindow, WindowPlugin};
pub use window::{WindowCloseRequested, WindowFocusChanged, WindowHandleSource, WindowResized};

/// Gameplay-facing platform items. Re-exported by `kyanite::prelude`.
pub mod prelude {
    #[cfg(not(target_os = "android"))]
    pub use crate::{GamepadPlugin, PrimaryWindow, WindowPlugin};
    pub use crate::{WindowCloseRequested, WindowFocusChanged, WindowResized};
}
