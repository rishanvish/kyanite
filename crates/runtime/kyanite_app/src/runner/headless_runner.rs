//! Runner without window.

use std::time::{Duration, Instant};

use super::Runner;
use crate::{App, AppExit};

/// Runs frames without a window: dedicated servers, tests and `kyanite run --headless --frames N`.
///
/// ```
/// use kyanite_app::{App, runner::HeadlessRunner};
/// let mut app = App::new();
/// app.set_runner(HeadlessRunner::frames(10));
/// assert!(app.run().is_success());
/// ```
#[derive(Clone, Debug)]
pub struct HeadlessRunner {
    max_frames: Option<u64>,
    target_frame_duration: Option<Duration>,
}

impl HeadlessRunner {
    /// Runs exactly `count` frames as fast as possible (unless an exit is requested earlier).
    ///
    /// ```
    /// let runner = kyanite_app::runner::HeadlessRunner::frames(5);
    /// # let _ = runner;
    /// ```
    pub fn frames(count: u64) -> Self {
        Self { max_frames: Some(count), target_frame_duration: None }
    }

    /// Runs until a system requests an exit, as fast as possible.
    ///
    /// ```
    /// let runner = kyanite_app::runner::HeadlessRunner::until_exit();
    /// # let _ = runner;
    /// ```
    pub fn until_exit() -> Self {
        Self { max_frames: None, target_frame_duration: None }
    }

    /// Paces frames to `hz` per second (sleeping between frames), e.g. a dedicated server tick.
    ///
    /// ```
    /// let runner = kyanite_app::runner::HeadlessRunner::until_exit().paced_hz(30);
    /// # let _ = runner;
    /// ```
    pub fn paced_hz(mut self, hz: u32) -> Self {
        self.target_frame_duration = Some(Duration::from_secs_f64(1.0 / f64::from(hz.max(1))));
        self
    }
}

impl Runner for HeadlessRunner {
    fn run(self: Box<Self>, mut app: App) -> AppExit {
        let mut frame = 0u64;
        loop {
            if self.max_frames.is_some_and(|max| frame >= max) {
                return AppExit::Success;
            }
            let started = Instant::now();
            app.update();
            frame += 1;
            if let Some(exit) = app.requested_exit() {
                return exit;
            }
            if let Some(target) = self.target_frame_duration {
                let spent = started.elapsed();
                if spent < target {
                    std::thread::sleep(target - spent);
                }
            }
        }
    }
}
