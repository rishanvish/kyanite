//! `WindowHandleSource`: what a renderer needs to create a surface, without knowing winit.

use raw_window_handle::{HasDisplayHandle, HasWindowHandle};

/// A window that a renderer can create a GPU surface for (raw-window-handle 0.6).
/// Implemented automatically for every type with both handles that is `Send + Sync`
/// (the winit window on desktop).
///
/// ```
/// use std::sync::Arc;
/// use kyanite_platform::WindowHandleSource;
/// fn create_surface_from(window: Arc<dyn WindowHandleSource>) {
///     let _ = window.window_handle();
///     let _ = window.display_handle();
/// }
/// # let _ = create_surface_from;
/// ```
pub trait WindowHandleSource: HasWindowHandle + HasDisplayHandle + Send + Sync {}

impl<T: HasWindowHandle + HasDisplayHandle + Send + Sync + ?Sized> WindowHandleSource for T {}
