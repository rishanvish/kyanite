//! Time as seen by systems.
//!
//! - `time_resource.rs`: [`Time`], the single resource gameplay reads (`time.delta_seconds()`).

mod time_resource;

pub use time_resource::Time;
