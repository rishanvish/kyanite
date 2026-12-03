# AGENTS.md — working on the Kyanite engine

> Same content as `CLAUDE.md` (kept identical on purpose: Claude reads `CLAUDE.md`, Codex/ChatGPT read
> `AGENTS.md`). This file is for agents working **on the engine**. Games created with `kyanite new` get
> their own, different `AGENTS.md`.

## What Kyanite is

An AI-first Rust game engine for **small games**: flat PC games, PC VR (SteamVR/OpenXR) and Meta Quest
(standalone Android). Priorities, in order: **speed** (runtime and iteration), **reliability**,
**accessibility** (for humans and AI agents). Graphics fidelity last. Read
[`docs/adr/0001-ai-first-strategy.md`](docs/adr/0001-ai-first-strategy.md) first.

## Start a task

1. Read [`docs/ORCHESTRATION_LOG.md`](docs/ORCHESTRATION_LOG.md) (current state, owner's decisions) and
   [`docs/ROADMAP.md`](docs/ROADMAP.md) if present.
2. Find the crate by name (see the map below); read its `README.md`, then the `mod.rs` of the folder.
3. Work on `dev` or a `work/<topic>` branch. **Never push to `main`** (protected; the owner merges the
   `dev → main` PR).
4. Before committing, run the checks below. Say "not verified: <reason>" for anything you could not run.

## Commands

```
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
cargo xtask check-all          # file length, mod.rs purity, crate READMEs, crate-group layering
cargo run -p rename-engine -- <new-name> [--dry-run]   # rename the engine everywhere
```

## Crate map (`crates/<group>/<crate>`)

| Group | Crates | Role |
|---|---|---|
| foundation | `kyanite_core` | `KyError` + stable codes `KYnnnn` (catalog in `src/error/catalog/<domain>.rs`), `FrameClock`, `FixedTimestep` |
| | `kyanite_math` | glam 0.33 re-export, `Color`, `Degrees`/`Radians`, `Aabb` |
| | `kyanite_log` | `init_logging` (human/JSON), `FrameTimeStats` |
| runtime | `kyanite_ecs` | **the only door to the ECS** (bevy_ecs 0.20.1 curated re-export) |
| | `kyanite_app` | `App`, `Plugin`, schedules, `Time`, `ExitRequest`, `Runner`, `HeadlessRunner` |
| | `kyanite_input` | `Keyboard`, `Mouse`, `Gamepads`, **`InputActions`** (the gameplay way), `ScriptedInput` (headless tests) — no winit |
| | `kyanite_platform` | `WindowPlugin`/`WindowRunner` (winit 0.30), `PrimaryWindow` (raw handles for the renderer), `GamepadPlugin` (gilrs) |
| | `kyanite_assets` | `Handle<T>` (serialized as path), `AssetServer` (background + blocking), `Assets<T>`, loaders, hot reload |
| | `kyanite_scene` | `Transform` (JSON: position / rotation_degrees / scale), `GlobalTransform`, `ComponentRegistry`, JSON scenes and prefabs, schema export |

Planned crates and their state are listed in `docs/ORCHESTRATION_LOG.md` and `docs/ROADMAP.md`.
Layering (enforced): foundation ← runtime ← {graphics, simulation, network} ← audio, xr ← facade ← tooling.

## Conventions (non-negotiable)

- **Airy code**: one concept per file, aim < 250 lines, never > 400. `mod.rs` only declares and re-exports,
  with a short comment describing the folder. Every crate has a `README.md`.
- **Language**: code, identifiers, comments, commits, issues, PRs in English. Docs: English in `docs/`,
  French translation in `docs/fr/`.
- **Errors**: return `KyResult<T>`; create errors with `KyError::new(&codes::<domain>::<NAME>, detail)`.
  New error → add a `pub const` in the domain file of `kyanite_core/src/error/catalog/` and list it in `ALL`.
- **Docs**: every public item has a doc comment with a runnable example (`missing_docs` is on).
- **No `unsafe`** unless unavoidable, with `#[allow(unsafe_code)]` on the item and a `// SAFETY:` comment.
- **No allocation per frame** in hot paths. No `todo!()` / fake implementations: unimplemented = absent
  and listed in the roadmap.
- **One way to do each thing** in the gameplay API. No opaque macros.
- **Porting code from other engines** is allowed only from permissive licenses (MIT, Apache-2.0, BSD,
  zlib, ISC, CC0), never GPL/LGPL or proprietary engines; list it in `THIRD_PARTY_NOTICES.md` and add a
  `// Adapted from ...` header (decision D14).
- **Versions** are pinned in the root `Cargo.toml` `[workspace.dependencies]`; crates use `x.workspace = true`.
- **Deriving ECS traits inside engine crates**: add `use kyanite_ecs::bevy_ecs;` in the file
  (games get it from the prelude).

## Pitfalls

- The repo lives on an exFAT drive (E:) on the owner's machine: cargo warns that hard links fail; harmless.
- In shell heredocs, backslashes may be eaten: write files containing `\\` with an editor tool.
- wgpu, bevy_ecs and rapier break APIs often: their versions are pinned with `=`; upgrade deliberately.
- `World::entities().len()` counts more than your spawned entities in bevy_ecs 0.20 (resources are entities).

## Who owns what

| Area | Lead | Paths |
|---|---|---|
| VR, voice, Android VR build | Dev A (`@rishanvish`) | `crates/xr/`, `crates/audio/kyanite_voice/`, `apps/player_vr/`, `crates/tooling/kyanite_build/` |
| Low poly, rendering, simulation | Dev B (`@omega`, joining later) | `crates/graphics/`, `crates/simulation/` |
| Everything else | shared | |

Roles swap freely; `CODEOWNERS` only routes reviews.

## Decisions

Architecture decisions: [`docs/adr/`](docs/adr/README.md). Decisions taken during autonomous sessions:
[`docs/DECISIONS_AUTONOMES.md`](docs/DECISIONS_AUTONOMES.md). Studio vision (AI agents, dictation,
marketplace): [`docs/STUDIO_VISION.md`](docs/STUDIO_VISION.md).
