//! `MouseButton`.

use serde::{Deserialize, Serialize};

/// A mouse button.
///
/// ```
/// use kyanite_input::prelude::*;
/// assert_eq!(MouseButton::ALL.len(), 5);
/// assert_eq!(MouseButton::Right.index(), 1);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[repr(u8)]
pub enum MouseButton {
    /// Primary button.
    Left,
    /// Secondary button.
    Right,
    /// Wheel button.
    Middle,
    /// Side "back" button.
    Back,
    /// Side "forward" button.
    Forward,
}

impl MouseButton {
    /// Every button, in index order.
    ///
    /// ```
    /// assert_eq!(kyanite_input::MouseButton::ALL[0], kyanite_input::MouseButton::Left);
    /// ```
    pub const ALL: [MouseButton; 5] =
        [MouseButton::Left, MouseButton::Right, MouseButton::Middle, MouseButton::Back, MouseButton::Forward];

    /// Dense index of the button (`0..5`).
    ///
    /// ```
    /// assert_eq!(kyanite_input::MouseButton::Forward.index(), 4);
    /// ```
    pub const fn index(self) -> usize {
        self as usize
    }
}
