//! `Gamepads` resource and `GamepadId`.

use kyanite_ecs::bevy_ecs;
use kyanite_ecs::prelude::Resource;
use kyanite_math::Vec2;

use super::ButtonStates;
use crate::{GamepadAxis, GamepadButton, GamepadStick};

/// Identifies one gamepad slot (`0..Gamepads::MAX`). Slots are assigned by the backend
/// (gilrs on desktop, the XR runtime, or scripted input).
///
/// ```
/// let first = kyanite_input::GamepadId(0);
/// assert_eq!(first.0, 0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub struct GamepadId(pub u8);

#[derive(Clone, Copy, Debug, Default)]
struct GamepadSlot {
    connected: bool,
    buttons: ButtonStates<1>,
    live_axes: [f32; GamepadAxis::COUNT],
    axes: [f32; GamepadAxis::COUNT],
}

/// State of every connected gamepad for the current frame. Gameplay should prefer
/// [`crate::InputActions`], which merges keyboard, mouse and gamepads.
///
/// Fed by `kyanite_platform::GamepadPlugin` (gilrs) on desktop, by XR controllers, or by
/// [`crate::ScriptedInput`] in tests. Inputs for an id outside `0..MAX` are ignored.
///
/// ```
/// use kyanite_input::prelude::*;
/// let pad = GamepadId(0);
/// let mut gamepads = Gamepads::default();
/// gamepads.connect(pad);
/// gamepads.press(pad, GamepadButton::South);
/// gamepads.set_axis(pad, GamepadAxis::LeftStickX, 0.5);
/// gamepads.begin_frame(); // done by `InputPlugin` in `PreUpdate`
/// assert!(gamepads.just_pressed(pad, GamepadButton::South));
/// assert_eq!(gamepads.stick(pad, GamepadStick::Left).x, 0.5);
/// assert_eq!(gamepads.connected().count(), 1);
/// ```
#[derive(Resource, Clone, Debug, Default)]
pub struct Gamepads {
    slots: [GamepadSlot; Gamepads::MAX],
}

impl Gamepads {
    /// Maximum number of simultaneous gamepads.
    ///
    /// ```
    /// assert_eq!(kyanite_input::Gamepads::MAX, 8);
    /// ```
    pub const MAX: usize = 8;

    /// Ids of the connected gamepads, in slot order.
    ///
    /// ```
    /// assert_eq!(kyanite_input::Gamepads::default().connected().count(), 0);
    /// ```
    pub fn connected(&self) -> impl Iterator<Item = GamepadId> + '_ {
        (0..Self::MAX).filter(|index| self.slots[*index].connected).map(|index| GamepadId(index as u8))
    }

    /// Whether this gamepad is connected.
    ///
    /// ```
    /// assert!(!kyanite_input::Gamepads::default().is_connected(kyanite_input::GamepadId(0)));
    /// ```
    pub fn is_connected(&self, id: GamepadId) -> bool {
        self.slot(id).is_some_and(|slot| slot.connected)
    }

    /// Whether the button is held on this gamepad this frame.
    ///
    /// ```
    /// use kyanite_input::*;
    /// assert!(!Gamepads::default().is_pressed(GamepadId(0), GamepadButton::South));
    /// ```
    pub fn is_pressed(&self, id: GamepadId, button: GamepadButton) -> bool {
        self.slot(id).is_some_and(|slot| slot.buttons.is_pressed(button.index()))
    }

    /// Whether the button went down on this gamepad since the previous frame.
    ///
    /// ```
    /// use kyanite_input::*;
    /// assert!(!Gamepads::default().just_pressed(GamepadId(0), GamepadButton::South));
    /// ```
    pub fn just_pressed(&self, id: GamepadId, button: GamepadButton) -> bool {
        self.slot(id).is_some_and(|slot| slot.buttons.just_pressed(button.index()))
    }

    /// Whether the button went up on this gamepad since the previous frame.
    ///
    /// ```
    /// use kyanite_input::*;
    /// assert!(!Gamepads::default().just_released(GamepadId(0), GamepadButton::South));
    /// ```
    pub fn just_released(&self, id: GamepadId, button: GamepadButton) -> bool {
        self.slot(id).is_some_and(|slot| slot.buttons.just_released(button.index()))
    }

    /// Value of an axis this frame (0 when disconnected).
    ///
    /// ```
    /// use kyanite_input::*;
    /// assert_eq!(Gamepads::default().axis(GamepadId(0), GamepadAxis::LeftTrigger), 0.0);
    /// ```
    pub fn axis(&self, id: GamepadId, axis: GamepadAxis) -> f32 {
        self.slot(id).map_or(0.0, |slot| slot.axes[axis.index()])
    }

    /// A stick as a vector (x right, **y up**), without dead zone.
    ///
    /// ```
    /// use kyanite_input::*;
    /// assert_eq!(Gamepads::default().stick(GamepadId(0), GamepadStick::Left), kyanite_math::Vec2::ZERO);
    /// ```
    pub fn stick(&self, id: GamepadId, stick: GamepadStick) -> Vec2 {
        let (x, y) = stick.axes();
        Vec2::new(self.axis(id, x), self.axis(id, y))
    }

    /// Raw input: a gamepad was plugged in.
    ///
    /// ```
    /// let mut gamepads = kyanite_input::Gamepads::default();
    /// gamepads.connect(kyanite_input::GamepadId(1));
    /// assert!(gamepads.is_connected(kyanite_input::GamepadId(1)));
    /// ```
    pub fn connect(&mut self, id: GamepadId) {
        if let Some(slot) = self.slot_mut(id) {
            slot.connected = true;
        }
    }

    /// Raw input: a gamepad was unplugged. Its buttons are released and its axes reset.
    ///
    /// ```
    /// let mut gamepads = kyanite_input::Gamepads::default();
    /// gamepads.connect(kyanite_input::GamepadId(1));
    /// gamepads.disconnect(kyanite_input::GamepadId(1));
    /// assert!(!gamepads.is_connected(kyanite_input::GamepadId(1)));
    /// ```
    pub fn disconnect(&mut self, id: GamepadId) {
        if let Some(slot) = self.slot_mut(id) {
            slot.connected = false;
            slot.buttons.release_all();
            slot.live_axes = [0.0; GamepadAxis::COUNT];
        }
    }

    /// Raw input: a button went down. Connects the gamepad if needed.
    ///
    /// ```
    /// use kyanite_input::*;
    /// let mut gamepads = Gamepads::default();
    /// gamepads.press(GamepadId(0), GamepadButton::Start);
    /// ```
    pub fn press(&mut self, id: GamepadId, button: GamepadButton) {
        if let Some(slot) = self.slot_mut(id) {
            slot.connected = true;
            slot.buttons.press(button.index());
        }
    }

    /// Raw input: a button went up.
    ///
    /// ```
    /// use kyanite_input::*;
    /// let mut gamepads = Gamepads::default();
    /// gamepads.release(GamepadId(0), GamepadButton::Start);
    /// ```
    pub fn release(&mut self, id: GamepadId, button: GamepadButton) {
        if let Some(slot) = self.slot_mut(id) {
            slot.buttons.release(button.index());
        }
    }

    /// Raw input: an axis changed. Values are clamped to `-1..=1`. Connects the gamepad if needed.
    ///
    /// ```
    /// use kyanite_input::*;
    /// let mut gamepads = Gamepads::default();
    /// gamepads.set_axis(GamepadId(0), GamepadAxis::RightTrigger, 2.0);
    /// gamepads.begin_frame();
    /// assert_eq!(gamepads.axis(GamepadId(0), GamepadAxis::RightTrigger), 1.0);
    /// ```
    pub fn set_axis(&mut self, id: GamepadId, axis: GamepadAxis, value: f32) {
        if let Some(slot) = self.slot_mut(id) {
            slot.connected = true;
            slot.live_axes[axis.index()] = if value.is_finite() { value.clamp(-1.0, 1.0) } else { 0.0 };
        }
    }

    /// Publishes raw input received since the previous frame. Run by `InputPlugin` in `PreUpdate`.
    ///
    /// ```
    /// let mut gamepads = kyanite_input::Gamepads::default();
    /// gamepads.begin_frame();
    /// ```
    pub fn begin_frame(&mut self) {
        for slot in &mut self.slots {
            slot.buttons.begin_frame();
            slot.axes = slot.live_axes;
        }
    }

    fn slot(&self, id: GamepadId) -> Option<&GamepadSlot> {
        self.slots.get(usize::from(id.0))
    }

    fn slot_mut(&mut self, id: GamepadId) -> Option<&mut GamepadSlot> {
        self.slots.get_mut(usize::from(id.0))
    }
}
