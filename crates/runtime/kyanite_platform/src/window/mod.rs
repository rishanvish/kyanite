//! The window as seen by the rest of the engine.
//!
//! - `handle_source.rs`: [`WindowHandleSource`], raw handles for the renderer (all platforms).
//! - `window_messages.rs`: [`WindowResized`], [`WindowCloseRequested`], [`WindowFocusChanged`] (all platforms).
//! - `window_plugin.rs`: [`WindowPlugin`] (desktop only).
//! - `primary_window.rs`: [`PrimaryWindow`] resource (desktop only).

mod handle_source;
#[cfg(not(target_os = "android"))]
mod primary_window;
mod window_messages;
#[cfg(not(target_os = "android"))]
mod window_plugin;

pub use handle_source::WindowHandleSource;
#[cfg(not(target_os = "android"))]
pub use primary_window::PrimaryWindow;
pub use window_messages::{WindowCloseRequested, WindowFocusChanged, WindowResized};
#[cfg(not(target_os = "android"))]
pub use window_plugin::WindowPlugin;
