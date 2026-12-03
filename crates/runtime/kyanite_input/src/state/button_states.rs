//! `ButtonStates`: pressed / just pressed / just released for a fixed set of buttons, as bit sets.

/// Frame-stable button state for up to `64 * WORDS` buttons, without any allocation.
///
/// Raw events ([`ButtonStates::press`], [`ButtonStates::release`]) change the *live* state and
/// accumulate edges. [`ButtonStates::begin_frame`] (run once per frame in `PreUpdate`) publishes
/// them: during the frame, queries return the same answer however often they are asked.
/// A press and release that both happen between two frames still reports `just_pressed`,
/// `is_pressed` and `just_released` for that frame, so short taps are never lost.
///
/// ```
/// use kyanite_input::ButtonStates;
/// let mut buttons = ButtonStates::<1>::default();
/// buttons.press(3);
/// buttons.begin_frame();
/// assert!(buttons.is_pressed(3) && buttons.just_pressed(3));
/// buttons.begin_frame();
/// assert!(buttons.is_pressed(3) && !buttons.just_pressed(3));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ButtonStates<const WORDS: usize> {
    live: [u64; WORDS],
    pending_pressed: [u64; WORDS],
    pending_released: [u64; WORDS],
    pressed: [u64; WORDS],
    just_pressed: [u64; WORDS],
    just_released: [u64; WORDS],
}

impl<const WORDS: usize> Default for ButtonStates<WORDS> {
    fn default() -> Self {
        let empty = [0; WORDS];
        Self {
            live: empty,
            pending_pressed: empty,
            pending_released: empty,
            pressed: empty,
            just_pressed: empty,
            just_released: empty,
        }
    }
}

impl<const WORDS: usize> ButtonStates<WORDS> {
    /// Raw event: the button went down. Repeated presses of a held button are ignored.
    ///
    /// ```
    /// let mut buttons = kyanite_input::ButtonStates::<1>::default();
    /// buttons.press(0);
    /// buttons.press(0);
    /// buttons.begin_frame();
    /// assert!(buttons.just_pressed(0));
    /// ```
    pub fn press(&mut self, index: usize) {
        let (word, bit) = Self::locate(index);
        if self.live[word] & bit == 0 {
            self.live[word] |= bit;
            self.pending_pressed[word] |= bit;
        }
    }

    /// Raw event: the button went up. Releasing a button that is not held is ignored.
    ///
    /// ```
    /// let mut buttons = kyanite_input::ButtonStates::<1>::default();
    /// buttons.release(0);
    /// buttons.begin_frame();
    /// assert!(!buttons.just_released(0));
    /// ```
    pub fn release(&mut self, index: usize) {
        let (word, bit) = Self::locate(index);
        if self.live[word] & bit != 0 {
            self.live[word] &= !bit;
            self.pending_released[word] |= bit;
        }
    }

    /// Releases every held button (e.g. when the window loses focus, to avoid stuck keys).
    ///
    /// ```
    /// let mut buttons = kyanite_input::ButtonStates::<1>::default();
    /// buttons.press(2);
    /// buttons.release_all();
    /// buttons.begin_frame();
    /// assert!(buttons.just_released(2));
    /// ```
    pub fn release_all(&mut self) {
        for word in 0..WORDS {
            self.pending_released[word] |= self.live[word];
            self.live[word] = 0;
        }
    }

    /// Publishes the events received since the previous call. Called once per frame.
    ///
    /// ```
    /// let mut buttons = kyanite_input::ButtonStates::<1>::default();
    /// buttons.press(1);
    /// buttons.release(1);
    /// buttons.begin_frame();
    /// assert!(buttons.just_pressed(1) && buttons.is_pressed(1) && buttons.just_released(1));
    /// buttons.begin_frame();
    /// assert!(!buttons.is_pressed(1));
    /// ```
    pub fn begin_frame(&mut self) {
        for word in 0..WORDS {
            self.just_pressed[word] = self.pending_pressed[word];
            self.just_released[word] = self.pending_released[word];
            self.pressed[word] = self.live[word] | self.pending_pressed[word];
            self.pending_pressed[word] = 0;
            self.pending_released[word] = 0;
        }
    }

    /// Whether the button is held this frame.
    ///
    /// ```
    /// assert!(!kyanite_input::ButtonStates::<1>::default().is_pressed(0));
    /// ```
    pub fn is_pressed(&self, index: usize) -> bool {
        Self::test(&self.pressed, index)
    }

    /// Whether the button went down since the previous frame.
    ///
    /// ```
    /// assert!(!kyanite_input::ButtonStates::<1>::default().just_pressed(0));
    /// ```
    pub fn just_pressed(&self, index: usize) -> bool {
        Self::test(&self.just_pressed, index)
    }

    /// Whether the button went up since the previous frame.
    ///
    /// ```
    /// assert!(!kyanite_input::ButtonStates::<1>::default().just_released(0));
    /// ```
    pub fn just_released(&self, index: usize) -> bool {
        Self::test(&self.just_released, index)
    }

    /// Whether any button is held this frame.
    ///
    /// ```
    /// assert!(!kyanite_input::ButtonStates::<2>::default().any_pressed());
    /// ```
    pub fn any_pressed(&self) -> bool {
        self.pressed.iter().any(|word| *word != 0)
    }

    fn test(words: &[u64; WORDS], index: usize) -> bool {
        let (word, bit) = Self::locate(index);
        words[word] & bit != 0
    }

    fn locate(index: usize) -> (usize, u64) {
        debug_assert!(index < WORDS * 64, "button index {index} out of range");
        (index / 64, 1u64 << (index % 64))
    }
}
