//! Per-frame clock.

use std::time::{Duration, Instant};

/// How a [`FrameClock`] measures time.
///
/// ```
/// use std::time::Duration;
/// use kyanite_core::time::ClockMode;
/// let mode = ClockMode::Deterministic { frame_duration: Duration::from_millis(16) };
/// assert_ne!(mode, ClockMode::RealTime);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClockMode {
    /// Uses the wall clock: normal play.
    RealTime,
    /// Every frame lasts exactly `frame_duration`: headless runs, tests, replays.
    Deterministic {
        /// Duration credited to each frame.
        frame_duration: Duration,
    },
}

/// Measures frame durations. In deterministic mode it ignores the wall clock entirely.
///
/// ```
/// use std::time::Duration;
/// use kyanite_core::FrameClock;
///
/// let mut clock = FrameClock::deterministic(Duration::from_millis(10));
/// clock.tick();
/// clock.tick();
/// assert_eq!(clock.frame_index(), 2);
/// assert_eq!(clock.elapsed(), Duration::from_millis(20));
/// ```
#[derive(Clone, Debug)]
pub struct FrameClock {
    mode: ClockMode,
    last_instant: Option<Instant>,
    delta: Duration,
    elapsed: Duration,
    frame_index: u64,
    max_delta: Duration,
}

impl FrameClock {
    /// Longest frame duration reported in real-time mode; longer pauses (debugger, window drag) are clamped.
    pub const DEFAULT_MAX_DELTA: Duration = Duration::from_millis(250);

    /// Creates a wall-clock based clock.
    ///
    /// ```
    /// let clock = kyanite_core::FrameClock::real_time();
    /// assert_eq!(clock.frame_index(), 0);
    /// ```
    pub fn real_time() -> Self {
        Self::with_mode(ClockMode::RealTime)
    }

    /// Creates a clock where every frame lasts exactly `frame_duration`.
    ///
    /// ```
    /// use std::time::Duration;
    /// let mut clock = kyanite_core::FrameClock::deterministic(Duration::from_millis(5));
    /// assert_eq!(clock.tick(), Duration::from_millis(5));
    /// ```
    pub fn deterministic(frame_duration: Duration) -> Self {
        Self::with_mode(ClockMode::Deterministic { frame_duration })
    }

    fn with_mode(mode: ClockMode) -> Self {
        Self {
            mode,
            last_instant: None,
            delta: Duration::ZERO,
            elapsed: Duration::ZERO,
            frame_index: 0,
            max_delta: Self::DEFAULT_MAX_DELTA,
        }
    }

    /// Starts a new frame and returns its duration.
    ///
    /// In real-time mode the first frame has a zero duration.
    ///
    /// ```
    /// let mut clock = kyanite_core::FrameClock::real_time();
    /// assert_eq!(clock.tick(), std::time::Duration::ZERO);
    /// ```
    pub fn tick(&mut self) -> Duration {
        self.delta = match self.mode {
            ClockMode::Deterministic { frame_duration } => frame_duration,
            ClockMode::RealTime => {
                let now = Instant::now();
                let delta = self.last_instant.map_or(Duration::ZERO, |last| now - last);
                self.last_instant = Some(now);
                delta.min(self.max_delta)
            }
        };
        self.elapsed += self.delta;
        self.frame_index += 1;
        self.delta
    }

    /// Duration of the current frame.
    ///
    /// ```
    /// use std::time::Duration;
    /// let mut clock = kyanite_core::FrameClock::deterministic(Duration::from_millis(8));
    /// clock.tick();
    /// assert_eq!(clock.delta(), Duration::from_millis(8));
    /// ```
    pub fn delta(&self) -> Duration {
        self.delta
    }

    /// Duration of the current frame in seconds.
    ///
    /// ```
    /// use std::time::Duration;
    /// let mut clock = kyanite_core::FrameClock::deterministic(Duration::from_millis(500));
    /// clock.tick();
    /// assert_eq!(clock.delta_seconds(), 0.5);
    /// ```
    pub fn delta_seconds(&self) -> f32 {
        self.delta.as_secs_f32()
    }

    /// Total time credited since the clock was created.
    ///
    /// ```
    /// assert_eq!(kyanite_core::FrameClock::real_time().elapsed(), std::time::Duration::ZERO);
    /// ```
    pub fn elapsed(&self) -> Duration {
        self.elapsed
    }

    /// Number of frames started so far.
    ///
    /// ```
    /// let mut clock = kyanite_core::FrameClock::real_time();
    /// clock.tick();
    /// assert_eq!(clock.frame_index(), 1);
    /// ```
    pub fn frame_index(&self) -> u64 {
        self.frame_index
    }

    /// The clock's mode.
    ///
    /// ```
    /// use kyanite_core::{FrameClock, time::ClockMode};
    /// assert_eq!(FrameClock::real_time().mode(), ClockMode::RealTime);
    /// ```
    pub fn mode(&self) -> ClockMode {
        self.mode
    }
}
