//! `InputActions`: named actions, the one way gameplay reads input.

use std::sync::Mutex;

use kyanite_core::{KyError, codes};
use kyanite_ecs::bevy_ecs;
use kyanite_ecs::prelude::Resource;
use kyanite_log::tracing;
use kyanite_math::Vec2;

use super::Binding;
use crate::{Gamepads, Keyboard, Mouse};

#[derive(Debug)]
struct ActionState {
    name: &'static str,
    bindings: Vec<Binding>,
    pressed: bool,
    just_pressed: bool,
    just_released: bool,
    axis: Vec2,
}

/// Named input actions: bind physical inputs once in your plugin, then query by name.
///
/// States are recomputed once per frame in `PreUpdate` (after the devices), so every system sees
/// the same values during a frame. Asking for an action that was never bound returns
/// `false` / `Vec2::ZERO` and logs error `KY3101` once per name.
///
/// ```
/// use kyanite_app::prelude::*;
/// use kyanite_input::prelude::*;
///
/// fn bind_controls(mut actions: ResMut<InputActions>) {
///     actions.bind("jump", Binding::Key(KeyCode::Space));
///     actions.bind("jump", Binding::GamepadButton(GamepadButton::South));
///     actions.bind("move", Binding::wasd());
/// }
///
/// fn player_jump(actions: Res<InputActions>) {
///     if actions.just_pressed("jump") { /* start the jump */ }
///     let direction = actions.axis_2d("move"); // length <= 1
///     # let _ = direction;
/// }
///
/// let mut app = App::new();
/// app.add_plugin(InputPlugin);
/// app.add_systems(Startup, bind_controls);
/// app.add_systems(Update, player_jump);
/// app.world_mut().resource_mut::<Keyboard>().press(KeyCode::Space);
/// app.update();
/// assert!(app.world().resource::<InputActions>().just_pressed("jump"));
/// ```
#[derive(Resource, Debug, Default)]
pub struct InputActions {
    actions: Vec<ActionState>,
    reported_unknown: Mutex<Vec<String>>,
}

impl InputActions {
    /// Adds a binding to an action (creating the action). Binding the same input twice is ignored.
    /// The new binding is taken into account from the next frame's `PreUpdate`.
    ///
    /// ```
    /// use kyanite_input::prelude::*;
    /// let mut actions = InputActions::default();
    /// actions.bind("fire", Binding::MouseButton(MouseButton::Left));
    /// assert!(actions.is_bound("fire"));
    /// ```
    pub fn bind(&mut self, action: &'static str, binding: Binding) -> &mut Self {
        match self.actions.iter_mut().find(|state| state.name == action) {
            Some(state) if !state.bindings.contains(&binding) => state.bindings.push(binding),
            Some(_) => {}
            None => self.actions.push(ActionState {
                name: action,
                bindings: vec![binding],
                pressed: false,
                just_pressed: false,
                just_released: false,
                axis: Vec2::ZERO,
            }),
        }
        self
    }

    /// Removes every binding of an action (the action becomes unknown).
    ///
    /// ```
    /// use kyanite_input::prelude::*;
    /// let mut actions = InputActions::default();
    /// actions.bind("fire", Binding::Key(KeyCode::F));
    /// actions.unbind_all("fire");
    /// assert!(!actions.is_bound("fire"));
    /// ```
    pub fn unbind_all(&mut self, action: &str) {
        self.actions.retain(|state| state.name != action);
    }

    /// Whether the action has at least one binding.
    ///
    /// ```
    /// assert!(!kyanite_input::InputActions::default().is_bound("jump"));
    /// ```
    pub fn is_bound(&self, action: &str) -> bool {
        self.actions.iter().any(|state| state.name == action)
    }

    /// The bindings of an action (empty if unknown).
    ///
    /// ```
    /// use kyanite_input::prelude::*;
    /// let mut actions = InputActions::default();
    /// actions.bind("move", Binding::wasd());
    /// assert_eq!(actions.bindings("move"), &[Binding::wasd()]);
    /// ```
    pub fn bindings(&self, action: &str) -> &[Binding] {
        self.find(action).map_or(&[], |state| state.bindings.as_slice())
    }

    /// Whether any binding of the action is held this frame.
    ///
    /// ```
    /// use kyanite_input::prelude::*;
    /// let mut actions = InputActions::default();
    /// actions.bind("crouch", Binding::Key(KeyCode::ControlLeft));
    /// assert!(!actions.is_pressed("crouch"));
    /// ```
    pub fn is_pressed(&self, action: &str) -> bool {
        self.lookup(action).is_some_and(|state| state.pressed)
    }

    /// Whether the action started being pressed this frame.
    ///
    /// ```
    /// use kyanite_input::prelude::*;
    /// let mut actions = InputActions::default();
    /// actions.bind("jump", Binding::Key(KeyCode::Space));
    /// assert!(!actions.just_pressed("jump"));
    /// ```
    pub fn just_pressed(&self, action: &str) -> bool {
        self.lookup(action).is_some_and(|state| state.just_pressed)
    }

    /// Whether the action stopped being pressed this frame.
    ///
    /// ```
    /// use kyanite_input::prelude::*;
    /// let mut actions = InputActions::default();
    /// actions.bind("jump", Binding::Key(KeyCode::Space));
    /// assert!(!actions.just_released("jump"));
    /// ```
    pub fn just_released(&self, action: &str) -> bool {
        self.lookup(action).is_some_and(|state| state.just_released)
    }

    /// The 2D value of the action (x right, **y up**), length at most 1. Sum of its axis bindings
    /// (`KeysAxis2d`, `GamepadStick`); button bindings contribute nothing.
    ///
    /// ```
    /// use kyanite_input::prelude::*;
    /// let mut actions = InputActions::default();
    /// actions.bind("move", Binding::wasd());
    /// assert_eq!(actions.axis_2d("move"), kyanite_math::Vec2::ZERO);
    /// ```
    pub fn axis_2d(&self, action: &str) -> Vec2 {
        self.lookup(action).map_or(Vec2::ZERO, |state| state.axis)
    }

    /// Recomputes every action from the devices. Run by `InputPlugin` in `PreUpdate`; call it
    /// yourself only when using input outside an app.
    ///
    /// ```
    /// use kyanite_input::prelude::*;
    /// let mut keyboard = Keyboard::default();
    /// keyboard.press(KeyCode::D);
    /// keyboard.begin_frame();
    /// let mut actions = InputActions::default();
    /// actions.bind("move", Binding::wasd());
    /// actions.update_from_devices(&keyboard, &Mouse::default(), &Gamepads::default());
    /// assert_eq!(actions.axis_2d("move"), kyanite_math::Vec2::X);
    /// ```
    pub fn update_from_devices(&mut self, keyboard: &Keyboard, mouse: &Mouse, gamepads: &Gamepads) {
        for state in &mut self.actions {
            let mut pressed = false;
            let mut axis = Vec2::ZERO;
            for binding in &state.bindings {
                let (binding_pressed, binding_axis) = binding.sample(keyboard, mouse, gamepads);
                pressed |= binding_pressed;
                axis += binding_axis;
            }
            state.just_pressed = pressed && !state.pressed;
            state.just_released = !pressed && state.pressed;
            state.pressed = pressed;
            state.axis = axis.clamp_length_max(1.0);
        }
    }

    fn find(&self, action: &str) -> Option<&ActionState> {
        self.actions.iter().find(|state| state.name == action)
    }

    fn lookup(&self, action: &str) -> Option<&ActionState> {
        let found = self.find(action);
        if found.is_none() {
            self.report_unknown(action);
        }
        found
    }

    fn report_unknown(&self, action: &str) {
        let Ok(mut reported) = self.reported_unknown.lock() else { return };
        if reported.iter().any(|name| name == action) {
            return;
        }
        reported.push(action.to_owned());
        let error = KyError::new(
            &codes::gameplay::UNKNOWN_INPUT_ACTION,
            format!("no binding for action `{action}`"),
        )
        .with_fix(format!(
            "Bind it in your plugin, e.g. `input_actions.bind(\"{action}\", Binding::Key(KeyCode::Space))`, \
                 or fix the spelling. Bound actions: {:?}",
            self.actions.iter().map(|state| state.name).collect::<Vec<_>>()
        ));
        tracing::error!("{error}");
    }
}
