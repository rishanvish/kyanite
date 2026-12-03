# kyanite_app

Application and main loop (group `runtime`). Depends on `kyanite_core`, `kyanite_ecs`, `kyanite_log`.

- `src/app/` — `App`: world, plugins, systems, `update()` (one frame) and `run()`.
- `src/plugin.rs` — `Plugin` trait.
- `src/schedules.rs` — frame order: `Startup`, `PreUpdate`, `FixedUpdate` (gameplay, 60 Hz, 0..n per frame), `Update`, `PostUpdate`, `Render`, `Last`.
- `src/time/` — `Time` resource: `delta_seconds()` is the fixed step inside `FixedUpdate`.
- `src/exit.rs` — `ExitRequest` resource, `AppExit`.
- `src/runner/` — `Runner` trait, `HeadlessRunner` (frames N / until exit / paced).

Window and XR runners are provided by `kyanite_platform` and `kyanite_xr`.
