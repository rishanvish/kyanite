//! # kyanite_math
//!
//! Math types used everywhere in Kyanite.
//!
//! - Vectors, quaternions and matrices are [`glam`] types, re-exported as-is (`Vec3`, `Quat`, `Mat4`...).
//! - `units/`: [`Degrees`] and [`Radians`], so an angle's unit is always explicit.
//! - `color.rs`: [`Color`], a linear RGBA color with sRGB constructors.
//! - `shapes/`: [`Aabb`], an axis-aligned bounding box.
//!
//! Conventions: right-handed, **Y up**, **-Z forward**, distances in **meters**, time in **seconds**.
//!
//! ```
//! use kyanite_math::{Vec3, Quat, Degrees};
//! let rotation = Quat::from_rotation_y(Degrees(90.0).to_radians().0);
//! let forward = rotation * Vec3::NEG_Z;
//! assert!((forward - Vec3::NEG_X).length() < 1e-5);
//! ```

mod color;
pub mod shapes;
pub mod units;

pub use color::Color;
pub use glam::{Affine3A, EulerRot, IVec2, IVec3, Mat3, Mat4, Quat, UVec2, UVec3, Vec2, Vec3, Vec3A, Vec4};
pub use shapes::Aabb;
pub use units::{Degrees, Radians};

/// Direct access to the full `glam` crate for advanced uses.
pub use glam;
