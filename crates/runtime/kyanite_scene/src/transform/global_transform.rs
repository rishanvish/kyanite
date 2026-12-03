//! `GlobalTransform`: the computed world-space transform of an entity.

use kyanite_ecs::bevy_ecs;
use kyanite_ecs::prelude::Component;
use kyanite_math::{Affine3A, Mat4, Vec3};

/// World-space transform of an entity, computed from its [`crate::prelude::Transform`] and its
/// parents' during `PostUpdate` by [`crate::TransformPropagationPlugin`].
///
/// Read it (rendering, audio, physics); never write it: write `Transform` instead. It is inserted
/// automatically with `Transform` and is not saved in scene files.
///
/// ```
/// use kyanite_math::Vec3;
/// use kyanite_scene::prelude::*;
///
/// let global = GlobalTransform::from(Transform::from_position(Vec3::new(1.0, 2.0, 3.0)));
/// assert_eq!(global.position(), Vec3::new(1.0, 2.0, 3.0));
/// assert_eq!(GlobalTransform::default(), GlobalTransform::IDENTITY);
/// ```
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct GlobalTransform(Affine3A);

impl GlobalTransform {
    /// The world origin, without rotation or scale.
    ///
    /// ```
    /// use kyanite_scene::prelude::*;
    /// assert_eq!(GlobalTransform::IDENTITY.position(), kyanite_math::Vec3::ZERO);
    /// ```
    pub const IDENTITY: Self = Self(Affine3A::IDENTITY);

    /// Wraps an affine transform.
    ///
    /// ```
    /// use kyanite_math::{Affine3A, Vec3};
    /// use kyanite_scene::prelude::*;
    /// let global = GlobalTransform::from_affine(Affine3A::from_translation(Vec3::Y));
    /// assert_eq!(global.position(), Vec3::Y);
    /// ```
    pub const fn from_affine(affine: Affine3A) -> Self {
        Self(affine)
    }

    /// The underlying affine transform.
    ///
    /// ```
    /// use kyanite_math::Affine3A;
    /// use kyanite_scene::prelude::*;
    /// assert_eq!(GlobalTransform::IDENTITY.affine(), Affine3A::IDENTITY);
    /// ```
    pub fn affine(&self) -> Affine3A {
        self.0
    }

    /// World-space position.
    ///
    /// ```
    /// use kyanite_scene::prelude::*;
    /// assert_eq!(GlobalTransform::IDENTITY.position(), kyanite_math::Vec3::ZERO);
    /// ```
    pub fn position(&self) -> Vec3 {
        Vec3::from(self.0.translation)
    }

    /// The world matrix (e.g. a model matrix for rendering).
    ///
    /// ```
    /// use kyanite_scene::prelude::*;
    /// assert_eq!(GlobalTransform::IDENTITY.to_matrix(), kyanite_math::Mat4::IDENTITY);
    /// ```
    pub fn to_matrix(&self) -> Mat4 {
        Mat4::from(self.0)
    }

    /// The world-space direction the entity faces (its -Z axis), normalized.
    ///
    /// ```
    /// use kyanite_scene::prelude::*;
    /// assert_eq!(GlobalTransform::IDENTITY.forward(), kyanite_math::Vec3::NEG_Z);
    /// ```
    pub fn forward(&self) -> Vec3 {
        Vec3::from(self.0.matrix3 * kyanite_math::Vec3A::NEG_Z).normalize_or_zero()
    }

    /// Combines this (parent) transform with a child's local transform.
    ///
    /// ```
    /// use kyanite_math::Vec3;
    /// use kyanite_scene::prelude::*;
    /// let parent = GlobalTransform::from(Transform::from_position(Vec3::X));
    /// let child = parent.mul_transform(&Transform::from_position(Vec3::Y));
    /// assert_eq!(child.position(), Vec3::new(1.0, 1.0, 0.0));
    /// ```
    pub fn mul_transform(&self, local: &super::Transform) -> Self {
        Self(self.0 * affine_of(local))
    }
}

impl Default for GlobalTransform {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl From<super::Transform> for GlobalTransform {
    fn from(transform: super::Transform) -> Self {
        Self(affine_of(&transform))
    }
}

fn affine_of(transform: &super::Transform) -> Affine3A {
    Affine3A::from_scale_rotation_translation(transform.scale, transform.rotation, transform.position)
}
