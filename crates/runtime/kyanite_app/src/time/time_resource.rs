//! The `Time` resource.

use kyanite_ecs::bevy_ecs;
use kyanite_ecs::prelude::Resource;

/// Frame timing, the **only** way gameplay reads time.
///
/// `delta_seconds()` is always the right value for the schedule being run: inside
/// [`crate::FixedUpdate`] it is the fixed step (1/60 s by default), elsewhere the duration of the
/// rendered frame. Multiply speeds by it.
///
/// ```
/// use kyanite_app::prelude::*;
///
/// #[derive(Component)]
/// struct Spinner { degrees_per_second: f32, angle: f32 }
///
/// fn spin(time: Res<Time>, mut spinners: Query<&mut Spinner>) {
///     for mut spinner in &mut spinners {
///         spinner.angle += spinner.degrees_per_second * time.delta_seconds();
///     }
/// }
/// # let mut app = App::new();
/// # app.add_systems(FixedUpdate, spin);
/// ```
#[derive(Resource, Clone, Debug, Default)]
pub struct Time {
    delta_seconds: f32,
    elapsed_seconds: f64,
    frame_index: u64,
    fixed_step_index: u64,
}

impl Time {
    /// Duration of the current step in seconds (fixed step inside `FixedUpdate`).
    ///
    /// ```
    /// assert_eq!(kyanite_app::Time::default().delta_seconds(), 0.0);
    /// ```
    pub fn delta_seconds(&self) -> f32 {
        self.delta_seconds
    }

    /// Seconds of game time since the app started.
    ///
    /// ```
    /// assert_eq!(kyanite_app::Time::default().elapsed_seconds(), 0.0);
    /// ```
    pub fn elapsed_seconds(&self) -> f64 {
        self.elapsed_seconds
    }

    /// Index of the current rendered frame, starting at 1 for the first frame.
    ///
    /// ```
    /// assert_eq!(kyanite_app::Time::default().frame_index(), 0);
    /// ```
    pub fn frame_index(&self) -> u64 {
        self.frame_index
    }

    /// Number of fixed steps run since the app started.
    ///
    /// ```
    /// assert_eq!(kyanite_app::Time::default().fixed_step_index(), 0);
    /// ```
    pub fn fixed_step_index(&self) -> u64 {
        self.fixed_step_index
    }

    pub(crate) fn begin_frame(&mut self, frame_delta_seconds: f32, elapsed_seconds: f64, frame_index: u64) {
        self.delta_seconds = frame_delta_seconds;
        self.elapsed_seconds = elapsed_seconds;
        self.frame_index = frame_index;
    }

    pub(crate) fn begin_fixed_step(&mut self, step_seconds: f32) {
        self.delta_seconds = step_seconds;
        self.fixed_step_index += 1;
    }
}
