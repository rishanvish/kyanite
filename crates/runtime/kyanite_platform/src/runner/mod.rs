//! The desktop frame loop (desktop only).
//!
//! - `window_runner.rs`: [`WindowRunner`], the `kyanite_app::runner::Runner` built on winit.
//! - `app_handler.rs`: the winit `ApplicationHandler` that owns the app while it runs.

mod app_handler;
mod window_runner;

pub use window_runner::WindowRunner;
