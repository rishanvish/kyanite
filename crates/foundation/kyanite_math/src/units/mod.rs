//! Explicit unit newtypes. Angles are the main source of unit bugs, so they are typed.
//!
//! - `angle.rs`: [`Degrees`] and [`Radians`].

mod angle;

pub use angle::{Degrees, Radians};
