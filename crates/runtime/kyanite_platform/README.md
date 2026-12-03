# kyanite_platform

Desktop platform layer (group `runtime`): window + event loop (winit 0.30.13) and gamepads (gilrs).
Depends on `kyanite_core`, `kyanite_math`, `kyanite_log`, `kyanite_ecs`, `kyanite_app`, `kyanite_input`.
**Never depends on a render crate**: the renderer reads `PrimaryWindow::handle()`.

- `src/window/` — `WindowPlugin` (title, size in logical pixels, resizable, vsync), `PrimaryWindow`
  (`size_pixels`, `scale_factor`, `vsync`, `handle() -> Arc<dyn WindowHandleSource>`), messages
  `WindowResized`, `WindowCloseRequested`, `WindowFocusChanged`.
- `src/runner/` — `WindowRunner` (`kyanite_app::runner::Runner`): window created on `resumed`, one
  `app.update()` per event-loop iteration (`about_to_wait`), close → one last frame then
  `AppExit::Success`, `ExitRequest` honoured, window failure → `AppExit::Error` (`KY4101`).
- `src/translate/` — pure winit → `kyanite_input::InputCommand` functions (tested without a display).
- `src/gamepad/` — `GamepadPlugin`: polls gilrs in `PreUpdate` (`InputSystems::Feed`); backend failure
  logs `KY3102` and the game continues.

Focus loss releases every held key and button. Raw mouse motion comes from `DeviceEvent::MouseMotion`.

## Android

On `target_os = "android"` (Meta Quest) the XR runner drives frames: winit and gilrs are not compiled,
and only `WindowHandleSource` and the window messages exist. Checked with
`cargo check -p kyanite_platform --target aarch64-linux-android`.

## Manual smoke test

`cargo run -p kyanite_platform --example open_window` — opens a window, closes itself after 120 frames.
