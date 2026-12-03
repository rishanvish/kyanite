//! `WindowRunner`: runs the app inside winit's event loop.

use kyanite_app::runner::Runner;
use kyanite_app::{App, AppExit};
use kyanite_core::{KyError, codes};
use kyanite_log::tracing;
use winit::event_loop::{ControlFlow, EventLoop};

use super::app_handler::WindowAppHandler;
use crate::WindowPlugin;

/// Drives frames from the desktop event loop. Installed by [`WindowPlugin`]; use it directly
/// only to build a custom plugin.
///
/// One frame (`app.update()`) runs each time the event loop has processed pending OS events.
/// The run ends with `AppExit::Success` when the window is closed, with the exit requested
/// through `ExitRequest`, or with `AppExit::Error` (code `KY4101`) if no window can be created.
///
/// ```no_run
/// use kyanite_app::prelude::*;
/// use kyanite_platform::{WindowPlugin, WindowRunner};
/// let mut app = App::new();
/// app.set_runner(WindowRunner::new(WindowPlugin::default()));
/// let exit = app.run();
/// # let _ = exit;
/// ```
#[derive(Clone, Debug)]
pub struct WindowRunner {
    settings: WindowPlugin,
}

impl WindowRunner {
    /// Creates a runner that opens a window with these settings.
    ///
    /// ```
    /// let runner = kyanite_platform::WindowRunner::new(kyanite_platform::WindowPlugin::default());
    /// # let _ = runner;
    /// ```
    pub fn new(settings: WindowPlugin) -> Self {
        Self { settings }
    }
}

impl Runner for WindowRunner {
    fn run(self: Box<Self>, app: App) -> AppExit {
        let event_loop = match EventLoop::new() {
            Ok(event_loop) => event_loop,
            Err(source) => return window_error("the OS event loop could not be created", source),
        };
        event_loop.set_control_flow(ControlFlow::Poll);
        let mut handler = WindowAppHandler::new(app, self.settings);
        if let Err(source) = event_loop.run_app(&mut handler) {
            return window_error("the OS event loop stopped with an error", source);
        }
        handler.into_exit()
    }
}

/// Logs a `KY4101` error and turns it into an `AppExit::Error`.
pub(crate) fn window_error(detail: &str, source: impl std::error::Error + Send + Sync + 'static) -> AppExit {
    let error = KyError::new(&codes::render::WINDOW_CREATION_FAILED, detail).with_source(source);
    tracing::error!("{error}");
    AppExit::Error(error.to_string())
}
