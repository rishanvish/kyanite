//! Keyboard translation: winit physical keys to `kyanite_input::KeyCode` (pure functions).

use kyanite_input::{InputCommand, KeyCode};
use winit::event::ElementState;
use winit::keyboard::{KeyCode as Winit, PhysicalKey};

/// Translates a winit key code. Keys Kyanite does not name (media keys, numpad except Enter...)
/// return `None`.
///
/// ```
/// use kyanite_platform::translate::key_code_from_winit;
/// assert_eq!(key_code_from_winit(winit::keyboard::KeyCode::KeyW), Some(kyanite_input::KeyCode::W));
/// assert_eq!(key_code_from_winit(winit::keyboard::KeyCode::AudioVolumeUp), None);
/// ```
pub fn key_code_from_winit(key: Winit) -> Option<KeyCode> {
    Some(match key {
        Winit::KeyA => KeyCode::A,
        Winit::KeyB => KeyCode::B,
        Winit::KeyC => KeyCode::C,
        Winit::KeyD => KeyCode::D,
        Winit::KeyE => KeyCode::E,
        Winit::KeyF => KeyCode::F,
        Winit::KeyG => KeyCode::G,
        Winit::KeyH => KeyCode::H,
        Winit::KeyI => KeyCode::I,
        Winit::KeyJ => KeyCode::J,
        Winit::KeyK => KeyCode::K,
        Winit::KeyL => KeyCode::L,
        Winit::KeyM => KeyCode::M,
        Winit::KeyN => KeyCode::N,
        Winit::KeyO => KeyCode::O,
        Winit::KeyP => KeyCode::P,
        Winit::KeyQ => KeyCode::Q,
        Winit::KeyR => KeyCode::R,
        Winit::KeyS => KeyCode::S,
        Winit::KeyT => KeyCode::T,
        Winit::KeyU => KeyCode::U,
        Winit::KeyV => KeyCode::V,
        Winit::KeyW => KeyCode::W,
        Winit::KeyX => KeyCode::X,
        Winit::KeyY => KeyCode::Y,
        Winit::KeyZ => KeyCode::Z,
        Winit::Digit0 => KeyCode::Digit0,
        Winit::Digit1 => KeyCode::Digit1,
        Winit::Digit2 => KeyCode::Digit2,
        Winit::Digit3 => KeyCode::Digit3,
        Winit::Digit4 => KeyCode::Digit4,
        Winit::Digit5 => KeyCode::Digit5,
        Winit::Digit6 => KeyCode::Digit6,
        Winit::Digit7 => KeyCode::Digit7,
        Winit::Digit8 => KeyCode::Digit8,
        Winit::Digit9 => KeyCode::Digit9,
        Winit::ArrowUp => KeyCode::ArrowUp,
        Winit::ArrowDown => KeyCode::ArrowDown,
        Winit::ArrowLeft => KeyCode::ArrowLeft,
        Winit::ArrowRight => KeyCode::ArrowRight,
        Winit::Space => KeyCode::Space,
        Winit::Enter => KeyCode::Enter,
        Winit::Escape => KeyCode::Escape,
        Winit::Tab => KeyCode::Tab,
        Winit::Backspace => KeyCode::Backspace,
        Winit::ShiftLeft => KeyCode::ShiftLeft,
        Winit::ShiftRight => KeyCode::ShiftRight,
        Winit::ControlLeft => KeyCode::ControlLeft,
        Winit::ControlRight => KeyCode::ControlRight,
        Winit::AltLeft => KeyCode::AltLeft,
        Winit::AltRight => KeyCode::AltRight,
        Winit::F1 => KeyCode::F1,
        Winit::F2 => KeyCode::F2,
        Winit::F3 => KeyCode::F3,
        Winit::F4 => KeyCode::F4,
        Winit::F5 => KeyCode::F5,
        Winit::F6 => KeyCode::F6,
        Winit::F7 => KeyCode::F7,
        Winit::F8 => KeyCode::F8,
        Winit::F9 => KeyCode::F9,
        Winit::F10 => KeyCode::F10,
        Winit::F11 => KeyCode::F11,
        Winit::F12 => KeyCode::F12,
        Winit::Minus => KeyCode::Minus,
        Winit::Equal => KeyCode::Equal,
        Winit::BracketLeft => KeyCode::BracketLeft,
        Winit::BracketRight => KeyCode::BracketRight,
        Winit::Backslash => KeyCode::Backslash,
        Winit::Semicolon => KeyCode::Semicolon,
        Winit::Quote => KeyCode::Quote,
        Winit::Comma => KeyCode::Comma,
        Winit::Period => KeyCode::Period,
        Winit::Slash => KeyCode::Slash,
        Winit::Backquote => KeyCode::Backquote,
        Winit::Delete => KeyCode::Delete,
        Winit::Insert => KeyCode::Insert,
        Winit::Home => KeyCode::Home,
        Winit::End => KeyCode::End,
        Winit::PageUp => KeyCode::PageUp,
        Winit::PageDown => KeyCode::PageDown,
        Winit::CapsLock => KeyCode::CapsLock,
        Winit::NumpadEnter => KeyCode::Enter,
        _ => return None,
    })
}

/// The input command for a winit keyboard event. OS key repeats and unknown keys give `None`.
///
/// ```
/// use kyanite_platform::translate::keyboard_command;
/// use winit::{event::ElementState, keyboard::{KeyCode, PhysicalKey}};
/// let command = keyboard_command(PhysicalKey::Code(KeyCode::Space), ElementState::Pressed, false);
/// assert_eq!(command, Some(kyanite_input::InputCommand::KeyPress(kyanite_input::KeyCode::Space)));
/// ```
pub fn keyboard_command(
    physical_key: PhysicalKey,
    state: ElementState,
    repeat: bool,
) -> Option<InputCommand> {
    if repeat {
        return None;
    }
    let PhysicalKey::Code(code) = physical_key else { return None };
    let key = key_code_from_winit(code)?;
    Some(match state {
        ElementState::Pressed => InputCommand::KeyPress(key),
        ElementState::Released => InputCommand::KeyRelease(key),
    })
}
