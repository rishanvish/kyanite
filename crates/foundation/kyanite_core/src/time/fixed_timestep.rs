//! Fixed-step accumulator.

use std::time::Duration;

/// Converts variable frame durations into a whole number of fixed simulation steps.
///
/// Gameplay and physics always advance by exactly [`FixedTimestep::step`], which makes
/// simulations reproducible. If a frame is very long, at most `max_steps_per_frame` steps run
/// and the rest of the time is dropped, so a slow frame can never snowball.
///
/// ```
/// use std::time::Duration;
/// use kyanite_core::FixedTimestep;
///
/// let mut timestep = FixedTimestep::from_hz(60);
/// // One 50 ms frame at 60 Hz = 3 steps (16.67 ms each), 0 ms of leftover after rounding.
/// assert_eq!(timestep.advance(Duration::from_millis(50)), 3);
/// ```
#[derive(Clone, Debug)]
pub struct FixedTimestep {
    step: Duration,
    accumulator: Duration,
    max_steps_per_frame: u32,
}

impl FixedTimestep {
    /// Default cap of steps run in a single frame.
    pub const DEFAULT_MAX_STEPS_PER_FRAME: u32 = 8;

    /// Creates a timestep running `hz` steps per second (clamped to 1..=1000).
    ///
    /// ```
    /// let timestep = kyanite_core::FixedTimestep::from_hz(50);
    /// assert_eq!(timestep.step().as_millis(), 20);
    /// ```
    pub fn from_hz(hz: u32) -> Self {
        let hz = hz.clamp(1, 1000);
        Self {
            step: Duration::from_nanos(1_000_000_000 / u64::from(hz)),
            accumulator: Duration::ZERO,
            max_steps_per_frame: Self::DEFAULT_MAX_STEPS_PER_FRAME,
        }
    }

    /// Changes the maximum number of steps run per frame (at least 1).
    ///
    /// ```
    /// use std::time::Duration;
    /// let mut timestep = kyanite_core::FixedTimestep::from_hz(60).with_max_steps_per_frame(2);
    /// assert_eq!(timestep.advance(Duration::from_secs(1)), 2);
    /// ```
    pub fn with_max_steps_per_frame(mut self, max_steps: u32) -> Self {
        self.max_steps_per_frame = max_steps.max(1);
        self
    }

    /// Duration of one simulation step.
    ///
    /// ```
    /// assert_eq!(kyanite_core::FixedTimestep::from_hz(100).step().as_millis(), 10);
    /// ```
    pub fn step(&self) -> Duration {
        self.step
    }

    /// Duration of one simulation step in seconds, the value gameplay code multiplies speeds by.
    ///
    /// ```
    /// assert_eq!(kyanite_core::FixedTimestep::from_hz(50).step_seconds(), 0.02);
    /// ```
    pub fn step_seconds(&self) -> f32 {
        self.step.as_secs_f32()
    }

    /// Adds a frame's duration and returns how many fixed steps must run now.
    ///
    /// ```
    /// use std::time::Duration;
    /// let mut timestep = kyanite_core::FixedTimestep::from_hz(100);
    /// assert_eq!(timestep.advance(Duration::from_millis(5)), 0);
    /// assert_eq!(timestep.advance(Duration::from_millis(5)), 1);
    /// ```
    pub fn advance(&mut self, frame_duration: Duration) -> u32 {
        self.accumulator += frame_duration;
        let mut steps = 0;
        while self.accumulator >= self.step && steps < self.max_steps_per_frame {
            self.accumulator -= self.step;
            steps += 1;
        }
        if steps == self.max_steps_per_frame && self.accumulator >= self.step {
            // Drop the backlog instead of spiralling: the simulation slows down, it never freezes.
            self.accumulator = Duration::ZERO;
        }
        steps
    }

    /// Fraction (0..1) of a step left in the accumulator, used to interpolate rendering.
    ///
    /// ```
    /// use std::time::Duration;
    /// let mut timestep = kyanite_core::FixedTimestep::from_hz(100);
    /// timestep.advance(Duration::from_millis(15));
    /// assert!((timestep.interpolation_alpha() - 0.5).abs() < 1e-4);
    /// ```
    pub fn interpolation_alpha(&self) -> f32 {
        self.accumulator.as_secs_f32() / self.step.as_secs_f32()
    }
}

impl Default for FixedTimestep {
    /// 60 steps per second.
    fn default() -> Self {
        Self::from_hz(60)
    }
}
