//! `GamepadButton`, `GamepadAxis` and `GamepadStick`, named after an Xbox-style layout.

use serde::{Deserialize, Serialize};

/// A gamepad button, by position (`South` is A on Xbox, Cross on PlayStation).
///
/// ```
/// use kyanite_input::prelude::*;
/// assert_eq!(GamepadButton::ALL.len(), GamepadButton::COUNT);
/// assert_eq!(GamepadButton::South.index(), 0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[repr(u8)]
pub enum GamepadButton {
    /// Bottom face button (Xbox A, PlayStation Cross).
    South,
    /// Right face button (Xbox B, PlayStation Circle).
    East,
    /// Left face button (Xbox X, PlayStation Square).
    West,
    /// Top face button (Xbox Y, PlayStation Triangle).
    North,
    /// Left bumper.
    LeftBumper,
    /// Right bumper.
    RightBumper,
    /// Left trigger, as a button (pressed past half travel).
    LeftTrigger,
    /// Right trigger, as a button (pressed past half travel).
    RightTrigger,
    /// Select / View / Share.
    Select,
    /// Start / Menu / Options.
    Start,
    /// Guide / Home / PS button.
    Mode,
    /// Pressing the left stick.
    LeftStick,
    /// Pressing the right stick.
    RightStick,
    /// D-pad up.
    DPadUp,
    /// D-pad down.
    DPadDown,
    /// D-pad left.
    DPadLeft,
    /// D-pad right.
    DPadRight,
}

impl GamepadButton {
    /// Every button, in index order.
    ///
    /// ```
    /// assert_eq!(kyanite_input::GamepadButton::ALL[1], kyanite_input::GamepadButton::East);
    /// ```
    pub const ALL: [GamepadButton; 17] = {
        use GamepadButton::*;
        [
            South,
            East,
            West,
            North,
            LeftBumper,
            RightBumper,
            LeftTrigger,
            RightTrigger,
            Select,
            Start,
            Mode,
            LeftStick,
            RightStick,
            DPadUp,
            DPadDown,
            DPadLeft,
            DPadRight,
        ]
    };

    /// Number of buttons.
    ///
    /// ```
    /// assert_eq!(kyanite_input::GamepadButton::COUNT, 17);
    /// ```
    pub const COUNT: usize = Self::ALL.len();

    /// Dense index of the button.
    ///
    /// ```
    /// assert_eq!(kyanite_input::GamepadButton::DPadRight.index(), 16);
    /// ```
    pub const fn index(self) -> usize {
        self as usize
    }
}

/// An analog gamepad axis. Sticks range from -1 to 1 (**Y up is positive**), triggers from 0 to 1.
///
/// ```
/// use kyanite_input::prelude::*;
/// assert_eq!(GamepadAxis::ALL.len(), GamepadAxis::COUNT);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[repr(u8)]
pub enum GamepadAxis {
    /// Left stick, horizontal (right positive).
    LeftStickX,
    /// Left stick, vertical (up positive).
    LeftStickY,
    /// Right stick, horizontal (right positive).
    RightStickX,
    /// Right stick, vertical (up positive).
    RightStickY,
    /// Left trigger, 0 (released) to 1 (fully pressed).
    LeftTrigger,
    /// Right trigger, 0 (released) to 1 (fully pressed).
    RightTrigger,
}

impl GamepadAxis {
    /// Every axis, in index order.
    ///
    /// ```
    /// assert_eq!(kyanite_input::GamepadAxis::ALL[0], kyanite_input::GamepadAxis::LeftStickX);
    /// ```
    pub const ALL: [GamepadAxis; 6] = [
        GamepadAxis::LeftStickX,
        GamepadAxis::LeftStickY,
        GamepadAxis::RightStickX,
        GamepadAxis::RightStickY,
        GamepadAxis::LeftTrigger,
        GamepadAxis::RightTrigger,
    ];

    /// Number of axes.
    ///
    /// ```
    /// assert_eq!(kyanite_input::GamepadAxis::COUNT, 6);
    /// ```
    pub const COUNT: usize = Self::ALL.len();

    /// Dense index of the axis.
    ///
    /// ```
    /// assert_eq!(kyanite_input::GamepadAxis::RightTrigger.index(), 5);
    /// ```
    pub const fn index(self) -> usize {
        self as usize
    }
}

/// A two-axis stick, used by [`crate::Binding::GamepadStick`].
///
/// ```
/// use kyanite_input::prelude::*;
/// assert_eq!(GamepadStick::Left.axes(), (GamepadAxis::LeftStickX, GamepadAxis::LeftStickY));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GamepadStick {
    /// The left stick.
    Left,
    /// The right stick.
    Right,
}

impl GamepadStick {
    /// The `(x, y)` axes of the stick.
    ///
    /// ```
    /// use kyanite_input::prelude::*;
    /// assert_eq!(GamepadStick::Right.axes().0, GamepadAxis::RightStickX);
    /// ```
    pub const fn axes(self) -> (GamepadAxis, GamepadAxis) {
        match self {
            GamepadStick::Left => (GamepadAxis::LeftStickX, GamepadAxis::LeftStickY),
            GamepadStick::Right => (GamepadAxis::RightStickX, GamepadAxis::RightStickY),
        }
    }
}
