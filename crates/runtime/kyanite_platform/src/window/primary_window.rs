//! `PrimaryWindow` resource: the OS window, exposed to the renderer without winit types.

use std::sync::Arc;

use kyanite_ecs::bevy_ecs;
use kyanite_ecs::prelude::Resource;
use kyanite_math::UVec2;
use winit::window::Window;

use super::WindowHandleSource;

/// The game's window. Inserted by the window runner when the OS window exists (before
/// `Startup` runs), so renderer startup systems can read it.
///
/// ```no_run
/// use kyanite_app::prelude::*;
/// use kyanite_platform::PrimaryWindow;
/// fn create_surface(window: Res<PrimaryWindow>) {
///     let handle = window.handle(); // Arc<dyn WindowHandleSource> for wgpu::Instance::create_surface
///     let size = window.size_pixels();
///     let _ = (handle, size, window.scale_factor(), window.vsync());
/// }
/// # let _ = create_surface;
/// ```
#[derive(Resource, Clone, Debug)]
pub struct PrimaryWindow {
    window: Arc<Window>,
    size_pixels: UVec2,
    scale_factor: f64,
    vsync: bool,
    focused: bool,
}

impl PrimaryWindow {
    pub(crate) fn new(window: Arc<Window>, vsync: bool) -> Self {
        let size = window.inner_size();
        let scale_factor = window.scale_factor();
        Self { window, size_pixels: UVec2::new(size.width, size.height), scale_factor, vsync, focused: true }
    }

    /// Drawable size in physical pixels (0 when minimized).
    ///
    /// ```no_run
    /// # fn check(window: &kyanite_platform::PrimaryWindow) {
    /// let size = window.size_pixels();
    /// # let _ = size; }
    /// ```
    pub fn size_pixels(&self) -> UVec2 {
        self.size_pixels
    }

    /// Ratio of physical to logical pixels (1.0 on a standard display, 2.0 on HiDPI).
    ///
    /// ```no_run
    /// # fn check(window: &kyanite_platform::PrimaryWindow) {
    /// assert!(window.scale_factor() > 0.0);
    /// # }
    /// ```
    pub fn scale_factor(&self) -> f64 {
        self.scale_factor
    }

    /// Whether the renderer should present with vertical sync (from `WindowPlugin::vsync`).
    ///
    /// ```no_run
    /// # fn check(window: &kyanite_platform::PrimaryWindow) {
    /// let _present_mode_is_fifo = window.vsync();
    /// # }
    /// ```
    pub fn vsync(&self) -> bool {
        self.vsync
    }

    /// Whether the window has keyboard focus.
    ///
    /// ```no_run
    /// # fn check(window: &kyanite_platform::PrimaryWindow) {
    /// let _ = window.is_focused();
    /// # }
    /// ```
    pub fn is_focused(&self) -> bool {
        self.focused
    }

    /// Raw window and display handles for creating a GPU surface.
    ///
    /// ```no_run
    /// # fn check(window: &kyanite_platform::PrimaryWindow) {
    /// let handle: std::sync::Arc<dyn kyanite_platform::WindowHandleSource> = window.handle();
    /// # let _ = handle; }
    /// ```
    pub fn handle(&self) -> Arc<dyn WindowHandleSource> {
        self.window.clone()
    }

    /// Asks the OS to change the window title.
    ///
    /// ```no_run
    /// # fn check(window: &kyanite_platform::PrimaryWindow) {
    /// window.set_title("My Game — level 2");
    /// # }
    /// ```
    pub fn set_title(&self, title: &str) {
        self.window.set_title(title);
    }

    pub(crate) fn set_size_pixels(&mut self, width: u32, height: u32) {
        self.size_pixels = UVec2::new(width, height);
    }

    pub(crate) fn set_scale_factor(&mut self, scale_factor: f64) {
        self.scale_factor = scale_factor;
    }

    pub(crate) fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }
}
