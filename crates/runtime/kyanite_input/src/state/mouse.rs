//! `Mouse` resource.

use kyanite_ecs::bevy_ecs;
use kyanite_ecs::prelude::Resource;
use kyanite_math::Vec2;

use super::ButtonStates;
use crate::MouseButton;

/// State of the mouse for the current frame: cursor position, motion, wheel and buttons.
///
/// Positions are in **window pixels**, origin at the top-left corner, Y down.
/// `delta()` is raw device motion (works while the cursor is locked), in pixels-ish device units.
/// `scroll_delta()` is in lines (one wheel notch = 1.0), Y positive when scrolling up.
///
/// ```
/// use kyanite_input::prelude::*;
/// use kyanite_math::Vec2;
/// let mut mouse = Mouse::default();
/// mouse.move_cursor_to(Vec2::new(10.0, 20.0));
/// mouse.add_motion(Vec2::new(3.0, 0.0));
/// mouse.press(MouseButton::Left);
/// mouse.begin_frame(); // done by `InputPlugin` in `PreUpdate`
/// assert_eq!(mouse.position(), Vec2::new(10.0, 20.0));
/// assert_eq!(mouse.delta(), Vec2::new(3.0, 0.0));
/// assert!(mouse.just_pressed(MouseButton::Left));
/// ```
#[derive(Resource, Clone, Debug, Default)]
pub struct Mouse {
    buttons: ButtonStates<1>,
    live_position: Vec2,
    pending_delta: Vec2,
    pending_scroll: Vec2,
    position: Vec2,
    delta: Vec2,
    scroll_delta: Vec2,
}

impl Mouse {
    /// Cursor position in window pixels (top-left origin) at the start of this frame.
    ///
    /// ```
    /// assert_eq!(kyanite_input::Mouse::default().position(), kyanite_math::Vec2::ZERO);
    /// ```
    pub fn position(&self) -> Vec2 {
        self.position
    }

    /// Raw mouse motion accumulated since the previous frame.
    ///
    /// ```
    /// assert_eq!(kyanite_input::Mouse::default().delta(), kyanite_math::Vec2::ZERO);
    /// ```
    pub fn delta(&self) -> Vec2 {
        self.delta
    }

    /// Wheel scroll accumulated since the previous frame, in lines (Y positive = up).
    ///
    /// ```
    /// assert_eq!(kyanite_input::Mouse::default().scroll_delta(), kyanite_math::Vec2::ZERO);
    /// ```
    pub fn scroll_delta(&self) -> Vec2 {
        self.scroll_delta
    }

    /// Whether the button is held this frame.
    ///
    /// ```
    /// assert!(!kyanite_input::Mouse::default().is_pressed(kyanite_input::MouseButton::Left));
    /// ```
    pub fn is_pressed(&self, button: MouseButton) -> bool {
        self.buttons.is_pressed(button.index())
    }

    /// Whether the button went down since the previous frame.
    ///
    /// ```
    /// assert!(!kyanite_input::Mouse::default().just_pressed(kyanite_input::MouseButton::Left));
    /// ```
    pub fn just_pressed(&self, button: MouseButton) -> bool {
        self.buttons.just_pressed(button.index())
    }

    /// Whether the button went up since the previous frame.
    ///
    /// ```
    /// assert!(!kyanite_input::Mouse::default().just_released(kyanite_input::MouseButton::Left));
    /// ```
    pub fn just_released(&self, button: MouseButton) -> bool {
        self.buttons.just_released(button.index())
    }

    /// Raw input: a button went down.
    ///
    /// ```
    /// let mut mouse = kyanite_input::Mouse::default();
    /// mouse.press(kyanite_input::MouseButton::Right);
    /// ```
    pub fn press(&mut self, button: MouseButton) {
        self.buttons.press(button.index());
    }

    /// Raw input: a button went up.
    ///
    /// ```
    /// let mut mouse = kyanite_input::Mouse::default();
    /// mouse.release(kyanite_input::MouseButton::Right);
    /// ```
    pub fn release(&mut self, button: MouseButton) {
        self.buttons.release(button.index());
    }

    /// Raw input: releases every button (window focus lost).
    ///
    /// ```
    /// let mut mouse = kyanite_input::Mouse::default();
    /// mouse.release_all();
    /// ```
    pub fn release_all(&mut self) {
        self.buttons.release_all();
    }

    /// Raw input: the cursor moved to this window position (pixels, top-left origin).
    ///
    /// ```
    /// let mut mouse = kyanite_input::Mouse::default();
    /// mouse.move_cursor_to(kyanite_math::Vec2::new(5.0, 5.0));
    /// ```
    pub fn move_cursor_to(&mut self, position: Vec2) {
        self.live_position = position;
    }

    /// Raw input: relative device motion (adds up until the next frame).
    ///
    /// ```
    /// let mut mouse = kyanite_input::Mouse::default();
    /// mouse.add_motion(kyanite_math::Vec2::new(1.0, -1.0));
    /// ```
    pub fn add_motion(&mut self, motion: Vec2) {
        self.pending_delta += motion;
    }

    /// Raw input: wheel scroll in lines (adds up until the next frame).
    ///
    /// ```
    /// let mut mouse = kyanite_input::Mouse::default();
    /// mouse.add_scroll(kyanite_math::Vec2::new(0.0, 1.0));
    /// ```
    pub fn add_scroll(&mut self, lines: Vec2) {
        self.pending_scroll += lines;
    }

    /// Publishes raw input received since the previous frame. Run by `InputPlugin` in `PreUpdate`.
    ///
    /// ```
    /// let mut mouse = kyanite_input::Mouse::default();
    /// mouse.add_scroll(kyanite_math::Vec2::Y);
    /// mouse.begin_frame();
    /// assert_eq!(mouse.scroll_delta(), kyanite_math::Vec2::Y);
    /// mouse.begin_frame();
    /// assert_eq!(mouse.scroll_delta(), kyanite_math::Vec2::ZERO);
    /// ```
    pub fn begin_frame(&mut self) {
        self.buttons.begin_frame();
        self.position = self.live_position;
        self.delta = std::mem::take(&mut self.pending_delta);
        self.scroll_delta = std::mem::take(&mut self.pending_scroll);
    }
}
