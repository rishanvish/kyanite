//! winit → kyanite_input translation, tested without a display.
#![cfg(not(target_os = "android"))]

use kyanite_input::{InputCommand, KeyCode, MouseButton};
use kyanite_math::Vec2;
use kyanite_platform::translate::{
    PIXELS_PER_SCROLL_LINE, key_code_from_winit, keyboard_command, motion_command, mouse_button_command,
    scroll_command, window_event_command,
};
use winit::dpi::PhysicalPosition;
use winit::event::{ElementState, MouseButton as WinitButton, MouseScrollDelta, WindowEvent};
use winit::keyboard::{KeyCode as WinitKey, NativeKeyCode, PhysicalKey};

#[test]
fn every_named_key_maps() {
    let samples = [
        (WinitKey::KeyA, KeyCode::A),
        (WinitKey::KeyZ, KeyCode::Z),
        (WinitKey::Digit0, KeyCode::Digit0),
        (WinitKey::ArrowLeft, KeyCode::ArrowLeft),
        (WinitKey::Space, KeyCode::Space),
        (WinitKey::NumpadEnter, KeyCode::Enter),
        (WinitKey::ShiftRight, KeyCode::ShiftRight),
        (WinitKey::F12, KeyCode::F12),
        (WinitKey::Backquote, KeyCode::Backquote),
        (WinitKey::CapsLock, KeyCode::CapsLock),
    ];
    for (winit_key, expected) in samples {
        assert_eq!(key_code_from_winit(winit_key), Some(expected), "{winit_key:?}");
    }
    assert_eq!(key_code_from_winit(WinitKey::Numpad5), None);
}

#[test]
fn key_events_press_release_and_ignore_repeats_and_unidentified_keys() {
    let space = PhysicalKey::Code(WinitKey::Space);
    assert_eq!(
        keyboard_command(space, ElementState::Pressed, false),
        Some(InputCommand::KeyPress(KeyCode::Space))
    );
    assert_eq!(
        keyboard_command(space, ElementState::Released, false),
        Some(InputCommand::KeyRelease(KeyCode::Space))
    );
    assert_eq!(keyboard_command(space, ElementState::Pressed, true), None);
    let unidentified = PhysicalKey::Unidentified(NativeKeyCode::Unidentified);
    assert_eq!(keyboard_command(unidentified, ElementState::Pressed, false), None);
}

#[test]
fn mouse_events_translate() {
    assert_eq!(
        mouse_button_command(WinitButton::Middle, ElementState::Pressed),
        Some(InputCommand::MousePress(MouseButton::Middle))
    );
    assert_eq!(mouse_button_command(WinitButton::Other(7), ElementState::Pressed), None);
    let pixels = scroll_command(MouseScrollDelta::PixelDelta(PhysicalPosition::new(0.0, 80.0)));
    assert_eq!(pixels, InputCommand::MouseScroll(Vec2::new(0.0, 80.0 / PIXELS_PER_SCROLL_LINE)));
    assert_eq!(motion_command((1.5, 0.0)), InputCommand::MouseMotion(Vec2::new(1.5, 0.0)));
}

#[test]
fn window_events_without_input_give_nothing() {
    assert_eq!(window_event_command(&WindowEvent::CloseRequested), None);
    assert_eq!(window_event_command(&WindowEvent::Focused(false)), Some(InputCommand::ReleaseAll));
}
