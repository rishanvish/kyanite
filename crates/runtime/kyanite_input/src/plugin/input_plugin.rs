//! `InputPlugin`.

use kyanite_app::{App, Plugin, PreUpdate};
use kyanite_ecs::engine::Schedules;
use kyanite_ecs::prelude::IntoScheduleConfigs;

use super::InputSystems;
use super::input_systems::{apply_scripted_input, publish_device_states, update_input_actions};
use crate::{Gamepads, InputActions, Keyboard, Mouse};

/// Adds the [`Keyboard`], [`Mouse`], [`Gamepads`] and [`InputActions`] resources and the
/// `PreUpdate` systems that apply [`crate::ScriptedInput`] and publish each frame's input.
///
/// It does not read any hardware: the window platform (`kyanite_platform`), the XR runtime or a
/// script feeds it. Gamepads on desktop come from `kyanite_platform::GamepadPlugin` (gilrs).
///
/// ```
/// use kyanite_app::prelude::*;
/// use kyanite_input::prelude::*;
/// let mut app = App::new();
/// app.add_plugin(InputPlugin);
/// app.update();
/// assert!(app.world().contains_resource::<InputActions>());
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Keyboard>()
            .init_resource::<Mouse>()
            .init_resource::<Gamepads>()
            .init_resource::<InputActions>();
        app.world_mut().resource_mut::<Schedules>().configure_sets(
            PreUpdate,
            (InputSystems::Feed, InputSystems::Publish, InputSystems::Actions).chain(),
        );
        app.add_systems(PreUpdate, apply_scripted_input.in_set(InputSystems::Feed));
        app.add_systems(PreUpdate, publish_device_states.in_set(InputSystems::Publish));
        app.add_systems(PreUpdate, update_input_actions.in_set(InputSystems::Actions));
    }
}
