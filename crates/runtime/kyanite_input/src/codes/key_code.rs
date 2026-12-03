//! `KeyCode`: physical keyboard keys, independent of the windowing library.

use serde::{Deserialize, Serialize};

/// A physical key, named after its position on a US QWERTY keyboard (so `KeyCode::W` is the
/// "forward" key on every layout, including AZERTY where it is labelled `Z`).
///
/// ```
/// use kyanite_input::prelude::*;
/// let jump = KeyCode::Space;
/// assert_ne!(jump, KeyCode::Enter);
/// assert_eq!(KeyCode::ALL.len(), KeyCode::COUNT);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[repr(u8)]
#[allow(missing_docs)] // Variant names are the key names.
#[rustfmt::skip]
pub enum KeyCode {
    A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, Q, R, S, T, U, V, W, X, Y, Z,
    Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9,
    ArrowUp, ArrowDown, ArrowLeft, ArrowRight,
    Space, Enter, Escape, Tab, Backspace,
    ShiftLeft, ShiftRight, ControlLeft, ControlRight, AltLeft, AltRight,
    F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12,
    Minus, Equal, BracketLeft, BracketRight, Backslash, Semicolon, Quote, Comma, Period, Slash, Backquote,
    Delete, Insert, Home, End, PageUp, PageDown, CapsLock,
}

impl KeyCode {
    /// Every key, in declaration order.
    ///
    /// ```
    /// assert_eq!(kyanite_input::KeyCode::ALL[0], kyanite_input::KeyCode::A);
    /// ```
    #[rustfmt::skip]
    pub const ALL: [KeyCode; 81] = {
        use KeyCode::*;
        [
            A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, Q, R, S, T, U, V, W, X, Y, Z,
            Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9,
            ArrowUp, ArrowDown, ArrowLeft, ArrowRight,
            Space, Enter, Escape, Tab, Backspace,
            ShiftLeft, ShiftRight, ControlLeft, ControlRight, AltLeft, AltRight,
            F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12,
            Minus, Equal, BracketLeft, BracketRight, Backslash, Semicolon, Quote, Comma, Period, Slash, Backquote,
            Delete, Insert, Home, End, PageUp, PageDown, CapsLock,
        ]
    };

    /// Number of keys.
    ///
    /// ```
    /// assert_eq!(kyanite_input::KeyCode::COUNT, 81);
    /// ```
    pub const COUNT: usize = Self::ALL.len();

    /// Dense index of the key (`0..COUNT`), used for bit sets.
    ///
    /// ```
    /// assert_eq!(kyanite_input::KeyCode::B.index(), 1);
    /// ```
    pub const fn index(self) -> usize {
        self as usize
    }
}

#[cfg(test)]
mod tests {
    use super::KeyCode;

    #[test]
    fn all_is_in_index_order() {
        for (position, key) in KeyCode::ALL.iter().enumerate() {
            assert_eq!(key.index(), position, "{key:?}");
        }
    }
}
