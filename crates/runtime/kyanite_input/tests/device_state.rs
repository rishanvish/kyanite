//! Device state machine: pressed / just pressed / just released over frames.

use kyanite_input::prelude::*;
use kyanite_math::Vec2;

#[test]
fn key_lifecycle_over_frames() {
    let mut keyboard = Keyboard::default();
    keyboard.press(KeyCode::W);
    keyboard.begin_frame();
    assert!(keyboard.is_pressed(KeyCode::W) && keyboard.just_pressed(KeyCode::W));
    assert!(!keyboard.just_released(KeyCode::W));

    keyboard.begin_frame();
    assert!(keyboard.is_pressed(KeyCode::W) && !keyboard.just_pressed(KeyCode::W));

    keyboard.release(KeyCode::W);
    assert!(keyboard.is_pressed(KeyCode::W), "state is frame-stable until the next frame");
    keyboard.begin_frame();
    assert!(!keyboard.is_pressed(KeyCode::W) && keyboard.just_released(KeyCode::W));

    keyboard.begin_frame();
    assert!(!keyboard.just_released(KeyCode::W));
}

#[test]
fn tap_between_two_frames_is_not_lost() {
    let mut keyboard = Keyboard::default();
    keyboard.press(KeyCode::Space);
    keyboard.release(KeyCode::Space);
    keyboard.begin_frame();
    assert!(keyboard.just_pressed(KeyCode::Space));
    assert!(keyboard.is_pressed(KeyCode::Space));
    assert!(keyboard.just_released(KeyCode::Space));
    keyboard.begin_frame();
    assert!(!keyboard.is_pressed(KeyCode::Space));
}

#[test]
fn os_repeat_does_not_retrigger_just_pressed() {
    let mut keyboard = Keyboard::default();
    keyboard.press(KeyCode::A);
    keyboard.begin_frame();
    keyboard.press(KeyCode::A);
    keyboard.begin_frame();
    assert!(!keyboard.just_pressed(KeyCode::A));
}

#[test]
fn release_all_releases_held_keys_and_buttons() {
    let (mut keyboard, mut mouse, mut gamepads) =
        (Keyboard::default(), Mouse::default(), Gamepads::default());
    InputCommand::KeyPress(KeyCode::ShiftLeft).apply(&mut keyboard, &mut mouse, &mut gamepads);
    InputCommand::MousePress(MouseButton::Left).apply(&mut keyboard, &mut mouse, &mut gamepads);
    keyboard.begin_frame();
    mouse.begin_frame();
    InputCommand::ReleaseAll.apply(&mut keyboard, &mut mouse, &mut gamepads);
    keyboard.begin_frame();
    mouse.begin_frame();
    assert!(keyboard.just_released(KeyCode::ShiftLeft) && !keyboard.any_pressed());
    assert!(mouse.just_released(MouseButton::Left));
}

#[test]
fn mouse_motion_and_scroll_accumulate_then_reset() {
    let mut mouse = Mouse::default();
    mouse.add_motion(Vec2::new(1.0, 2.0));
    mouse.add_motion(Vec2::new(3.0, 4.0));
    mouse.add_scroll(Vec2::new(0.0, -1.0));
    mouse.move_cursor_to(Vec2::new(100.0, 50.0));
    mouse.begin_frame();
    assert_eq!(mouse.delta(), Vec2::new(4.0, 6.0));
    assert_eq!(mouse.scroll_delta(), Vec2::new(0.0, -1.0));
    assert_eq!(mouse.position(), Vec2::new(100.0, 50.0));
    mouse.begin_frame();
    assert_eq!(mouse.delta(), Vec2::ZERO);
    assert_eq!(mouse.scroll_delta(), Vec2::ZERO);
    assert_eq!(mouse.position(), Vec2::new(100.0, 50.0), "position persists");
}

#[test]
fn gamepad_disconnect_resets_state_and_out_of_range_ids_are_ignored() {
    let pad = GamepadId(2);
    let mut gamepads = Gamepads::default();
    gamepads.press(pad, GamepadButton::North);
    gamepads.set_axis(pad, GamepadAxis::LeftStickX, -0.7);
    gamepads.begin_frame();
    assert!(gamepads.is_connected(pad) && gamepads.is_pressed(pad, GamepadButton::North));
    gamepads.disconnect(pad);
    gamepads.begin_frame();
    assert!(!gamepads.is_connected(pad));
    assert!(gamepads.just_released(pad, GamepadButton::North));
    assert_eq!(gamepads.axis(pad, GamepadAxis::LeftStickX), 0.0);

    gamepads.press(GamepadId(200), GamepadButton::South);
    gamepads.set_axis(GamepadId(200), GamepadAxis::LeftStickX, f32::NAN);
    gamepads.begin_frame();
    assert_eq!(gamepads.connected().count(), 0);
}

#[test]
fn input_command_round_trips_through_json() {
    let command = InputCommand::GamepadAxis(GamepadId(1), GamepadAxis::RightStickY, 0.25);
    let text = serde_json::to_string(&command).unwrap();
    assert_eq!(serde_json::from_str::<InputCommand>(&text).unwrap(), command);
}
