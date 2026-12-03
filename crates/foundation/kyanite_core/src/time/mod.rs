//! Time keeping for the main loop.
//!
//! - `frame_clock.rs`: [`FrameClock`], per-frame delta and elapsed time, real or deterministic.
//! - `fixed_timestep.rs`: [`FixedTimestep`], the accumulator that turns variable frame times
//!   into a whole number of fixed simulation steps (deterministic gameplay and physics).

mod fixed_timestep;
mod frame_clock;

pub use fixed_timestep::FixedTimestep;
pub use frame_clock::{ClockMode, FrameClock};
