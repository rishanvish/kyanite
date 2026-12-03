# 0007 — Gameplay code: native Rust only (for now)

- Status: Accepted (2026-12-03)

## Context
Owner's decision: native Rust only during the foundations. Agents write Rust well and the compiler catches
their mistakes before running.

## Decision
- A game is a Rust crate depending on `kyanite`, with a `GamePlugin` adding systems to schedules.
  `use kyanite::prelude::*;` is the only import needed.
- Gameplay systems go in `FixedUpdate` (deterministic, 60 Hz) and read time through `Res<Time>`.
- No scripting language, no hot reload now. Roadmap: hot reload of gameplay code (dylib or WASM), then
  possibly a scripting layer, designed so `kyanite_studio_protocol` commands stay the integration surface.

## Consequences
Iteration speed depends on incremental compile time: dev profile optimizes dependencies at `opt-level=3`
and game crates at 1; a game crate should rebuild in seconds.
