//! `ScriptedInput`: deterministic input for headless runs and tests.

use kyanite_ecs::bevy_ecs;
use kyanite_ecs::prelude::Resource;
use serde::{Deserialize, Serialize};

use super::InputCommand;
use crate::{Gamepads, KeyCode, Keyboard, Mouse};

/// A timeline of input commands, each applied at the start of a given frame (in `PreUpdate`,
/// before the devices publish their state). Frame indices are those of `Time::frame_index()`:
/// **the first frame is 1**. Commands whose frame has already passed are applied at the next frame.
///
/// This is how the AI-first headless loop (`kyanite run --headless --frames N`) and tests press
/// keys: the result is identical on every run.
///
/// ```
/// use kyanite_app::prelude::*;
/// use kyanite_input::prelude::*;
///
/// let mut script = ScriptedInput::default();
/// script.tap_key(2, KeyCode::Space); // pressed on frame 2, released on frame 3
///
/// let mut app = App::new();
/// app.add_plugin(InputPlugin);
/// app.insert_resource(script);
/// app.update(); // frame 1
/// assert!(!app.world().resource::<Keyboard>().is_pressed(KeyCode::Space));
/// app.update(); // frame 2
/// assert!(app.world().resource::<Keyboard>().just_pressed(KeyCode::Space));
/// app.update(); // frame 3
/// assert!(app.world().resource::<Keyboard>().just_released(KeyCode::Space));
/// ```
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ScriptedInput {
    commands: Vec<(u64, InputCommand)>,
    #[serde(skip)]
    next: usize,
}

impl ScriptedInput {
    /// Builds a script from `(frame_index, command)` pairs, in any order.
    ///
    /// ```
    /// use kyanite_input::prelude::*;
    /// let script = ScriptedInput::from_commands(vec![(3, InputCommand::KeyPress(KeyCode::A))]);
    /// assert_eq!(script.len(), 1);
    /// ```
    pub fn from_commands(commands: Vec<(u64, InputCommand)>) -> Self {
        let mut script = Self { commands, next: 0 };
        script.commands.sort_by_key(|(frame, _)| *frame);
        script
    }

    /// Schedules a command at a frame. Commands of the same frame run in insertion order.
    ///
    /// ```
    /// use kyanite_input::prelude::*;
    /// let mut script = ScriptedInput::default();
    /// script.at_frame(10, InputCommand::KeyPress(KeyCode::W)).at_frame(20, InputCommand::KeyRelease(KeyCode::W));
    /// assert_eq!(script.len(), 2);
    /// ```
    pub fn at_frame(&mut self, frame_index: u64, command: InputCommand) -> &mut Self {
        // Never insert before the cursor: a command for a past frame runs at the next frame.
        let position = self.commands.partition_point(|(frame, _)| *frame <= frame_index).max(self.next);
        self.commands.insert(position, (frame_index, command));
        self
    }

    /// Presses a key at `frame_index` and releases it one frame later.
    ///
    /// ```
    /// use kyanite_input::prelude::*;
    /// let mut script = ScriptedInput::default();
    /// script.tap_key(5, KeyCode::Enter);
    /// assert_eq!(script.len(), 2);
    /// ```
    pub fn tap_key(&mut self, frame_index: u64, key: KeyCode) -> &mut Self {
        self.at_frame(frame_index, InputCommand::KeyPress(key))
            .at_frame(frame_index + 1, InputCommand::KeyRelease(key))
    }

    /// Holds a key from `first_frame` up to and including `last_frame`.
    ///
    /// ```
    /// use kyanite_input::prelude::*;
    /// let mut script = ScriptedInput::default();
    /// script.hold_key(1, 60, KeyCode::D);
    /// assert_eq!(script.len(), 2);
    /// ```
    pub fn hold_key(&mut self, first_frame: u64, last_frame: u64, key: KeyCode) -> &mut Self {
        self.at_frame(first_frame, InputCommand::KeyPress(key))
            .at_frame(last_frame.max(first_frame) + 1, InputCommand::KeyRelease(key))
    }

    /// Number of scheduled commands (applied or not).
    ///
    /// ```
    /// assert_eq!(kyanite_input::ScriptedInput::default().len(), 0);
    /// ```
    pub fn len(&self) -> usize {
        self.commands.len()
    }

    /// Whether the script has no command.
    ///
    /// ```
    /// assert!(kyanite_input::ScriptedInput::default().is_empty());
    /// ```
    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }

    /// Whether every command has been applied.
    ///
    /// ```
    /// assert!(kyanite_input::ScriptedInput::default().is_finished());
    /// ```
    pub fn is_finished(&self) -> bool {
        self.next >= self.commands.len()
    }

    /// Applies every not-yet-applied command scheduled at or before `frame_index`.
    /// Run by `InputPlugin` in `PreUpdate`.
    ///
    /// ```
    /// use kyanite_input::prelude::*;
    /// let mut script = ScriptedInput::default();
    /// script.at_frame(1, InputCommand::KeyPress(KeyCode::Q));
    /// let (mut keyboard, mut mouse, mut gamepads) = (Keyboard::default(), Mouse::default(), Gamepads::default());
    /// script.apply_due(1, &mut keyboard, &mut mouse, &mut gamepads);
    /// keyboard.begin_frame();
    /// assert!(keyboard.is_pressed(KeyCode::Q));
    /// assert!(script.is_finished());
    /// ```
    pub fn apply_due(
        &mut self,
        frame_index: u64,
        keyboard: &mut Keyboard,
        mouse: &mut Mouse,
        gamepads: &mut Gamepads,
    ) {
        while let Some((frame, command)) = self.commands.get(self.next) {
            if *frame > frame_index {
                break;
            }
            command.apply(keyboard, mouse, gamepads);
            self.next += 1;
        }
    }
}
