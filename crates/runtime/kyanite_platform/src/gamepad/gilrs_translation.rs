//! gilrs events to `kyanite_input` commands (pure functions).

use gilrs::{Axis, Button, EventType};
use kyanite_input::{GamepadAxis, GamepadButton, GamepadId, Gamepads, InputCommand};

/// The Kyanite slot of a gilrs gamepad, or `None` past [`Gamepads::MAX`].
pub(crate) fn gamepad_slot(id: gilrs::GamepadId) -> Option<GamepadId> {
    let index = usize::from(id);
    (index < Gamepads::MAX).then_some(GamepadId(index as u8))
}

/// Translates a gilrs digital button. `LeftTrigger`/`RightTrigger` in gilrs are the bumpers.
pub(crate) fn gamepad_button(button: Button) -> Option<GamepadButton> {
    Some(match button {
        Button::South => GamepadButton::South,
        Button::East => GamepadButton::East,
        Button::West => GamepadButton::West,
        Button::North => GamepadButton::North,
        Button::LeftTrigger => GamepadButton::LeftBumper,
        Button::RightTrigger => GamepadButton::RightBumper,
        Button::LeftTrigger2 => GamepadButton::LeftTrigger,
        Button::RightTrigger2 => GamepadButton::RightTrigger,
        Button::Select => GamepadButton::Select,
        Button::Start => GamepadButton::Start,
        Button::Mode => GamepadButton::Mode,
        Button::LeftThumb => GamepadButton::LeftStick,
        Button::RightThumb => GamepadButton::RightStick,
        Button::DPadUp => GamepadButton::DPadUp,
        Button::DPadDown => GamepadButton::DPadDown,
        Button::DPadLeft => GamepadButton::DPadLeft,
        Button::DPadRight => GamepadButton::DPadRight,
        _ => return None,
    })
}

/// Translates a gilrs analog axis (sticks: Y up, as gilrs reports them; Z axes are triggers).
pub(crate) fn gamepad_axis(axis: Axis) -> Option<GamepadAxis> {
    Some(match axis {
        Axis::LeftStickX => GamepadAxis::LeftStickX,
        Axis::LeftStickY => GamepadAxis::LeftStickY,
        Axis::RightStickX => GamepadAxis::RightStickX,
        Axis::RightStickY => GamepadAxis::RightStickY,
        Axis::LeftZ => GamepadAxis::LeftTrigger,
        Axis::RightZ => GamepadAxis::RightTrigger,
        _ => return None,
    })
}

/// The input command for one gilrs event on gamepad `pad`.
pub(crate) fn gilrs_event_command(pad: GamepadId, event: &EventType) -> Option<InputCommand> {
    match *event {
        EventType::Connected => Some(InputCommand::GamepadConnect(pad)),
        EventType::Disconnected => Some(InputCommand::GamepadDisconnect(pad)),
        EventType::ButtonPressed(button, _) => Some(InputCommand::GamepadPress(pad, gamepad_button(button)?)),
        EventType::ButtonReleased(button, _) => {
            Some(InputCommand::GamepadRelease(pad, gamepad_button(button)?))
        }
        EventType::ButtonChanged(Button::LeftTrigger2, value, _) => {
            Some(InputCommand::GamepadAxis(pad, GamepadAxis::LeftTrigger, value))
        }
        EventType::ButtonChanged(Button::RightTrigger2, value, _) => {
            Some(InputCommand::GamepadAxis(pad, GamepadAxis::RightTrigger, value))
        }
        EventType::AxisChanged(axis, value, _) => {
            Some(InputCommand::GamepadAxis(pad, gamepad_axis(axis)?, value))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{gamepad_axis, gamepad_button, gilrs_event_command};
    use gilrs::{Axis, Button, EventType};
    use kyanite_input::{GamepadAxis, GamepadButton, GamepadId, InputCommand};

    #[test]
    fn buttons_and_axes_map_to_xbox_layout() {
        assert_eq!(gamepad_button(Button::LeftTrigger), Some(GamepadButton::LeftBumper));
        assert_eq!(gamepad_button(Button::LeftTrigger2), Some(GamepadButton::LeftTrigger));
        assert_eq!(gamepad_button(Button::Unknown), None);
        assert_eq!(gamepad_axis(Axis::LeftStickY), Some(GamepadAxis::LeftStickY));
        assert_eq!(gamepad_axis(Axis::DPadX), None);
    }

    #[test]
    fn connection_events_translate() {
        let pad = GamepadId(0);
        assert_eq!(gilrs_event_command(pad, &EventType::Connected), Some(InputCommand::GamepadConnect(pad)));
        assert_eq!(
            gilrs_event_command(pad, &EventType::Disconnected),
            Some(InputCommand::GamepadDisconnect(pad))
        );
    }
}
