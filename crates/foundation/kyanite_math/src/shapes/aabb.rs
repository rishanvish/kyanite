//! Axis-aligned bounding box.

use glam::{Mat4, Vec3};

/// An axis-aligned bounding box given by its minimum and maximum corners.
///
/// ```
/// use kyanite_math::{Aabb, Vec3};
/// let unit = Aabb::from_center_half_extents(Vec3::ZERO, Vec3::splat(0.5));
/// assert!(unit.contains_point(Vec3::new(0.4, -0.4, 0.0)));
/// assert!(!unit.contains_point(Vec3::new(0.6, 0.0, 0.0)));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Aabb {
    /// Minimum corner.
    pub min: Vec3,
    /// Maximum corner.
    pub max: Vec3,
}

impl Aabb {
    /// Box from its center and half sizes along each axis.
    ///
    /// ```
    /// use kyanite_math::{Aabb, Vec3};
    /// let aabb = Aabb::from_center_half_extents(Vec3::ONE, Vec3::ONE);
    /// assert_eq!(aabb.min, Vec3::ZERO);
    /// ```
    pub fn from_center_half_extents(center: Vec3, half_extents: Vec3) -> Self {
        Self { min: center - half_extents, max: center + half_extents }
    }

    /// Smallest box containing all points; `None` for an empty slice.
    ///
    /// ```
    /// use kyanite_math::{Aabb, Vec3};
    /// let aabb = Aabb::from_points(&[Vec3::ZERO, Vec3::new(1.0, 2.0, 3.0)]).unwrap();
    /// assert_eq!(aabb.max, Vec3::new(1.0, 2.0, 3.0));
    /// ```
    pub fn from_points(points: &[Vec3]) -> Option<Self> {
        let first = *points.first()?;
        let (min, max) =
            points.iter().fold((first, first), |(min, max), point| (min.min(*point), max.max(*point)));
        Some(Self { min, max })
    }

    /// Center point.
    ///
    /// ```
    /// use kyanite_math::{Aabb, Vec3};
    /// assert_eq!(Aabb { min: Vec3::ZERO, max: Vec3::splat(2.0) }.center(), Vec3::ONE);
    /// ```
    pub fn center(&self) -> Vec3 {
        (self.min + self.max) * 0.5
    }

    /// Half sizes along each axis.
    ///
    /// ```
    /// use kyanite_math::{Aabb, Vec3};
    /// assert_eq!(Aabb { min: Vec3::ZERO, max: Vec3::splat(2.0) }.half_extents(), Vec3::ONE);
    /// ```
    pub fn half_extents(&self) -> Vec3 {
        (self.max - self.min) * 0.5
    }

    /// Whether the point is inside or on the boundary.
    ///
    /// ```
    /// use kyanite_math::{Aabb, Vec3};
    /// assert!(Aabb { min: Vec3::ZERO, max: Vec3::ONE }.contains_point(Vec3::ONE));
    /// ```
    pub fn contains_point(&self, point: Vec3) -> bool {
        point.cmpge(self.min).all() && point.cmple(self.max).all()
    }

    /// Whether two boxes overlap (touching counts).
    ///
    /// ```
    /// use kyanite_math::{Aabb, Vec3};
    /// let a = Aabb { min: Vec3::ZERO, max: Vec3::ONE };
    /// let b = Aabb { min: Vec3::splat(0.5), max: Vec3::splat(2.0) };
    /// assert!(a.intersects(&b));
    /// ```
    pub fn intersects(&self, other: &Aabb) -> bool {
        self.min.cmple(other.max).all() && self.max.cmpge(other.min).all()
    }

    /// The box enclosing this box after an affine transform.
    ///
    /// ```
    /// use kyanite_math::{Aabb, Mat4, Vec3};
    /// let moved = Aabb { min: Vec3::ZERO, max: Vec3::ONE }.transformed(&Mat4::from_translation(Vec3::X));
    /// assert_eq!(moved.min, Vec3::X);
    /// ```
    pub fn transformed(&self, matrix: &Mat4) -> Aabb {
        let center = matrix.transform_point3(self.center());
        let half = self.half_extents();
        let abs_x = matrix.x_axis.truncate().abs() * half.x;
        let abs_y = matrix.y_axis.truncate().abs() * half.y;
        let abs_z = matrix.z_axis.truncate().abs() * half.z;
        Aabb::from_center_half_extents(center, abs_x + abs_y + abs_z)
    }
}
