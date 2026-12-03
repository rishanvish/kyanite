//! The `Runner` trait.

use crate::{App, AppExit};

/// Drives an [`App`]'s frames until it exits. Implemented by the window loop, the XR loop and
/// [`super::HeadlessRunner`].
///
/// ```
/// use kyanite_app::{App, AppExit, runner::Runner};
///
/// struct OneFrame;
/// impl Runner for OneFrame {
///     fn run(self: Box<Self>, mut app: App) -> AppExit {
///         app.update();
///         AppExit::Success
///     }
/// }
///
/// let mut app = App::new();
/// app.set_runner(OneFrame);
/// assert!(app.run().is_success());
/// ```
pub trait Runner: 'static {
    /// Runs frames until the app should stop.
    fn run(self: Box<Self>, app: App) -> AppExit;
}
