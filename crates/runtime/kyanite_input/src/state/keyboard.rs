//! `Keyboard` resource.

use kyanite_ecs::bevy_ecs;
use kyanite_ecs::prelude::Resource;

use super::ButtonStates;
use crate::KeyCode;

/// State of the keyboard for the current frame. Gameplay should prefer [`crate::InputActions`];
/// read keys directly only for debug shortcuts.
///
/// Platforms, XR and tests feed it with [`Keyboard::press`] / [`Keyboard::release`]
/// (or [`crate::InputCommand`]); the input plugin publishes the changes in `PreUpdate`.
///
/// ```
/// use kyanite_input::prelude::*;
/// let mut keyboard = Keyboard::default();
/// keyboard.press(KeyCode::Space);
/// keyboard.begin_frame(); // done by `InputPlugin` in `PreUpdate`
/// assert!(keyboard.just_pressed(KeyCode::Space));
/// assert!(keyboard.is_pressed(KeyCode::Space));
/// ```
#[derive(Resource, Clone, Debug, Default)]
pub struct Keyboard {
    keys: ButtonStates<2>,
}

impl Keyboard {
    /// Whether the key is held this frame.
    ///
    /// ```
    /// assert!(!kyanite_input::Keyboard::default().is_pressed(kyanite_input::KeyCode::W));
    /// ```
    pub fn is_pressed(&self, key: KeyCode) -> bool {
        self.keys.is_pressed(key.index())
    }

    /// Whether the key went down since the previous frame.
    ///
    /// ```
    /// assert!(!kyanite_input::Keyboard::default().just_pressed(kyanite_input::KeyCode::W));
    /// ```
    pub fn just_pressed(&self, key: KeyCode) -> bool {
        self.keys.just_pressed(key.index())
    }

    /// Whether the key went up since the previous frame.
    ///
    /// ```
    /// assert!(!kyanite_input::Keyboard::default().just_released(kyanite_input::KeyCode::W));
    /// ```
    pub fn just_released(&self, key: KeyCode) -> bool {
        self.keys.just_released(key.index())
    }

    /// Whether any key is held this frame.
    ///
    /// ```
    /// assert!(!kyanite_input::Keyboard::default().any_pressed());
    /// ```
    pub fn any_pressed(&self) -> bool {
        self.keys.any_pressed()
    }

    /// Raw input: the key went down (OS key repeats must not be forwarded).
    ///
    /// ```
    /// let mut keyboard = kyanite_input::Keyboard::default();
    /// keyboard.press(kyanite_input::KeyCode::A);
    /// ```
    pub fn press(&mut self, key: KeyCode) {
        self.keys.press(key.index());
    }

    /// Raw input: the key went up.
    ///
    /// ```
    /// let mut keyboard = kyanite_input::Keyboard::default();
    /// keyboard.release(kyanite_input::KeyCode::A);
    /// ```
    pub fn release(&mut self, key: KeyCode) {
        self.keys.release(key.index());
    }

    /// Raw input: releases every key (window focus lost).
    ///
    /// ```
    /// let mut keyboard = kyanite_input::Keyboard::default();
    /// keyboard.release_all();
    /// ```
    pub fn release_all(&mut self) {
        self.keys.release_all();
    }

    /// Publishes raw input received since the previous frame. Run by `InputPlugin` in `PreUpdate`;
    /// call it yourself only when driving a `Keyboard` outside an app.
    ///
    /// ```
    /// let mut keyboard = kyanite_input::Keyboard::default();
    /// keyboard.begin_frame();
    /// ```
    pub fn begin_frame(&mut self) {
        self.keys.begin_frame();
    }
}

#[cfg(test)]
mod tests {
    use super::Keyboard;
    use crate::KeyCode;

    #[test]
    fn every_key_fits_in_the_bit_set() {
        let mut keyboard = Keyboard::default();
        for key in KeyCode::ALL {
            keyboard.press(key);
        }
        keyboard.begin_frame();
        assert!(KeyCode::ALL.iter().all(|key| keyboard.just_pressed(*key)));
    }
}
