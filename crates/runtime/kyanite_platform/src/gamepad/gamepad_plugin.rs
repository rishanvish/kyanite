//! `GamepadPlugin`: polls gilrs each frame and feeds `kyanite_input::Gamepads`.

use std::sync::Mutex;

use gilrs::Gilrs;
use kyanite_app::{App, Plugin, PreUpdate};
use kyanite_core::{KyError, codes};
use kyanite_ecs::bevy_ecs;
use kyanite_ecs::prelude::{IntoScheduleConfigs, ResMut, Resource};
use kyanite_input::{Gamepads, InputCommand, InputPlugin, InputSystems, Keyboard, Mouse};
use kyanite_log::tracing;

use super::gilrs_translation::{gamepad_slot, gilrs_event_command};

/// Desktop gamepad support (XInput / DirectInput / evdev / IOKit through gilrs).
///
/// Polls the gamepads once per frame in `PreUpdate` (`InputSystems::Feed`) and writes into
/// `kyanite_input::Gamepads`, so `InputActions` bindings such as
/// `Binding::GamepadButton(GamepadButton::South)` work. Works with or without a window
/// (headless runs with a gamepad plugged in). If the OS backend cannot start, error `KY3102` is
/// logged and the game continues without gamepads. Adds `InputPlugin` if needed.
///
/// ```no_run
/// use kyanite_app::prelude::*;
/// let mut app = App::new();
/// app.add_plugin(kyanite_platform::GamepadPlugin);
/// app.update();
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct GamepadPlugin;

/// The gilrs context. `Gilrs` is `Send` but not `Sync`, hence the mutex (never contended:
/// only the polling system touches it).
#[derive(Resource)]
struct GilrsBackend {
    gilrs: Mutex<Gilrs>,
}

impl Plugin for GamepadPlugin {
    fn build(&self, app: &mut App) {
        if !app.has_plugin(std::any::type_name::<InputPlugin>()) {
            app.add_plugin(InputPlugin);
        }
        let gilrs = match Gilrs::new() {
            Ok(gilrs) => gilrs,
            Err(source) => {
                // `gilrs::Error` is not `Sync` (it may carry a dummy context), so keep its text only.
                let error = KyError::new(
                    &codes::gameplay::GAMEPAD_BACKEND_UNAVAILABLE,
                    format!("the gamepad backend (gilrs) failed to start: {source}"),
                );
                tracing::error!("{error}");
                return;
            }
        };
        let mut gamepads = app.world_mut().resource_mut::<Gamepads>();
        for (id, _gamepad) in gilrs.gamepads() {
            if let Some(slot) = gamepad_slot(id) {
                gamepads.connect(slot);
            }
        }
        app.insert_resource(GilrsBackend { gilrs: Mutex::new(gilrs) });
        app.add_systems(PreUpdate, poll_gamepads.in_set(InputSystems::Feed));
    }
}

/// Drains gilrs events into the input state. No allocation.
fn poll_gamepads(
    backend: ResMut<GilrsBackend>,
    mut keyboard: ResMut<Keyboard>,
    mut mouse: ResMut<Mouse>,
    mut gamepads: ResMut<Gamepads>,
) {
    let Ok(mut gilrs) = backend.gilrs.lock() else { return };
    while let Some(event) = gilrs.next_event() {
        let command = gamepad_slot(event.id).and_then(|pad| gilrs_event_command(pad, &event.event));
        if let Some(command) = command {
            InputCommand::apply(&command, &mut keyboard, &mut mouse, &mut gamepads);
        }
    }
    gilrs.inc();
}
