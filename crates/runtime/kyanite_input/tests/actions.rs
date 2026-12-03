//! Named actions: bindings, edges, axis normalization and unknown names.

use kyanite_input::prelude::*;
use kyanite_math::Vec2;

struct Devices {
    keyboard: Keyboard,
    mouse: Mouse,
    gamepads: Gamepads,
}

impl Devices {
    fn new() -> Self {
        Self { keyboard: Keyboard::default(), mouse: Mouse::default(), gamepads: Gamepads::default() }
    }

    fn send(&mut self, command: InputCommand) {
        command.apply(&mut self.keyboard, &mut self.mouse, &mut self.gamepads);
    }

    fn frame(&mut self, actions: &mut InputActions) {
        self.keyboard.begin_frame();
        self.mouse.begin_frame();
        self.gamepads.begin_frame();
        actions.update_from_devices(&self.keyboard, &self.mouse, &self.gamepads);
    }
}

#[test]
fn keyboard_diagonal_is_normalized_and_opposites_cancel() {
    let mut devices = Devices::new();
    let mut actions = InputActions::default();
    actions.bind("move", Binding::wasd());

    devices.send(InputCommand::KeyPress(KeyCode::W));
    devices.send(InputCommand::KeyPress(KeyCode::D));
    devices.frame(&mut actions);
    let diagonal = actions.axis_2d("move");
    assert!((diagonal.length() - 1.0).abs() < 1e-6);
    assert!(diagonal.x > 0.0 && diagonal.y > 0.0, "x right, y up");

    devices.send(InputCommand::KeyPress(KeyCode::S));
    devices.send(InputCommand::KeyRelease(KeyCode::D));
    devices.frame(&mut actions);
    assert_eq!(actions.axis_2d("move"), Vec2::ZERO);
    assert!(actions.is_pressed("move"), "keys are held even if they cancel out");
}

#[test]
fn several_bindings_merge_and_edges_follow_the_action() {
    let mut devices = Devices::new();
    let mut actions = InputActions::default();
    actions
        .bind("jump", Binding::Key(KeyCode::Space))
        .bind("jump", Binding::GamepadButton(GamepadButton::South));

    devices.send(InputCommand::KeyPress(KeyCode::Space));
    devices.frame(&mut actions);
    assert!(actions.just_pressed("jump"));

    devices.send(InputCommand::GamepadPress(GamepadId(0), GamepadButton::South));
    devices.send(InputCommand::KeyRelease(KeyCode::Space));
    devices.frame(&mut actions);
    assert!(actions.is_pressed("jump") && !actions.just_pressed("jump") && !actions.just_released("jump"));

    devices.send(InputCommand::GamepadRelease(GamepadId(0), GamepadButton::South));
    devices.frame(&mut actions);
    assert!(actions.just_released("jump") && !actions.is_pressed("jump"));
}

#[test]
fn gamepad_stick_has_dead_zone_and_axis_sum_is_clamped() {
    let mut devices = Devices::new();
    let mut actions = InputActions::default();
    actions.bind("move", Binding::wasd()).bind("move", Binding::GamepadStick(GamepadStick::Left));

    devices.send(InputCommand::GamepadAxis(GamepadId(0), GamepadAxis::LeftStickX, 0.05));
    devices.frame(&mut actions);
    assert_eq!(actions.axis_2d("move"), Vec2::ZERO);

    devices.send(InputCommand::GamepadAxis(GamepadId(0), GamepadAxis::LeftStickX, 1.0));
    devices.send(InputCommand::KeyPress(KeyCode::D));
    devices.frame(&mut actions);
    assert!((actions.axis_2d("move") - Vec2::X).length() < 1e-6);
}

#[test]
fn mouse_button_binding() {
    let mut devices = Devices::new();
    let mut actions = InputActions::default();
    actions.bind("fire", Binding::MouseButton(MouseButton::Left));
    devices.send(InputCommand::MousePress(MouseButton::Left));
    devices.frame(&mut actions);
    assert!(actions.just_pressed("fire"));
}

#[test]
fn unknown_action_reads_as_released() {
    let mut devices = Devices::new();
    let mut actions = InputActions::default();
    actions.bind("jump", Binding::Key(KeyCode::Space));
    devices.send(InputCommand::KeyPress(KeyCode::Space));
    devices.frame(&mut actions);
    for _ in 0..3 {
        assert!(!actions.is_pressed("jmup"));
        assert!(!actions.just_pressed("jmup"));
        assert_eq!(actions.axis_2d("jmup"), Vec2::ZERO);
    }
    assert!(actions.bindings("jmup").is_empty());
}

#[test]
fn duplicate_binding_is_ignored() {
    let mut actions = InputActions::default();
    actions.bind("jump", Binding::Key(KeyCode::Space)).bind("jump", Binding::Key(KeyCode::Space));
    assert_eq!(actions.bindings("jump").len(), 1);
}
