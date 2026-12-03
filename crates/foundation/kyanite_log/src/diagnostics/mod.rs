//! Lightweight runtime diagnostics.
//!
//! - `frame_time_stats.rs`: [`FrameTimeStats`], a fixed-size ring of frame durations.

mod frame_time_stats;

pub use frame_time_stats::{FrameTimeStats, FrameTimeSummary};
