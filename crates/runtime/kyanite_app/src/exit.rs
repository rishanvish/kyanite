//! Stopping the app.

use kyanite_ecs::bevy_ecs;
use kyanite_ecs::prelude::Resource;

/// Why the app stopped, returned by [`crate::App::run`].
///
/// ```
/// assert!(kyanite_app::AppExit::Success.is_success());
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AppExit {
    /// Normal end (window closed, exit requested, frame budget reached).
    Success,
    /// The app stopped because of an error; the text is the full error message.
    Error(String),
}

impl AppExit {
    /// Whether the exit is a success.
    ///
    /// ```
    /// assert!(!kyanite_app::AppExit::Error("boom".into()).is_success());
    /// ```
    pub fn is_success(&self) -> bool {
        matches!(self, AppExit::Success)
    }
}

/// Resource systems use to ask the app to stop at the end of the current frame.
///
/// ```
/// use kyanite_app::prelude::*;
///
/// fn quit_immediately(mut exit: ResMut<ExitRequest>) {
///     exit.request_exit();
/// }
///
/// let mut app = App::new();
/// app.add_systems(Update, quit_immediately);
/// app.update();
/// assert!(app.world().resource::<ExitRequest>().is_requested());
/// ```
#[derive(Resource, Clone, Debug, Default)]
pub struct ExitRequest {
    requested: Option<AppExit>,
}

impl ExitRequest {
    /// Asks for a normal exit.
    ///
    /// ```
    /// let mut request = kyanite_app::ExitRequest::default();
    /// request.request_exit();
    /// assert!(request.is_requested());
    /// ```
    pub fn request_exit(&mut self) {
        self.requested.get_or_insert(AppExit::Success);
    }

    /// Asks for an exit caused by an error. The first request wins.
    ///
    /// ```
    /// let mut request = kyanite_app::ExitRequest::default();
    /// request.request_error_exit("lost connection");
    /// assert_eq!(request.requested(), Some(&kyanite_app::AppExit::Error("lost connection".into())));
    /// ```
    pub fn request_error_exit(&mut self, message: impl Into<String>) {
        self.requested.get_or_insert(AppExit::Error(message.into()));
    }

    /// Whether an exit was requested.
    ///
    /// ```
    /// assert!(!kyanite_app::ExitRequest::default().is_requested());
    /// ```
    pub fn is_requested(&self) -> bool {
        self.requested.is_some()
    }

    /// The requested exit, if any.
    ///
    /// ```
    /// assert_eq!(kyanite_app::ExitRequest::default().requested(), None);
    /// ```
    pub fn requested(&self) -> Option<&AppExit> {
        self.requested.as_ref()
    }
}
