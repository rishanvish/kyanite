//! `Transform`: an entity's position, rotation and scale relative to its parent.

use kyanite_ecs::bevy_ecs;
use kyanite_ecs::prelude::Component;
use kyanite_math::{EulerRot, Mat3, Mat4, Quat, Vec3};

use super::GlobalTransform;

/// Position, rotation and scale of an entity **relative to its parent** (or to the world for a root).
///
/// The world-space result is computed every frame into [`GlobalTransform`] (inserted automatically).
/// Conventions: Y up, -Z forward, meters.
///
/// In scene files a `Transform` is written with Euler angles in degrees (XYZ order); every key is
/// optional: `{"position": [0.0, 1.0, 0.0], "rotation_degrees": [0.0, 90.0, 0.0], "scale": [1.0, 1.0, 1.0]}`.
///
/// ```
/// use kyanite_math::Vec3;
/// use kyanite_scene::prelude::*;
///
/// let transform = Transform::from_position(Vec3::new(0.0, 1.0, -5.0)).with_uniform_scale(2.0);
/// assert_eq!(transform.position, Vec3::new(0.0, 1.0, -5.0));
/// assert_eq!(transform.scale, Vec3::splat(2.0));
/// assert_eq!(Transform::default(), Transform::IDENTITY);
/// ```
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[require(GlobalTransform)]
pub struct Transform {
    /// Position in meters, relative to the parent.
    pub position: Vec3,
    /// Rotation relative to the parent.
    pub rotation: Quat,
    /// Scale factor per axis (1 = unchanged).
    pub scale: Vec3,
}

impl Transform {
    /// No translation, no rotation, scale 1.
    ///
    /// ```
    /// use kyanite_scene::prelude::*;
    /// assert_eq!(Transform::IDENTITY.scale, kyanite_math::Vec3::ONE);
    /// ```
    pub const IDENTITY: Self = Self { position: Vec3::ZERO, rotation: Quat::IDENTITY, scale: Vec3::ONE };

    /// A transform at `position`, without rotation, scale 1.
    ///
    /// ```
    /// use kyanite_math::Vec3;
    /// use kyanite_scene::prelude::*;
    /// assert_eq!(Transform::from_position(Vec3::X).position, Vec3::X);
    /// ```
    pub const fn from_position(position: Vec3) -> Self {
        Self { position, rotation: Quat::IDENTITY, scale: Vec3::ONE }
    }

    /// Replaces the rotation with Euler angles in degrees, applied in X, Y, Z order.
    ///
    /// ```
    /// use kyanite_math::Vec3;
    /// use kyanite_scene::prelude::*;
    /// let turned = Transform::IDENTITY.with_rotation_degrees(Vec3::new(0.0, 90.0, 0.0));
    /// assert!((turned.forward() - Vec3::NEG_X).length() < 1e-5);
    /// ```
    pub fn with_rotation_degrees(mut self, degrees: Vec3) -> Self {
        self.rotation = rotation_from_degrees(degrees);
        self
    }

    /// Replaces the scale.
    ///
    /// ```
    /// use kyanite_math::Vec3;
    /// use kyanite_scene::prelude::*;
    /// let wide = Transform::IDENTITY.with_scale(Vec3::new(2.0, 1.0, 1.0));
    /// assert_eq!(wide.scale.x, 2.0);
    /// ```
    pub fn with_scale(mut self, scale: Vec3) -> Self {
        self.scale = scale;
        self
    }

    /// Replaces the scale with the same factor on every axis.
    ///
    /// ```
    /// use kyanite_scene::prelude::*;
    /// assert_eq!(Transform::IDENTITY.with_uniform_scale(3.0).scale, kyanite_math::Vec3::splat(3.0));
    /// ```
    pub fn with_uniform_scale(mut self, factor: f32) -> Self {
        self.scale = Vec3::splat(factor);
        self
    }

    /// Rotates this transform so that [`Transform::forward`] points at `target`, keeping `up` as
    /// close to the local up axis as possible. Position and scale are kept. If `target` equals the
    /// position, or `up` is parallel to the direction, the rotation is left unchanged.
    ///
    /// ```
    /// use kyanite_math::Vec3;
    /// use kyanite_scene::prelude::*;
    /// let camera = Transform::from_position(Vec3::new(0.0, 0.0, 5.0)).looking_at(Vec3::ZERO, Vec3::Y);
    /// assert!((camera.forward() - Vec3::NEG_Z).length() < 1e-5);
    /// ```
    pub fn looking_at(mut self, target: Vec3, up: Vec3) -> Self {
        let Some(forward) = (target - self.position).try_normalize() else { return self };
        let Some(right) = forward.cross(up).try_normalize() else { return self };
        let true_up = right.cross(forward);
        self.rotation = Quat::from_mat3(&Mat3::from_cols(right, true_up, -forward));
        self
    }

    /// The direction this transform faces (local -Z), relative to the parent.
    ///
    /// ```
    /// use kyanite_scene::prelude::*;
    /// assert_eq!(Transform::IDENTITY.forward(), kyanite_math::Vec3::NEG_Z);
    /// ```
    pub fn forward(&self) -> Vec3 {
        self.rotation * Vec3::NEG_Z
    }

    /// The local +X axis, relative to the parent.
    ///
    /// ```
    /// use kyanite_scene::prelude::*;
    /// assert_eq!(Transform::IDENTITY.right(), kyanite_math::Vec3::X);
    /// ```
    pub fn right(&self) -> Vec3 {
        self.rotation * Vec3::X
    }

    /// The local +Y axis, relative to the parent.
    ///
    /// ```
    /// use kyanite_scene::prelude::*;
    /// assert_eq!(Transform::IDENTITY.up(), kyanite_math::Vec3::Y);
    /// ```
    pub fn up(&self) -> Vec3 {
        self.rotation * Vec3::Y
    }

    /// The matrix scale, then rotation, then translation.
    ///
    /// ```
    /// use kyanite_math::{Mat4, Vec3};
    /// use kyanite_scene::prelude::*;
    /// let matrix = Transform::from_position(Vec3::X).to_matrix();
    /// assert_eq!(matrix, Mat4::from_translation(Vec3::X));
    /// ```
    pub fn to_matrix(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(self.scale, self.rotation, self.position)
    }

    /// The rotation as Euler angles in degrees (XYZ order), rounded to 0.001° for clean files.
    ///
    /// ```
    /// use kyanite_math::Vec3;
    /// use kyanite_scene::prelude::*;
    /// let degrees = Vec3::new(10.0, 20.0, 30.0);
    /// assert_eq!(Transform::IDENTITY.with_rotation_degrees(degrees).rotation_degrees(), degrees);
    /// ```
    pub fn rotation_degrees(&self) -> Vec3 {
        let (x, y, z) = self.rotation.to_euler(EulerRot::XYZ);
        Vec3::new(rounded_degrees(x), rounded_degrees(y), rounded_degrees(z))
    }
}

impl Default for Transform {
    fn default() -> Self {
        Self::IDENTITY
    }
}

pub(crate) fn rotation_from_degrees(degrees: Vec3) -> Quat {
    Quat::from_euler(EulerRot::XYZ, degrees.x.to_radians(), degrees.y.to_radians(), degrees.z.to_radians())
}

fn rounded_degrees(radians: f32) -> f32 {
    // `+ 0.0` turns `-0.0` into `0.0`.
    (radians.to_degrees() * 1000.0).round() / 1000.0 + 0.0
}
