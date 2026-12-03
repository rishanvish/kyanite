//! Linear RGBA color.

/// A color in **linear** RGB space with alpha, each channel in 0..=1.
///
/// Colors picked in image editors are sRGB: build them with [`Color::from_srgb_u8`] or
/// [`Color::from_hex`], which convert to linear.
///
/// ```
/// use kyanite_math::Color;
/// let orange = Color::from_hex("#ff8000").unwrap();
/// assert_eq!(orange.r, 1.0);
/// assert!(orange.g > 0.2 && orange.g < 0.23); // sRGB 0.5 is ~0.216 linear
/// ```
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Color {
    /// Red, linear 0..=1.
    pub r: f32,
    /// Green, linear 0..=1.
    pub g: f32,
    /// Blue, linear 0..=1.
    pub b: f32,
    /// Alpha (opacity) 0..=1.
    #[serde(default = "one")]
    pub a: f32,
}

fn one() -> f32 {
    1.0
}

impl Color {
    /// Opaque white.
    pub const WHITE: Color = Color::rgb(1.0, 1.0, 1.0);
    /// Opaque black.
    pub const BLACK: Color = Color::rgb(0.0, 0.0, 0.0);
    /// Opaque red.
    pub const RED: Color = Color::rgb(1.0, 0.0, 0.0);
    /// Opaque green.
    pub const GREEN: Color = Color::rgb(0.0, 1.0, 0.0);
    /// Opaque blue.
    pub const BLUE: Color = Color::rgb(0.0, 0.0, 1.0);
    /// Fully transparent black.
    pub const TRANSPARENT: Color = Color { r: 0.0, g: 0.0, b: 0.0, a: 0.0 };

    /// Opaque color from linear channels.
    ///
    /// ```
    /// assert_eq!(kyanite_math::Color::rgb(1.0, 1.0, 1.0), kyanite_math::Color::WHITE);
    /// ```
    pub const fn rgb(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b, a: 1.0 }
    }

    /// Color from linear channels and alpha.
    ///
    /// ```
    /// assert_eq!(kyanite_math::Color::rgba(0.0, 0.0, 0.0, 0.0), kyanite_math::Color::TRANSPARENT);
    /// ```
    pub const fn rgba(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    /// Opaque color from 8-bit **sRGB** channels (as shown in image editors).
    ///
    /// ```
    /// assert_eq!(kyanite_math::Color::from_srgb_u8(255, 255, 255), kyanite_math::Color::WHITE);
    /// ```
    pub fn from_srgb_u8(r: u8, g: u8, b: u8) -> Self {
        Self::rgb(srgb_to_linear(r), srgb_to_linear(g), srgb_to_linear(b))
    }

    /// Parses `#rrggbb` or `#rrggbbaa` (sRGB). Returns `None` if the text is not a hex color.
    ///
    /// ```
    /// use kyanite_math::Color;
    /// assert_eq!(Color::from_hex("#000000ff"), Some(Color::BLACK));
    /// assert_eq!(Color::from_hex("red"), None);
    /// ```
    pub fn from_hex(text: &str) -> Option<Self> {
        let hex = text.strip_prefix('#').unwrap_or(text);
        if !(hex.len() == 6 || hex.len() == 8) || !hex.is_ascii() {
            return None;
        }
        let channel = |index: usize| u8::from_str_radix(&hex[index..index + 2], 16).ok();
        let mut color = Self::from_srgb_u8(channel(0)?, channel(2)?, channel(4)?);
        if hex.len() == 8 {
            color.a = f32::from(channel(6)?) / 255.0;
        }
        Some(color)
    }

    /// Returns the channels as `[r, g, b, a]`, the layout GPU buffers expect.
    ///
    /// ```
    /// assert_eq!(kyanite_math::Color::RED.to_array(), [1.0, 0.0, 0.0, 1.0]);
    /// ```
    pub fn to_array(self) -> [f32; 4] {
        [self.r, self.g, self.b, self.a]
    }
}

impl Default for Color {
    /// Opaque white.
    fn default() -> Self {
        Self::WHITE
    }
}

fn srgb_to_linear(value: u8) -> f32 {
    let normalized = f32::from(value) / 255.0;
    if normalized <= 0.04045 { normalized / 12.92 } else { ((normalized + 0.055) / 1.055).powf(2.4) }
}
