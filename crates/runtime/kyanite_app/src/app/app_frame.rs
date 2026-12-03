//! Running frames.

use kyanite_ecs::engine::ScheduleLabel;

use super::App;
use crate::runner::{HeadlessRunner, Runner};
use crate::{AppExit, ExitRequest, FixedUpdate, Last, PostUpdate, PreUpdate, Render, Startup, Time, Update};

impl App {
    /// Runs exactly one frame: `Startup` (first frame only), `PreUpdate`, `FixedUpdate` 0..n times,
    /// `Update`, `PostUpdate`, `Render`, `Last`.
    ///
    /// ```
    /// let mut app = kyanite_app::App::new();
    /// app.update();
    /// ```
    pub fn update(&mut self) {
        if !self.startup_done {
            self.startup_done = true;
            self.run_schedule(Startup);
        }
        let frame_delta = self.clock.tick();
        let elapsed = self.clock.elapsed().as_secs_f64();
        let frame_index = self.clock.frame_index();
        let frame_delta_seconds = frame_delta.as_secs_f32();
        self.world.resource_mut::<Time>().begin_frame(frame_delta_seconds, elapsed, frame_index);
        self.run_schedule(PreUpdate);

        let steps = self.fixed_timestep.advance(frame_delta);
        let step_seconds = self.fixed_timestep.step_seconds();
        for _ in 0..steps {
            self.world.resource_mut::<Time>().begin_fixed_step(step_seconds);
            self.run_schedule(FixedUpdate);
        }
        self.world.resource_mut::<Time>().begin_frame(frame_delta_seconds, elapsed, frame_index);

        self.run_schedule(Update);
        self.run_schedule(PostUpdate);
        self.run_schedule(Render);
        self.run_schedule(Last);
        self.world.clear_trackers();
    }

    /// The exit requested by a system during the last frame, if any.
    ///
    /// ```
    /// let app = kyanite_app::App::new();
    /// assert_eq!(app.requested_exit(), None);
    /// ```
    pub fn requested_exit(&self) -> Option<AppExit> {
        self.world.resource::<ExitRequest>().requested().cloned()
    }

    /// Sets how frames are driven. Window and XR plugins install their runner; without one,
    /// [`App::run`] uses a [`HeadlessRunner`] that runs until an exit is requested.
    ///
    /// ```
    /// use kyanite_app::{App, runner::HeadlessRunner};
    /// let mut app = App::new();
    /// app.set_runner(HeadlessRunner::frames(3));
    /// assert!(app.run().is_success());
    /// ```
    pub fn set_runner(&mut self, runner: impl Runner) -> &mut Self {
        self.runner = Some(Box::new(runner));
        self
    }

    /// Runs the app with its runner until it exits.
    ///
    /// ```
    /// use kyanite_app::prelude::*;
    /// fn stop(mut exit: ResMut<ExitRequest>) { exit.request_exit(); }
    /// let mut app = App::new();
    /// app.add_systems(Update, stop);
    /// assert_eq!(app.run(), AppExit::Success);
    /// ```
    pub fn run(mut self) -> AppExit {
        let runner = self.runner.take().unwrap_or_else(|| Box::new(HeadlessRunner::until_exit()));
        runner.run(self)
    }

    fn run_schedule(&mut self, label: impl ScheduleLabel) {
        self.world.run_schedule(label);
    }
}
