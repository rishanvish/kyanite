# kyanite_ecs

ECS facade (group `runtime`). The rest of the engine and every game use the ECS **only** through this crate.

- `src/prelude.rs` — curated gameplay subset of `bevy_ecs` (`Component`, `Resource`, `Query`, `Commands`, ...).
- `src/engine.rs` — scheduling items for engine crates.
- `tests/derive_through_facade.rs` — proves `#[derive(Component)]` works with only the prelude imported.

Backend: `bevy_ecs` pinned to an exact version (see ADR 0002). Never expose other `bevy_ecs` items.
