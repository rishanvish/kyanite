//! The `PreUpdate` systems of the input plugin and their ordering set.

use kyanite_app::Time;
use kyanite_ecs::bevy_ecs;
use kyanite_ecs::engine::SystemSet;
use kyanite_ecs::prelude::{Res, ResMut};

use crate::{Gamepads, InputActions, Keyboard, Mouse, ScriptedInput};

/// Ordering of input work inside `PreUpdate`: `Feed` → `Publish` → `Actions`.
/// Backends that poll devices from a system (gamepads) put it in `Feed`; gameplay systems in
/// `PreUpdate` that read input go after `Actions`.
///
/// ```
/// use kyanite_app::prelude::*;
/// use kyanite_input::prelude::*;
/// fn poll_my_device() {}
/// let mut app = App::new();
/// app.add_plugin(InputPlugin);
/// app.add_systems(PreUpdate, poll_my_device.in_set(InputSystems::Feed));
/// app.update();
/// ```
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InputSystems {
    /// Raw input is written into the device resources (scripted input, polled backends).
    Feed,
    /// Devices publish the frame's state (`begin_frame`).
    Publish,
    /// [`InputActions`] are recomputed from the devices.
    Actions,
}

/// Applies the [`ScriptedInput`] commands due this frame, if a script is present.
pub(crate) fn apply_scripted_input(
    time: Res<Time>,
    script: Option<ResMut<ScriptedInput>>,
    mut keyboard: ResMut<Keyboard>,
    mut mouse: ResMut<Mouse>,
    mut gamepads: ResMut<Gamepads>,
) {
    if let Some(mut script) = script
        && !script.is_finished()
    {
        script.apply_due(time.frame_index(), &mut keyboard, &mut mouse, &mut gamepads);
    }
}

/// Publishes the raw input received since the previous frame.
pub(crate) fn publish_device_states(
    mut keyboard: ResMut<Keyboard>,
    mut mouse: ResMut<Mouse>,
    mut gamepads: ResMut<Gamepads>,
) {
    keyboard.begin_frame();
    mouse.begin_frame();
    gamepads.begin_frame();
}

/// Recomputes the actions from the published device states.
pub(crate) fn update_input_actions(
    keyboard: Res<Keyboard>,
    mouse: Res<Mouse>,
    gamepads: Res<Gamepads>,
    mut actions: ResMut<InputActions>,
) {
    actions.update_from_devices(&keyboard, &mouse, &gamepads);
}
