//! # kyanite_input
//!
//! Platform-independent input: keyboard, mouse and gamepad state, **named actions** (the one way
//! gameplay reads input) and scripted input for deterministic headless runs.
//! No windowing dependency: the window platform (`kyanite_platform`), XR controllers and scripts
//! all feed it through [`InputCommand`] or the device `press` / `release` methods.
//!
//! - `codes/`: [`KeyCode`], [`MouseButton`], [`GamepadButton`], [`GamepadAxis`], [`GamepadStick`].
//! - `state/`: [`Keyboard`], [`Mouse`], [`Gamepads`] resources (frame-stable, allocation-free).
//! - `actions/`: [`InputActions`] and [`Binding`].
//! - `feed/`: [`InputCommand`] (raw event) and [`ScriptedInput`] (frame-indexed timeline).
//! - `plugin/`: [`InputPlugin`], [`InputSystems`] (`PreUpdate`: `Feed` → `Publish` → `Actions`).
//!
//! ```
//! use kyanite_app::prelude::*;
//! use kyanite_input::prelude::*;
//!
//! fn bind_controls(mut actions: ResMut<InputActions>) {
//!     actions.bind("move", Binding::wasd()).bind("move", Binding::GamepadStick(GamepadStick::Left));
//! }
//!
//! let mut script = ScriptedInput::default();
//! script.hold_key(1, 10, KeyCode::W).hold_key(1, 10, KeyCode::D);
//!
//! let mut app = App::new();
//! app.add_plugin(InputPlugin).insert_resource(script);
//! app.add_systems(Startup, bind_controls);
//! app.update();
//! let direction = app.world().resource::<InputActions>().axis_2d("move");
//! assert!((direction.length() - 1.0).abs() < 1e-6); // diagonal is normalized
//! ```

mod actions;
mod codes;
mod feed;
mod plugin;
mod state;

pub use actions::{Binding, InputActions};
pub use codes::{GamepadAxis, GamepadButton, GamepadStick, KeyCode, MouseButton};
pub use feed::{InputCommand, ScriptedInput};
pub use plugin::{InputPlugin, InputSystems};
pub use state::{ButtonStates, GamepadId, Gamepads, Keyboard, Mouse};

/// Gameplay-facing input items. Re-exported by `kyanite::prelude`.
pub mod prelude {
    pub use crate::{
        Binding, GamepadAxis, GamepadButton, GamepadId, GamepadStick, Gamepads, InputActions, InputCommand,
        InputPlugin, InputSystems, KeyCode, Keyboard, Mouse, MouseButton, ScriptedInput,
    };
}
