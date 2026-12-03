//! Angle units.

/// An angle in degrees. Scene files and the editor use degrees.
///
/// ```
/// use kyanite_math::Degrees;
/// assert!((Degrees(180.0).to_radians().0 - std::f32::consts::PI).abs() < 1e-6);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct Degrees(pub f32);

/// An angle in radians. Math functions (`Quat::from_rotation_y`...) take radians.
///
/// ```
/// use kyanite_math::Radians;
/// assert!((Radians(std::f32::consts::PI).to_degrees().0 - 180.0).abs() < 1e-4);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct Radians(pub f32);

impl Degrees {
    /// Converts to radians.
    ///
    /// ```
    /// assert_eq!(kyanite_math::Degrees(0.0).to_radians().0, 0.0);
    /// ```
    pub fn to_radians(self) -> Radians {
        Radians(self.0.to_radians())
    }
}

impl Radians {
    /// Converts to degrees.
    ///
    /// ```
    /// assert_eq!(kyanite_math::Radians(0.0).to_degrees().0, 0.0);
    /// ```
    pub fn to_degrees(self) -> Degrees {
        Degrees(self.0.to_degrees())
    }
}

impl From<Degrees> for Radians {
    fn from(degrees: Degrees) -> Self {
        degrees.to_radians()
    }
}

impl From<Radians> for Degrees {
    fn from(radians: Radians) -> Self {
        radians.to_degrees()
    }
}
