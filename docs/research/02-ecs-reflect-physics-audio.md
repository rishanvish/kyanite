# R2 — ECS, reflection/serialization, scene format, physics, audio playback

Research subagent R2, 2026-12-03. Scope: pick the ECS, reflection/serialization approach, scene file format, physics crate and non-voice audio crate for Kyanite.

Legend: **[V]** verified here (how is stated), **[B]** believed (source given), **[?]** unknown.

Scratch projects: `E:\kyanite-toolchain\scratch\r2\` (`ecs_bevy`, `ecs_hecs`, `ecs_shipyard`, `facade_bevy`, `phys_rapier`, `audio_kira`, `audio_rodio`, `scene_serde`, `reflect_bevy`, `bench.sh`).
Host toolchain: rustc 1.99.1, 16 logical cores.

> **Measurement caveat (important).** While I measured, the machine was saturated by other agents: 36 cargo/rustc processes and 97–100 % CPU load. Wall-clock build times are therefore inflated and noisy, sometimes by 2–10x (for example, the same hecs incremental build took 0.37 s once and 15.5 s once). Use them only for **relative ordering** and re-measure on an idle machine.
> **E: is exFAT** [V: `Get-Volume`]. Cargo warns "hard linking files in the incremental compilation cache failed. copying files instead" on every incremental build. That slows incremental builds for every Kyanite developer who keeps `target/` on E:. **Recommendation: put `CARGO_TARGET_DIR` on an NTFS volume or a Windows Dev Drive (ReFS).**

---

## 0. Summary of recommendations

| Area | Pick | Exact version / features | Main reason |
|---|---|---|---|
| ECS | **bevy_ecs** (standalone) behind `kyanite_ecs` | `bevy_ecs = { version = "=0.20.1", default-features = false, features = ["std", "multi_threaded", "async_executor"] }` | Only option with change detection, a parallel scheduler, observers/hooks, relationships and commands all built in, and it is the best-maintained. Android build verified. |
| Reflection | **serde + schemars + a small Kyanite derive** (no bevy_reflect, no facet in v1) | `serde 1.0.229 (derive)`, `schemars 1.2.3` | One source of truth (Rust type → JSON Schema → editor inspector + validation). Cheapest to compile. AI-friendly. |
| Scene/prefab files | **Strict JSON + published JSON Schema** (`*.kscene.json`, `*.kprefab.json`) | `serde_json 1.0.154` | Every LLM writes JSON fluently. Errors give the best positions. Schema tooling works everywhere. Diffable with a deterministic writer. |
| Project/config files | TOML | `toml 1.2.3` | Flat key/value settings that humans edit (`kyanite.toml`). |
| RON | not used for scenes (optional for debug dumps) | `ron 0.12.3` | No schema ecosystem, enum/tag quirks (below). |
| Physics | **rapier3d** behind `kyanite_physics` | `rapier3d = { version = "=0.36.1", default-features = false, features = ["dim3", "f32", "std"] }`, plus `"parallel"` on desktop, plus `"enhanced-determinism"` only if lockstep or replay is needed | Pure Rust, standalone, Android build verified, uses glam 0.33 (same as bevy_math). avian3d needs Bevy's App. |
| Audio | **kira** behind `kyanite_audio` | `kira = { version = "=0.12.6", default-features = false, features = ["cpal", "ogg", "wav", "mp3", "flac"] }` | Real mixer: tracks, tweens, clocks, effects, and spatial tracks with a listener. Uses cpal 0.18 (same as rodio 0.23, so voice can share it). Android build verified. |
| cpal (shared with voice) | pin one version | `cpal = "0.18.2"` | kira (`^0.18.1`) and rodio (`^0.18.2`) both resolve to 0.18.2. |
| Math | `glam = { version = "0.33", features = ["mint", "serde"] }` | | rapier (via glamx 0.3.1) and bevy_math 0.20 use glam `^0.33`. kira's *public* API uses `mint`, so glam 0.33 → mint → kira works [V compiled and ran]. |

---

## 1. ECS

### 1.1 Candidates (crates.io API and `gh api`, 2026-12-03)

| Crate | Latest | Released | License | MSRV | Maintenance | Deps (normal, unique crates in tree) |
|---|---|---|---|---|---|---|
| bevy_ecs | 0.20.1 | 2026-10-28 | MIT OR Apache-2.0 | **1.95** | bevy repo: 50k stars, pushed today, 3.6k open issues (whole engine) | **73** [V cargo tree] |
| hecs | 0.11.2 | 2026-10-04 | MIT OR Apache-2.0 | 1.81 | 1.4k stars, pushed 2026-11-11, 34 issues. Slow cadence (0.10.5 2024-05 → 0.11.0 2026-01) | **12** [V] |
| shipyard | 0.11.5 | 2026-07-10 | MIT OR Apache-2.0 | – | 897 stars, pushed 2026-11-20, 7 issues, single maintainer | **21** [V] |
| sparsey | 0.13.4 | 2026-08-30 | MIT OR Apache-2.0 | – | 195 stars, 216 recent downloads; effectively a hobby project | small |
| flecs_ecs | 0.2.2 | 2025-11-17 | MIT | 1.88 | 346 stars, last push 2026-07. **Wraps the C library flecs (`flecs_ecs_sys` builds C)**, so it breaks the pure-Rust rule and needs a C toolchain for every target | – |
| evenio | 0.6.0 | 2024-05-19 | – | – | dormant; rejected | – |

Bevy release cadence for breaking minor versions [V crates.io]: 0.14 (2024-07), 0.15 (2024-11), 0.16 (2025-04), 0.17 (2025-09), 0.18 (2026-01), 0.19 (2026-06), 0.20 (2026-10). That is **about one breaking release every 4 months**.

### 1.2 Measured builds (Windows MSVC, dev profile `debug=1`, separate target dir per project, **saturated machine**)

Each test: 1M entities with `Pos`/`Vel`, plus an integrate system. bevy additionally runs a `Changed<Pos>` scan system in a chained `Schedule`.

| Project | Clean dev | Incremental dev (touch main.rs) | Clean release | Incr. release | Runtime (release, per frame, 1M entities) |
|---|---|---|---|---|---|
| bevy_ecs 0.20.1 | 77.2 s | 55.4 s (first), then 24.7 / 7.2 / 9.9 s | 109.4 s | 1.9 s | 3.34 ms (integrate **+ Changed scan** + scheduler) |
| hecs 0.11.2 | 11.7 s | 0.37 s (first), then 15.5 / 5.1 s (contention) | 7.1 s | 0.14 s | 1.47 ms (integrate only) |
| shipyard 0.11.5 | 13.8 s | 1.25 s | 36.3 s | 0.39 s | 4.05 ms (integrate via `world.run`) |

How to read this:
- Clean build cost is **roughly 6–7x higher for bevy_ecs** than for hecs. It is paid once per machine and target dir; CI caching and sccache reduce it.
- Incremental cost: bevy_ecs code is generic-heavy (`SystemParam`, `IntoSystem`), so editing gameplay code recompiles more. On an idle machine I *believe* this is low single-digit seconds for a small crate, but my numbers are too contaminated to state a figure. **Re-measure on an idle machine.**
- Runtime: all three are fast enough for "small games" by a wide margin. bevy's number includes a second system and change-tick bookkeeping, so it is not a like-for-like loss.
- Android: `cargo build --release --target aarch64-linux-android` with the NDK 29 clang linker (API 29) **succeeded for bevy_ecs, hecs, rapier3d and kira** [V]. Not run on a device, because none is connected.

### 1.3 Feature comparison (for gameplay written by an AI agent)

| Criterion | bevy_ecs | hecs | shipyard | flecs_ecs |
|---|---|---|---|---|
| Change detection | Built in: `Changed<T>`, `Added<T>`, `Ref<T>::is_changed`, per-system ticks | Manual `ChangeTracker<T>` helper (diff-based, user-driven) | Opt-in tracking (`track_insertion/modification`) | Built in (C) |
| Scheduler / parallelism | Automatic parallel scheduling from system param access; sets, ordering, run conditions, fixed timestep schedules | **None**: "a library, not a framework". Kyanite would write the scheduler | Workloads with automatic parallelism (rayon) | Pipelines, multithreaded |
| Events / observers / hooks | Events, Messages, Observers, component hooks, required components, built-in relationships (`ChildOf`/`Children`) | none | some | rich (relationships are a core feature) |
| Query ergonomics | Function systems `fn(q: Query<(&mut A, &B), With<C>>)`. Very well known to LLMs (large training corpus) | `world.query_mut::<(&mut A, &B)>()` in plain code; the simplest API | Views and `iter()` | C-flavoured builder API |
| API stability | **Breaks every ~4 months** | Very stable | Moderately stable | Bindings pre-1.0 |
| Derives required | `#[derive(Component)]`, `#[derive(Resource)]` | **None** (any `'static + Send + Sync` type is a component) | `#[derive(Component)]` | yes |
| Pure Rust | yes | yes | yes | **no (C)** |

### 1.4 `kyanite_ecs` facade feasibility

**bevy_ecs** (tested in `scratch\r2\facade_bevy`):
- A curated re-export (`pub use bevy_ecs::prelude::{Component, Query, Res, ...}`) works for types and functions.
- **Leak found [V]:** the `#[derive(Component)]` and `#[derive(Resource)]` macros expand to paths starting with `bevy_ecs::`. In a game crate that depends only on `kyanite_ecs`, the build fails with "cannot find module or crate `bevy_ecs`". The workaround I verified: `kyanite_ecs` adds `pub use bevy_ecs;`, and the game module adds `use kyanite_ecs::bevy_ecs;`. The clean fix is a Kyanite proc-macro crate (`kyanite_ecs_macros`) with its own `#[derive(kyanite::Component)]`. It emits the bevy `Component` impl through `::kyanite_ecs::__private::bevy_ecs` and, in the same pass, also emits `serde` + `schemars` derives and registration (see §2). That turns the leak into a feature: one derive per component.
- **Unavoidable leaks:** system signatures (`Query<...>`, `Res<T>`, `Commands`, `With`/`Changed` filters), compiler error messages (they will name `bevy_ecs::...` types and traits), and API churn whenever Kyanite upgrades bevy. Mitigations: pin `=0.20.1`, upgrade on Kyanite's schedule (at most twice a year), keep a "gameplay API" doc listing only the re-exported subset, and add a CI test that compiles sample games against the facade.
- A *full* hiding facade (Kyanite-owned `Query` types wrapping bevy) is possible but costly and would lose ergonomics. Not recommended.

**hecs**: the facade is trivially thin (no derives, plain `World`), but Kyanite would have to *write* the scheduler, change detection, events, hierarchy, commands and parallelism. That is the larger reliability risk.

### 1.5 ECS recommendation

**bevy_ecs 0.20.1 standalone**, `default-features = false`, features `std`, `multi_threaded`, `async_executor`. Do not use the `bevy_reflect` or `serialize` features (see §2). Pin it exactly.

Why: Reliability (priority 2) and Accessibility (priority 3) favor a battle-tested scheduler, change detection and hierarchy over hand-written ones. LLMs already know the bevy system style well. The compile-time cost (priority 1) is real but mostly a one-time clean build; the runtime is fine.

Fallback if idle-machine re-measurement shows incremental builds above ~3 s for a small game crate: **hecs 0.11.2** plus a Kyanite-written minimal scheduler. The facade design should keep that swap possible by never exposing bevy `World` internals (archetypes, ticks, `UnsafeWorldCell`).

Risks:
- MSRV 1.95, which forces a recent toolchain (fine: 1.99.1 is installed).
- Each upgrade costs about 1–3 days of facade migration.
- 73 crates in the supply chain.

---

## 2. Reflection for the editor inspector, and serialization

| Option | Version | Verified | Notes |
|---|---|---|---|
| bevy_reflect standalone | 0.20.1 (MSRV 1.95) | [V] builds and works: field iteration and `field_mut` + downcast ran. **45 crates, 36 s clean dev** (contended). API moved: `Struct` is now at `bevy_reflect::structs::Struct` (my first attempt failed; it is churn-prone) | Integrates with bevy_ecs (`ReflectComponent`, type registry). Its serde format is type-path-keyed maps (`"my_game::Health": (...)`): verbose, ties files to Rust paths, and has no JSON Schema story. Its optional glam dep is `^0.33`. |
| facet | 0.46.5 stable; **0.50.0-rc.7** (2026-08-20) in flight | [B GitHub README] | README warns that crates are "in various states of progress, buyer beware". No RON support. JSON Schema not clearly offered. Large version churn. **Reject for now**; revisit in 2027. |
| serde + schemars + own small trait | serde 1.0.229, schemars 1.2.3 (2026-10-12, MIT, 1.4k stars) | [V] `scene_serde`: 33 crates for serde + serde_json + ron + toml + schemars together, 28.6 s clean dev (contended). Schema generation worked (1.6 KB for the sample) | Doc comments become schema `description`s. `#[serde(deny_unknown_fields)]` plus schema gives strict validation. |

**Recommendation:** use no runtime reflection crate in v1. Kyanite's `#[derive(kyanite::Component)]` emits:
1. the bevy `Component` impl,
2. `serde::{Serialize, Deserialize}` with `deny_unknown_fields`,
3. `schemars::JsonSchema`,
4. a registration entry `ComponentInfo { type_name: "RigidBody", schema, to_json, from_json, insert_into(entity), read_from(entity) }`, registered with a static list via `inventory` or an explicit `app.register::<T>()` (explicit is more AI-friendly and avoids linker issues on Android).

The editor inspector then works purely on `serde_json::Value` plus the JSON Schema. It renders widgets from the schema (number, enum dropdown, vec3, asset path), and on edit does `from_json` → insert. One mechanism serves the inspector, scene IO, undo (JSON diffs), the AI tool API ("set component X on entity Y to {...}" validated by the same schema) and network snapshots later. Cost: JSON round-trip per edit, which is negligible for an editor.

---

## 3. Scene / prefab text format

I serialized the same scene (an entity with Transform, RigidBody and MeshRenderer; components as an internally tagged enum `#[serde(tag = "type")]`) with each format and fed each a typo (`mas` instead of `mass`) [V, `scene_serde`]:

| | JSON (serde_json 1.0.154) | RON (ron 0.12.3) | TOML (toml 1.2.3) |
|---|---|---|---|
| Typo error | `unknown field 'mas', expected 'kind' or 'mass' at line 1 column 115`: precise | `1:104-1:105: Unexpected field named 'mas' in 'Entity'`: **wrong type named** (the internally tagged enum confuses context) | Points at the **`[[entities.components]]` header line**, not the field |
| Tagged enums | natural (`"type": "RigidBody"`) | awkward: `(type: "RigidBody", ...)`, and it also silently accepted JSON-style `{"type": ...}` maps | works, but deep nesting becomes `[[entities.components]]` arrays of tables, which are hard to read and edit |
| Schema tooling | JSON Schema 2020-12 via schemars; VS Code and most editors validate natively with `"$schema"` | none standard | Taplo can use JSON Schema, but the nested scene shape is a poor fit |
| LLM fluency | highest | lower (Rust-specific syntax) | high for flat configs, poor for nested data |
| Comments | no (strict JSON) | yes | yes |

**Recommendation: strict JSON for scenes and prefabs**, plus a published JSON Schema generated from the Rust types at build time (`kyanite schema export`). Rules for diffability:
- Deterministic writer: fixed key order (struct order), entities sorted by stable id, 2-space indent, and a custom `serde_json::ser::Formatter` that keeps short numeric arrays (`[0.0, 1.0, 0.0]`) on one line. The default pretty printer puts each float on its own line (seen above), which hurts diffs.
- Stable string ids per entity (ULID), with `parent` as an id reference. No array-index references.
- First key `"$schema"` plus `"format_version": 1`. Migrations are keyed on `format_version`.
- `deny_unknown_fields` everywhere. Errors are reported as `file:line:col: message`, plus the JSON-pointer path, plus the expected fields.
- For comments, an optional `"note"` string field on entities (simpler than JSONC). Optionally *read* JSONC later; always *write* strict JSON.

Use **TOML** for `kyanite.toml` (project settings, flat). Use **RON** nowhere user-facing.

---

## 4. Physics

| | rapier3d | avian3d |
|---|---|---|
| Latest | 0.36.1 (2026-10-10 crates.io; changelog says 2026-10-04) | 0.8.0 (2026-10-20) |
| License | Apache-2.0 | MIT OR Apache-2.0 |
| Standalone? | **Yes** (plain sets + `PhysicsPipeline`; there is also a `PhysicsWorld` convenience wrapper since 0.33) | **No**: depends on `bevy ^0.20` (no default features, `std` + `bevy_log`), plus bevy_math/curve/transform_interpolation. It is a Bevy *plugin* that needs `bevy_app`. Using it would pull most of Bevy's non-render crates. Reject. |
| Math | glam 0.33 via `glamx 0.3.1` (migrated from nalgebra in 0.32; nalgebra 0.35 still used internally for SIMD and multibody) | glam via bevy_math 0.20 (0.33) |
| Determinism | `enhanced-determinism`: cross-platform bitwise reproducibility (libm-pinned transcendentals). Since 0.35 it is compatible with `parallel` (identical for any thread count). Incompatible with `simd8` [B CHANGELOG] | `enhanced-determinism` feature exists |
| Android | **[V]** release build for aarch64-linux-android linked (3.0 MB binary) | – |
| Build (contended) | 82 s clean dev, 74 s clean release, 70 crates; incremental 1–2 s | – |
| Runtime | **[V]** 1000 balls on a plane, `enhanced-determinism` on, no `parallel`: **1.99 ms/step** release (contended) | – |
| Maintenance | dimforge, 6.2k stars, pushed 2026-11-01, 124 issues. Breaking release every 1–3 months (0.30 → 0.36 in a year: `step()` now takes 13 args including `SoftBodySet` [V compile error]; 0.36 snapshots can't load older ones) | 3.3k stars, active |

**Recommendation: rapier3d =0.36.1** with features `["dim3", "f32", "std"]`. Add `"parallel"` on desktop only (rayon) after measuring, because Quest CPUs are weak and small scenes may not benefit. Add `"serde-serialize"` only if physics snapshots are needed, and `"enhanced-determinism"` only if you need replays or lockstep (the future authoritative-server plan does **not** require it, since the server is authoritative). Do not enable `simd8` together with determinism.

Hide all of it behind `kyanite_physics`: components `RigidBody`, `Collider`, `Joint` in the ECS, with sync systems. Never expose rapier handles. This shields the AI-facing API from rapier's frequent breaking releases.

Risks: API churn, and the large dependency set (nalgebra + simba + glamx + parry).

---

## 5. Audio playback (non-voice)

| | kira | rodio | oddio |
|---|---|---|---|
| Latest | 0.12.6 (2026-10-28), monthly patch releases | 0.23.0 (2026-10-11) | 0.7.4 (**2023-10**, dormant) |
| License | MIT OR Apache-2.0 | MIT OR Apache-2.0 | Apache-2.0/MIT |
| cpal | `^0.18.1`, optional, default backend | `^0.18.2` (features `playback`/`recording`) | none (bring your own) |
| Decoding | symphonia 0.6 (ogg/vorbis, wav, mp3, flac, aac, ...) | symphonia 0.5 or lewton/hound/claxon/minimp3 | none |
| Mixer | tracks, sub-tracks, send tracks, effects (filter, reverb, delay, compressor, ...), tweens, clocks, modulators | Player/Mixer queue | low-level |
| Spatial | `listener` + **spatial tracks**: `distances(min, max)`, `attenuation_function`, `spatialization_strength`; listener position and orientation are tweenable. No doppler or HRTF [V docs.rs + source] | `SpatialPlayer`: left/right ear distance gain only (rudimentary) [V source] | 3D spatial with doppler, but unmaintained |
| Public math types | `mint::Vector3` / `mint::Quaternion` (internally glam 0.34) | `[f32; 3]` | mint |
| Android | via cpal AAudio (cpal ≥ 0.16 uses `ndk::audio`, **min API 26**) [B cpal CHANGELOG]. **[V]** kira aarch64-android release build links | same cpal | – |
| Verified on Windows | **[V]** `AudioManager::<DefaultBackend>::new` opened the real device; listener + spatial sub-track created | not run | – |
| Build (contended) | 59 s clean dev, 50 crates | – | – |

**Recommendation: kira =0.12.6**, `default-features = false`, features `["cpal", "ogg", "wav", "mp3", "flac"]`. Add `"cpal-realtime"` for lower latency (it maps to cpal's `realtime` feature; on AAudio it requests low-latency mode, per cpal 0.18 notes). Avoid the default `cpal-realtime-dbus`, which pulls D-Bus on Linux, unless you want RT priority via rtkit.

**cpal alignment:** kira 0.12.6 → cpal 0.18.2 [V cargo tree]. Voice work should depend on `cpal = "0.18.2"` directly; both resolve to the same crate. cpal 0.18 had breaking changes (unified `Error`, streams no longer auto-start, so `play()` is required, MSRV 1.85), so voice code must target 0.18 APIs.

Minor duplication: kira pulls glam 0.34.3 while the rest of the engine uses glam 0.33.12 [V `cargo tree` reported both]. This is harmless, about one extra small crate to compile. Convert through `mint` (enable glam's `mint` feature).

Risks:
- No doppler or HRTF. VR may eventually want HRTF; a later option is a Steam Audio / custom HRTF effect inserted as a kira `Effect`.
- Quest runtime not verified on a device.
- kira is a single-maintainer project (tesselode), but it is active.

---

## 6. Serialization crate versions (crates.io, 2026-12-03)

| Crate | Latest stable | Released | License | Use |
|---|---|---|---|---|
| serde | 1.0.229 | 2026-07-18 | MIT OR Apache-2.0 | everywhere, `features = ["derive"]` |
| serde_json | 1.0.154 | 2026-10-11 | MIT OR Apache-2.0 | scenes, prefabs, editor ↔ AI tool protocol |
| schemars | 1.2.3 | 2026-10-12 | MIT | JSON Schema 2020-12 from types (add `preserve_order` for stable schema output) |
| toml | 1.2.3+spec-1.1.0 | 2026-11-25 | MIT OR Apache-2.0 | `kyanite.toml` |
| ron | 0.12.3 | 2026-10-28 | MIT OR Apache-2.0 | optional (debug dumps) |
| glam | 0.33.x (0.34.3 is latest) | – | MIT OR Apache-2.0 | stay on 0.33 to match rapier/glamx and bevy_math 0.20 |
| mint | 0.5 | – | MIT | glam ↔ kira bridge |

### Proposed `[workspace.dependencies]`

```toml
bevy_ecs   = { version = "=0.20.1", default-features = false, features = ["std", "multi_threaded", "async_executor"] }
rapier3d   = { version = "=0.36.1", default-features = false, features = ["dim3", "f32", "std"] }
kira       = { version = "=0.12.6", default-features = false, features = ["cpal", "cpal-realtime", "ogg", "wav", "mp3", "flac"] }
cpal       = "0.18.2"
glam       = { version = "0.33", features = ["mint", "serde"] }
mint       = "0.5"
serde      = { version = "1.0.229", features = ["derive"] }
serde_json = "1.0.154"
schemars   = { version = "1.2.3", features = ["preserve_order"] }
toml       = "1.2.3"
ron        = "0.12.3"   # optional
```

(I did not build `cpal-realtime` or `schemars/preserve_order`; their feature names come from the crates.io feature lists.)

---

## 7. Main risks and open doubts

1. **Build-time numbers are contaminated** by heavy parallel load. Re-run `E:\kyanite-toolchain\scratch\r2\bench.sh <project>` on an idle machine and an NTFS/Dev Drive target dir before finalising the bevy_ecs vs hecs choice.
2. **exFAT E: drive** disables incremental hard links. Move `target/` off exFAT.
3. **bevy_ecs churn** (about 4-month breaking releases) and the derive-macro path leak. Mitigate with a Kyanite derive macro and an exact pin.
4. **rapier churn** (breaking roughly every 1–3 months). Mitigate by hiding it fully behind `kyanite_physics`.
5. **Android runtime unverified** for bevy_ecs, rapier and kira (only cross-compiled and linked). kira/cpal on Quest needs API ≥ 26 (Quest is fine) and has no on-device test yet.
6. **Spatial audio** lacks doppler and HRTF (kira). This may matter for VR polish later.
7. facet may mature into a better reflection base (one derive for serde-like IO plus reflection). Revisit when it reaches 1.0.
