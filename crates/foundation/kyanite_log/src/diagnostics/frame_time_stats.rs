//! Rolling frame-time statistics.

use std::time::Duration;

const CAPACITY: usize = 240;

/// Keeps the last 240 frame durations in a fixed array (no allocation per frame) and summarizes them.
///
/// ```
/// use std::time::Duration;
/// use kyanite_log::FrameTimeStats;
///
/// let mut stats = FrameTimeStats::new();
/// for _ in 0..10 { stats.record(Duration::from_millis(10)); }
/// let summary = stats.summary();
/// assert_eq!(summary.frames, 10);
/// assert!((summary.mean_ms - 10.0).abs() < 1e-3);
/// ```
#[derive(Clone, Debug)]
pub struct FrameTimeStats {
    samples_ms: [f32; CAPACITY],
    next: usize,
    len: usize,
    total_frames: u64,
}

/// Summary of recent frame times, serializable for headless reports.
///
/// ```
/// let summary = kyanite_log::FrameTimeStats::new().summary();
/// assert_eq!(summary.frames, 0);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize)]
pub struct FrameTimeSummary {
    /// Number of frames in the window.
    pub frames: usize,
    /// Mean frame time in milliseconds.
    pub mean_ms: f32,
    /// Shortest frame time in milliseconds.
    pub min_ms: f32,
    /// Longest frame time in milliseconds.
    pub max_ms: f32,
    /// 95th percentile frame time in milliseconds.
    pub p95_ms: f32,
}

impl FrameTimeStats {
    /// Creates empty statistics.
    ///
    /// ```
    /// assert_eq!(kyanite_log::FrameTimeStats::new().total_frames(), 0);
    /// ```
    pub fn new() -> Self {
        Self { samples_ms: [0.0; CAPACITY], next: 0, len: 0, total_frames: 0 }
    }

    /// Records one frame duration.
    ///
    /// ```
    /// let mut stats = kyanite_log::FrameTimeStats::new();
    /// stats.record(std::time::Duration::from_millis(16));
    /// assert_eq!(stats.total_frames(), 1);
    /// ```
    pub fn record(&mut self, frame: Duration) {
        self.samples_ms[self.next] = frame.as_secs_f32() * 1000.0;
        self.next = (self.next + 1) % CAPACITY;
        self.len = (self.len + 1).min(CAPACITY);
        self.total_frames += 1;
    }

    /// Number of frames recorded since creation.
    ///
    /// ```
    /// assert_eq!(kyanite_log::FrameTimeStats::default().total_frames(), 0);
    /// ```
    pub fn total_frames(&self) -> u64 {
        self.total_frames
    }

    /// Summarizes the recorded window. Sorting uses a stack copy: no heap allocation.
    ///
    /// ```
    /// use std::time::Duration;
    /// let mut stats = kyanite_log::FrameTimeStats::new();
    /// stats.record(Duration::from_millis(5));
    /// stats.record(Duration::from_millis(15));
    /// assert_eq!(stats.summary().max_ms, 15.0);
    /// ```
    pub fn summary(&self) -> FrameTimeSummary {
        if self.len == 0 {
            return FrameTimeSummary::default();
        }
        let mut sorted = self.samples_ms;
        let window = &mut sorted[..self.len];
        window.sort_by(f32::total_cmp);
        let sum: f32 = window.iter().sum();
        let p95_index = ((self.len as f32 * 0.95).ceil() as usize).clamp(1, self.len) - 1;
        FrameTimeSummary {
            frames: self.len,
            mean_ms: sum / self.len as f32,
            min_ms: window[0],
            max_ms: window[self.len - 1],
            p95_ms: window[p95_index],
        }
    }
}

impl Default for FrameTimeStats {
    fn default() -> Self {
        Self::new()
    }
}
