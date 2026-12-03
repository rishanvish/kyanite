//! `InputCommand`: one raw input event, from any source (platform, XR, script).

use kyanite_ecs::prelude::{Mut, World};
use kyanite_math::Vec2;
use serde::{Deserialize, Serialize};

use crate::{GamepadAxis, GamepadButton, GamepadId, Gamepads, KeyCode, Keyboard, Mouse, MouseButton};

/// A raw input event. It is the single entry point shared by the window platform, XR
/// controllers and [`crate::ScriptedInput`]; it serializes to JSON/RON so an AI agent can write
/// input scripts.
///
/// ```
/// use kyanite_input::prelude::*;
/// let mut keyboard = Keyboard::default();
/// let mut mouse = Mouse::default();
/// let mut gamepads = Gamepads::default();
/// InputCommand::KeyPress(KeyCode::Enter).apply(&mut keyboard, &mut mouse, &mut gamepads);
/// keyboard.begin_frame();
/// assert!(keyboard.just_pressed(KeyCode::Enter));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum InputCommand {
    /// A key went down.
    KeyPress(KeyCode),
    /// A key went up.
    KeyRelease(KeyCode),
    /// A mouse button went down.
    MousePress(MouseButton),
    /// A mouse button went up.
    MouseRelease(MouseButton),
    /// The cursor moved to a window position (pixels, top-left origin).
    MouseMoveTo(Vec2),
    /// Relative mouse motion.
    MouseMotion(Vec2),
    /// Wheel scroll in lines (Y positive = up).
    MouseScroll(Vec2),
    /// A gamepad was connected.
    GamepadConnect(GamepadId),
    /// A gamepad was disconnected.
    GamepadDisconnect(GamepadId),
    /// A gamepad button went down.
    GamepadPress(GamepadId, GamepadButton),
    /// A gamepad button went up.
    GamepadRelease(GamepadId, GamepadButton),
    /// A gamepad axis changed (sticks -1..1 with Y up, triggers 0..1).
    GamepadAxis(GamepadId, GamepadAxis, f32),
    /// Everything held is released (window focus lost).
    ReleaseAll,
}

impl InputCommand {
    /// Applies the event to the device state. Visible to gameplay at the next `PreUpdate`.
    ///
    /// ```
    /// use kyanite_input::prelude::*;
    /// let (mut keyboard, mut mouse, mut gamepads) = (Keyboard::default(), Mouse::default(), Gamepads::default());
    /// InputCommand::MouseScroll(kyanite_math::Vec2::Y).apply(&mut keyboard, &mut mouse, &mut gamepads);
    /// mouse.begin_frame();
    /// assert_eq!(mouse.scroll_delta().y, 1.0);
    /// ```
    pub fn apply(&self, keyboard: &mut Keyboard, mouse: &mut Mouse, gamepads: &mut Gamepads) {
        match *self {
            InputCommand::KeyPress(key) => keyboard.press(key),
            InputCommand::KeyRelease(key) => keyboard.release(key),
            InputCommand::MousePress(button) => mouse.press(button),
            InputCommand::MouseRelease(button) => mouse.release(button),
            InputCommand::MouseMoveTo(position) => mouse.move_cursor_to(position),
            InputCommand::MouseMotion(motion) => mouse.add_motion(motion),
            InputCommand::MouseScroll(lines) => mouse.add_scroll(lines),
            InputCommand::GamepadConnect(pad) => gamepads.connect(pad),
            InputCommand::GamepadDisconnect(pad) => gamepads.disconnect(pad),
            InputCommand::GamepadPress(pad, button) => gamepads.press(pad, button),
            InputCommand::GamepadRelease(pad, button) => gamepads.release(pad, button),
            InputCommand::GamepadAxis(pad, axis, value) => gamepads.set_axis(pad, axis, value),
            InputCommand::ReleaseAll => {
                keyboard.release_all();
                mouse.release_all();
            }
        }
    }

    /// Applies the event to the [`Keyboard`], [`Mouse`] and [`Gamepads`] resources of a world
    /// (what platforms and XR runners call between frames). Does nothing if `InputPlugin` is missing.
    ///
    /// ```
    /// use kyanite_app::prelude::*;
    /// use kyanite_input::prelude::*;
    /// let mut app = App::new();
    /// app.add_plugin(InputPlugin);
    /// InputCommand::KeyPress(KeyCode::Escape).apply_to_world(app.world_mut());
    /// app.update();
    /// assert!(app.world().resource::<Keyboard>().just_pressed(KeyCode::Escape));
    /// ```
    pub fn apply_to_world(&self, world: &mut World) {
        if !(world.contains_resource::<Keyboard>()
            && world.contains_resource::<Mouse>()
            && world.contains_resource::<Gamepads>())
        {
            return;
        }
        world.resource_scope(|world, mut keyboard: Mut<Keyboard>| {
            world.resource_scope(|world, mut mouse: Mut<Mouse>| {
                let mut gamepads = world.resource_mut::<Gamepads>();
                self.apply(&mut keyboard, &mut mouse, &mut gamepads);
            });
        });
    }
}
