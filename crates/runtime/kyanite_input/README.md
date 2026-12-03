# kyanite_input

Platform-independent input (group `runtime`). Depends on `kyanite_core`, `kyanite_math`, `kyanite_log`,
`kyanite_ecs`, `kyanite_app`. **No windowing dependency**: the window platform, XR controllers and
scripts feed it.

- `src/codes/` — `KeyCode` (physical, US-QWERTY names), `MouseButton`, `GamepadButton`, `GamepadAxis`, `GamepadStick`.
- `src/state/` — `Keyboard`, `Mouse`, `Gamepads` resources; `ButtonStates` bit sets (no allocation per frame).
- `src/actions/` — `InputActions` + `Binding`: **the one way gameplay reads input**.
- `src/feed/` — `InputCommand` (raw event, serializable) and `ScriptedInput` (frame-indexed timeline).
- `src/plugin/` — `InputPlugin`; `InputSystems` sets in `PreUpdate`: `Feed` → `Publish` → `Actions`.

## Semantics

- Raw input may arrive at any time between frames; it is published once per frame in `PreUpdate`.
  During a frame every query returns the same value. A press + release between two frames still
  reports `just_pressed`, `is_pressed` and `just_released` for one frame (taps are never lost).
- `just_pressed` / `just_released` last exactly one **rendered** frame. `FixedUpdate` may run 0..n
  times per frame: read edges in `Update`, or store them yourself if a fixed step must consume them.
- `axis_2d` uses x right, **y up**; `KeysAxis2d` diagonals are normalized; sticks have a 0.15 radial
  dead zone; the sum of an action's axis bindings is clamped to length 1.
- Unknown action name → `false` / `Vec2::ZERO` and error `KY3101` logged once per name.
- `ScriptedInput` frame indices are `Time::frame_index()` values (first frame = 1); scripts load from
  JSON/RON (`{"commands":[[2,{"KeyPress":"Space"}]]}`).
- Gamepads: desktop backend is `kyanite_platform::GamepadPlugin` (gilrs); up to 8 slots.

```rust
use kyanite_app::prelude::*;
use kyanite_input::prelude::*;

fn bind_controls(mut actions: ResMut<InputActions>) {
    actions.bind("jump", Binding::Key(KeyCode::Space)).bind("move", Binding::wasd());
}
```
