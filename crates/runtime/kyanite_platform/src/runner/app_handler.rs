//! winit `ApplicationHandler` owning the app: window creation, events, frames, exit.

use std::sync::Arc;

use kyanite_app::{App, AppExit, ExitRequest};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{DeviceEvent, DeviceId, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::window::{Window, WindowId};

use super::window_runner::window_error;
use crate::translate::{motion_command, window_event_command};
use crate::{PrimaryWindow, WindowCloseRequested, WindowFocusChanged, WindowPlugin, WindowResized};

/// State of a running window app. Frames run in `about_to_wait`, once per event-loop iteration.
pub(crate) struct WindowAppHandler {
    app: App,
    settings: WindowPlugin,
    window: Option<Arc<Window>>,
    exit: Option<AppExit>,
}

impl WindowAppHandler {
    pub(crate) fn new(app: App, settings: WindowPlugin) -> Self {
        Self { app, settings, window: None, exit: None }
    }

    /// How the run ended (`Success` if the loop stopped without an explicit reason).
    pub(crate) fn into_exit(self) -> AppExit {
        self.exit.unwrap_or(AppExit::Success)
    }

    fn finish(&mut self, event_loop: &ActiveEventLoop, exit: AppExit) {
        self.exit.get_or_insert(exit);
        event_loop.exit();
    }

    fn create_window(&mut self, event_loop: &ActiveEventLoop) {
        let attributes = Window::default_attributes()
            .with_title(self.settings.title.clone())
            .with_inner_size(LogicalSize::new(self.settings.width.max(1), self.settings.height.max(1)))
            .with_resizable(self.settings.resizable);
        match event_loop.create_window(attributes) {
            Ok(window) => {
                let window = Arc::new(window);
                self.app.insert_resource(PrimaryWindow::new(window.clone(), self.settings.vsync));
                self.window = Some(window);
            }
            Err(source) => {
                let exit = window_error("the OS refused to create the window", source);
                self.finish(event_loop, exit);
            }
        }
    }

    fn on_close_requested(&mut self, event_loop: &ActiveEventLoop) {
        // One last frame so systems can react to the message (save, send "bye"...).
        self.app.world_mut().write_message(WindowCloseRequested);
        self.app.world_mut().resource_mut::<ExitRequest>().request_exit();
        self.app.update();
        let exit = self.app.requested_exit().unwrap_or(AppExit::Success);
        self.finish(event_loop, exit);
    }

    fn on_resized(&mut self, width: u32, height: u32) {
        let world = self.app.world_mut();
        if let Some(mut window) = world.get_resource_mut::<PrimaryWindow>() {
            window.set_size_pixels(width, height);
        }
        world.write_message(WindowResized { width, height });
    }

    fn on_focus_changed(&mut self, focused: bool) {
        let world = self.app.world_mut();
        if let Some(mut window) = world.get_resource_mut::<PrimaryWindow>() {
            window.set_focused(focused);
        }
        world.write_message(WindowFocusChanged { focused });
    }
}

impl ApplicationHandler for WindowAppHandler {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() && self.exit.is_none() {
            self.create_window(event_loop);
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _window_id: WindowId, event: WindowEvent) {
        if self.exit.is_some() {
            return;
        }
        if let Some(command) = window_event_command(&event) {
            command.apply_to_world(self.app.world_mut());
        }
        match event {
            WindowEvent::CloseRequested => self.on_close_requested(event_loop),
            WindowEvent::Resized(size) => self.on_resized(size.width, size.height),
            WindowEvent::Focused(focused) => self.on_focus_changed(focused),
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                if let Some(mut window) = self.app.world_mut().get_resource_mut::<PrimaryWindow>() {
                    window.set_scale_factor(scale_factor);
                }
            }
            _ => {}
        }
    }

    fn device_event(&mut self, _event_loop: &ActiveEventLoop, _device_id: DeviceId, event: DeviceEvent) {
        if let DeviceEvent::MouseMotion { delta } = event {
            motion_command(delta).apply_to_world(self.app.world_mut());
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() || self.exit.is_some() {
            return;
        }
        self.app.update();
        if let Some(exit) = self.app.requested_exit() {
            self.finish(event_loop, exit);
        }
    }
}
