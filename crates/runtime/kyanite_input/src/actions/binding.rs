//! `Binding`: what physical input drives an action, and how it is sampled.

use kyanite_math::Vec2;
use serde::{Deserialize, Serialize};

use crate::{GamepadButton, GamepadStick, Gamepads, KeyCode, Keyboard, Mouse, MouseButton};

/// Stick dead zone: smaller deflections read as zero (radial, rescaled so output still reaches 1).
const STICK_DEAD_ZONE: f32 = 0.15;
/// A stick bound to a button-like query counts as pressed past this deflection.
const STICK_PRESS_THRESHOLD: f32 = 0.5;

/// One physical input bound to an action with [`crate::InputActions::bind`]. An action can have
/// several bindings (keyboard + gamepad); it is pressed when any of them is.
///
/// ```
/// use kyanite_input::prelude::*;
/// let jump = Binding::Key(KeyCode::Space);
/// let jump_on_pad = Binding::GamepadButton(GamepadButton::South);
/// let movement = Binding::wasd();
/// assert_ne!(jump, jump_on_pad);
/// assert_eq!(movement, Binding::KeysAxis2d {
///     up: KeyCode::W, down: KeyCode::S, left: KeyCode::A, right: KeyCode::D,
/// });
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Binding {
    /// A keyboard key.
    Key(KeyCode),
    /// A mouse button.
    MouseButton(MouseButton),
    /// A button on any connected gamepad.
    GamepadButton(GamepadButton),
    /// Four keys forming a 2D axis (x right, **y up**), normalized so diagonals have length 1.
    KeysAxis2d {
        /// Key for +Y.
        up: KeyCode,
        /// Key for -Y.
        down: KeyCode,
        /// Key for -X.
        left: KeyCode,
        /// Key for +X.
        right: KeyCode,
    },
    /// A stick on any connected gamepad (x right, **y up**), with a dead zone.
    GamepadStick(GamepadStick),
}

impl Binding {
    /// W/A/S/D as a 2D axis.
    ///
    /// ```
    /// assert!(matches!(kyanite_input::Binding::wasd(), kyanite_input::Binding::KeysAxis2d { .. }));
    /// ```
    pub const fn wasd() -> Self {
        Binding::KeysAxis2d { up: KeyCode::W, down: KeyCode::S, left: KeyCode::A, right: KeyCode::D }
    }

    /// The arrow keys as a 2D axis.
    ///
    /// ```
    /// assert!(matches!(kyanite_input::Binding::arrow_keys(), kyanite_input::Binding::KeysAxis2d { .. }));
    /// ```
    pub const fn arrow_keys() -> Self {
        Binding::KeysAxis2d {
            up: KeyCode::ArrowUp,
            down: KeyCode::ArrowDown,
            left: KeyCode::ArrowLeft,
            right: KeyCode::ArrowRight,
        }
    }

    /// Samples the binding: `(pressed, axis)` for the current frame.
    pub(crate) fn sample(&self, keyboard: &Keyboard, mouse: &Mouse, gamepads: &Gamepads) -> (bool, Vec2) {
        match *self {
            Binding::Key(key) => (keyboard.is_pressed(key), Vec2::ZERO),
            Binding::MouseButton(button) => (mouse.is_pressed(button), Vec2::ZERO),
            Binding::GamepadButton(button) => {
                (gamepads.connected().any(|pad| gamepads.is_pressed(pad, button)), Vec2::ZERO)
            }
            Binding::KeysAxis2d { up, down, left, right } => {
                let any_held = [up, down, left, right].into_iter().any(|key| keyboard.is_pressed(key));
                (any_held, keys_axis(keyboard, up, down, left, right))
            }
            Binding::GamepadStick(stick) => {
                let axis = gamepads.connected().map(|pad| apply_dead_zone(gamepads.stick(pad, stick))).fold(
                    Vec2::ZERO,
                    |best, axis| {
                        if axis.length_squared() > best.length_squared() { axis } else { best }
                    },
                );
                (axis.length() > STICK_PRESS_THRESHOLD, axis)
            }
        }
    }
}

/// The 2D vector of four keys, normalized (opposite keys cancel out).
fn keys_axis(keyboard: &Keyboard, up: KeyCode, down: KeyCode, left: KeyCode, right: KeyCode) -> Vec2 {
    let value = |key| if keyboard.is_pressed(key) { 1.0 } else { 0.0 };
    Vec2::new(value(right) - value(left), value(up) - value(down)).normalize_or_zero()
}

/// Radial dead zone, rescaled so that the edge of the dead zone maps to 0 and full tilt to 1.
fn apply_dead_zone(stick: Vec2) -> Vec2 {
    let length = stick.length();
    if length <= STICK_DEAD_ZONE {
        return Vec2::ZERO;
    }
    let scaled = ((length - STICK_DEAD_ZONE) / (1.0 - STICK_DEAD_ZONE)).min(1.0);
    stick / length * scaled
}

#[cfg(test)]
mod tests {
    use super::apply_dead_zone;
    use kyanite_math::Vec2;

    #[test]
    fn dead_zone_zeroes_small_values_and_keeps_full_tilt() {
        assert_eq!(apply_dead_zone(Vec2::new(0.1, 0.0)), Vec2::ZERO);
        assert!((apply_dead_zone(Vec2::new(0.0, 1.0)) - Vec2::Y).length() < 1e-6);
    }
}
