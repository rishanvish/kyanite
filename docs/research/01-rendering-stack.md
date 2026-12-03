# 01 — Rendering / windowing / math / mesh-import stack

Research subagent R1 · 2026-12-03 · Host: Windows 10 19045, AMD RX 7700 XT (driver 26.11.2), rustc/cargo 1.99.1 stable.
Scratch code: `E:\kyanite-toolchain\scratch\r1\` (`stack/` = desktop tests, `android/` = Android cdylib, `web/` = wasm check).

Legend: **[V]** verified on this machine (how is stated) · **[S]** read in crate source / crates.io API / GitHub API · **[B]** believed from docs/issues, not reproduced · **[?]** unknown.

---

## 1. TL;DR recommendation

| Role | Crate | Pin | Why |
|---|---|---|---|
| GPU API | `wgpu` | `=30.0.2` | Only mature safe Rust API covering Vulkan (Win/Linux/Android/Quest), DX12, Metal, WebGPU/WebGL. Multiview + MSAA-array + HAL interop for OpenXR all present. |
| Windowing | `winit` | `=0.30.13` | Latest stable; uses `raw-window-handle 0.6` like wgpu 30; Android via `android-activity 0.6`. 0.31 is still beta. |
| Window handle | `raw-window-handle` | `0.6.2` (transitive, do not depend directly) | Unified across wgpu 30 + winit 0.30 (verified, single copy in tree). |
| Math | `glam` | `=0.34.3`, features `bytemuck`, `serde` | Fast SIMD, zero deps by default; projections now live in `glam::camera`. |
| Pod casting | `bytemuck` | `1.25` + `derive` | Standard for vertex/uniform uploads. |
| glTF import (editor/import tool only) | `gltf` | `=1.4.1` | De-facto standard; slow release cadence but repo active (fix-panics PR merged 2026-05). |
| Screenshot output | `png` | `=0.18.1` | 5 small deps (flate2/miniz/fdeflate/crc32fast/bitflags). Don't pull `image` into the runtime. |
| Blocking on futures | `pollster` | `1.0.3` | For adapter/device requests on native. |
| Text (later) | `glyphon 0.12` (wgpu 30) on `cosmic-text 0.19`, or `fontdue 0.9.5` for a minimal atlas | — | See §8. |

Proven: a mutually compatible set that builds and runs (window clear, headless MSAA render+readback+PNG, single-pass stereo multiview with MSAA arrays) on Windows; links an Android arm64 `.so` (NDK r29); `cargo check` passes for `wasm32-unknown-unknown`.

---

## 2. Version facts (crates.io API, queried 2026-12-03) [S]

| Crate | Latest stable | Released | License | MSRV | Notes |
|---|---|---|---|---|---|
| wgpu (+ wgpu-core/hal/types, naga) | 30.0.2 | 2026-11-12 | MIT OR Apache-2.0 | 1.87 | repo pushed today; ~1400 open issues (huge project) |
| winit | 0.30.13 | 2026-03-02 (crate metadata updated 2026-10-24 due to 0.31.0-beta.4) | Apache-2.0 | 1.70 | 0.31.0-beta.4 2026-10-24 (MSRV 1.86, rwh 0.6 only, `winit-android`) |
| raw-window-handle | 0.6.2 | 2024-05-17 | MIT/Apache/Zlib | — | stable, no churn |
| android-activity | 0.6.1 | 2026-03-24 | — | — | used by winit 0.30 on Android |
| glam | 0.34.3 | 2026-11-08 | MIT OR Apache-2.0 | 1.85 | 12 open issues, very active |
| mint | 0.5.9 | 2022-02-02 | MIT | — | dormant but stable interop crate |
| gltf | 1.4.1 | 2024-05-10 | MIT OR Apache-2.0 | 1.61 | last commit 2026-05-11, 91 open issues, 648★ |
| easy-gltf | 1.1.5 | 2025-03-29 | MIT/Apache | — | 35★, thin wrapper over `gltf` |
| image | 0.25.10 | 2026-03-10 | MIT OR Apache-2.0 | — | default features pull rayon + all formats |
| png | 0.18.1 | 2026-02-14 | MIT OR Apache-2.0 | — | — |
| bytemuck | 1.25.2 | 2026-07-19 | — | — | — |
| pollster | 1.0.3 | 2026-11-18 | — | — | — |
| glyphon | 0.12.0 | 2026-07-09 | MIT/Apache/Zlib | — | depends on wgpu ^30, cosmic-text ^0.19 |
| cosmic-text | 0.19.0 | 2026-04-22 | — | — | — |
| fontdue | 0.9.5 | 2026-10-19 | — | — | pure CPU rasterizer, no GPU dep |
| openxr (for later) | 0.22.0 | 2026-09-17 | — | — | has `mint` feature |

**wgpu major-release cadence** [S]: 23.0 (2024-10-30), 24 (2025-01-15), 25 (2025-04-10), 26 (2025-07-10), 27 (2025-10-01), 28 (2025-12-18), 29 (2026-03-19), 30 (2026-07-01) → **a breaking major every ~3 months**. wgpu 31 is plausibly imminent (Dec 2026/Jan 2027).

---

## 3. Build & run results on this machine [V]

All builds with `CARGO_TARGET_DIR=E:\kyanite-toolchain\scratch\target`, dev profile with `[profile.dev.package."*"] opt-level = 2`. Note: several other subagents were compiling concurrently, so absolute times are noisy (pessimistic).

### 3.1 Compile times

| Build | Time |
|---|---|
| Cold build of wgpu 30 + glam + gltf + png + pollster (headless bin) | ~3 min 42 s (failed at final crate on my API errors; deps done) |
| + winit 0.30.13 and the rest (window bin) | +1 min 46 s |
| Incremental rebuild after touching one bin (headless / window) | **4.0 s / 5.3 s** |
| `cargo check --target aarch64-linux-android` (wgpu vulkan-only + winit native-activity) | 46.6 s cold |
| `cargo build --target aarch64-linux-android` (cdylib, NDK r29 clang linker, API 32) | 53 s → 89.7 MB debug `.so` |
| `cargo check --target wasm32-unknown-unknown` (wgpu `webgpu`+`webgl`) | 1 min 25 s cold |

Dependency count for the desktop test crate: 139 unique normal-dep crates. Debug exe sizes: 9.1 MB (headless), 8.1 MB (window).
Note: the `aarch64-linux-android` and `wasm32-unknown-unknown` rust-std were **not** actually installed despite the brief; I ran `rustup target add aarch64-linux-android wasm32-unknown-unknown` (additive). NDK 29.0.14206865 finished unzipping during this research; linking worked with `CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=<ndk>\toolchains\llvm\prebuilt\windows-x86_64\bin\aarch64-linux-android32-clang.cmd`. The `.so` was not run (no device).

### 3.2 Windowed clear (`stack/src/bin/window.rs`, winit 0.30 `ApplicationHandler` + wgpu surface)

| Backend | Init → first configure | First frame | 120 frames | Present mode (default config) |
|---|---|---|---|---|
| default (all backends → picked Vulkan) | 1.0 s typical; outliers 7.5 s and 21 s | +30–170 ms | 80–93 ms (0.67–0.77 ms/frame) | Immediate |
| `WGPU_BACKEND=vulkan` | 0.69 s | +0.14 s | 99 ms (0.82 ms/frame) | Immediate |
| `WGPU_BACKEND=dx12` | 0.94 s | +0.09 s | 65 ms (0.54 ms/frame) | Mailbox |
| `WGPU_BACKEND=gl` | 0.79 s | +0.05 s | 3.97 s (33 ms/frame) | Fifo |

Observations: (a) instance init with *all* backends showed multi-second outliers (likely GL/WGL + Vulkan layer probing under machine load; root cause **[?]**). → Engine should **choose backends explicitly** (Vulkan or DX12 on Windows, never GL by default) and log adapter + init time. (b) `get_default_config` gives Immediate (tearing) on Vulkan/AMD — engine must set `present_mode` explicitly (Fifo for VSync, Mailbox if available). (c) An *empty* `WGPU_BACKEND=` env var makes wgpu enable zero backends → `FailedToCreateSurfaceForAnyBackend` — engine should not use `from_env` blindly or should report this clearly.

### 3.3 Headless render-to-texture + readback + PNG (`stack/src/bin/headless.rs`)

4x MSAA triangle → resolve → `copy_texture_to_buffer` → `map_async` → `png` encode.

| Adapter | `force_fallback_adapter` | Init | 100 frames + readback | MULTIVIEW feature |
|---|---|---|---|---|
| Vulkan, RX 7700 XT | false | 0.13–2.0 s | 19–36 ms (0.2–0.4 ms/frame) | yes |
| **DX12 WARP "Microsoft Basic Render Driver" (CPU)** | **true** | 1.7 s | 141 ms (1.4 ms/frame) | **no** |
| GL, RX 7700 XT | — (`backend=gl`) | 2.4 s | 90 ms | yes |

- **`force_fallback_adapter: true` finds WARP on this Windows machine** (only the DX12 backend exposes a `Cpu` device here; Vulkan has no CPU ICD installed).
- GPU vs WARP PNG diff: identical except 2116 edge pixels differing by **max 1/255** (MSAA resolve rounding) → screenshot tests need a per-channel tolerance (≥2) or a small mismatched-pixel budget, never exact byte equality across adapters.
- Adapter list seen: Vulkan/AMD (mv=true), DX12/AMD (mv=**false**: DX12 multiview not implemented in wgpu, issue #4282), DX12/WARP (mv=false), GL/AMD.

### 3.4 Single-pass stereo multiview (`stack/src/bin/multiview.rs`) — Vulkan/AMD

2-layer `D2Array` target, `multiview_mask = Some(0b11)` on both pipeline and render pass, WGSL `@builtin(view_index)` shifts the triangle per eye, readback both layers.
Result: layer 0 red on the left only, layer 1 blue on the right only — **correct with 1x and with 4x MSAA** (`Features::MULTISAMPLE_ARRAY`, added after wgpu issue #8565 closed 2025-12-05). Adapter reports `SELECTIVE_MULTIVIEW=true`, `max_multiview_view_count=6`.

---

## 4. wgpu 30 details relevant to Kyanite

### 4.1 Backends [S]
Default features: `std, parking_lot, dx12, metal, gles, vulkan, wgsl, webgpu`. Other: `webgl`, `spirv`, `glsl`, `naga-ir`, `static-dxc`, `vulkan-portability`, `angle`, `serde`, `trace`, `noop`.
Recommendation: disable defaults and enable per target (keeps compile time down):
- Windows: `dx12`, `vulkan` (Vulkan needed for SteamVR/OpenXR Vulkan path and multiview; DX12 as fallback + WARP for CI).
- Linux: `vulkan` (+ `gles` optional).
- macOS: `metal`.
- Android/Quest: `vulkan` only (Quest 2/3/3S/Pro are Vulkan 1.1+; GLES not needed).
- Web: `webgpu` (+ `webgl` if WebGL2 fallback is wanted — needs `compatible_surface`).

### 4.2 API changes noticed in 29→30 that bit the test code [V]
- `InstanceDescriptor` now has a `display` field; use `InstanceDescriptor::new_with_display_handle(Box::new(event_loop.owned_display_handle()))` or `new_without_display_handle()` (+ `_from_env`).
- `Surface::get_current_texture()` returns enum `CurrentSurfaceTexture { Success, Suboptimal, Timeout, Occluded, … }`; presenting is `queue.present(surface_texture)` (no `SurfaceTexture::present`).
- `BufferSlice::get_mapped_range()` returns `Result<BufferView, MapRangeError>`.
- `device.poll(PollType::wait_indefinitely())`; `RenderPipelineDescriptor`/`RenderPassDescriptor` have `multiview_mask: Option<NonZeroU32>`.
- `create_texture_from_hal` gained an `initial_state: TextureUses` argument (v30 changelog); `dispatch` → `dispatch_workgroups`; `TextureUsages::TRANSIENT` → `TRANSIENT_ATTACHMENT`.
→ Each wgpu major costs real migration work; wrap wgpu behind the engine's own thin renderer API so only one crate changes.

### 4.3 Multiview / stereo status [S][V]
- `Features::MULTIVIEW`: Vulkan, Metal, DX12 (doc says DX12; **on this machine DX12 adapter reports false** — #4282 "Implement Multiview on DX12" still open), GL (web only).
- `Features::SELECTIVE_MULTIVIEW` (partial masks): Vulkan, DX12. `Features::MULTISAMPLE_ARRAY`: Vulkan, Metal.
- Open issues in tracking issue #9873: #8333 "Multiview pipelines on vulkan have hidden instance limit" (maxMultiviewInstanceIndex), #9620 partial-mask uninitialized memory, #11148 Intel Arc multiview+MSAA readback zero, #11051 load/store ops on masked layers, #8645 DX12 tests on Arc.
- **Quest/Adreno**: VK_KHR_multiview is core in Vulkan 1.1 and supported on Adreno 650/740 [B]. Not tested (no device). Relevant open Quest issues: #8801 "draw_indexed_indirect silently fails on Quest 3/2 (Adreno 740/650)" (open since 2026-01), #10621 Adreno X1-85 struct-by-value miscompile; wgpu keeps merging Adreno/Mali workarounds (#10991, #11133, Nov 2026) → Android driver bugs are an active, not solved, area.

### 4.4 External images / OpenXR interop [S]
All pieces needed for an OpenXR Vulkan path exist in wgpu 30 / wgpu-hal 30:
- `wgpu_hal::vulkan::Instance::from_raw(entry, ash::Instance, api_version, android_sdk_version, …)` — wrap a VkInstance created via `xrCreateVulkanInstanceKHR`.
- `Instance::expose_adapter(vk::PhysicalDevice)` + `Adapter::device_from_raw(ash::Device, …, enabled_extensions, features, limits, family, queue)` + `required_device_extensions(features)` — create the VkDevice via `xrCreateVulkanDeviceKHR` with wgpu's required extensions.
- `wgpu::Instance::from_hal`, `create_adapter_from_hal`, `Adapter::create_device_from_hal`.
- `wgpu_hal::vulkan::Device::texture_from_raw(vk::Image, desc, drop_callback, TextureMemory::External)` → `wgpu::Device::create_texture_from_hal::<Vulkan>(hal_tex, &desc, initial_state)` per swapchain image (2-layer array for multiview).
- `vulkan::Queue::add_wait_semaphore` (new in 30) for external sync.
Uses `ash 0.38`; the `openxr` 0.22 crate exposes raw handles, so no ash version coupling is required [B]. Reference implementation in the wild: crate `nightshade` (`src/xr/context.rs`) keeps `Vec<wgpu::Texture>` wrapped from an OpenXR Vulkan swapchain [B, not reviewed in depth].
DX12/OpenXR interop: not investigated; SteamVR on Windows supports Vulkan, so a single Vulkan XR path covers PC + Quest.

### 4.5 Web [V partially]
`cargo check --target wasm32-unknown-unknown` passes with `wgpu {webgpu, webgl}` + winit 0.30 + glam; `wgpu::util::new_instance_with_webgpu_detection` exists. Not run in a browser. Relevant to the Tauri/WASM editor frontend only if the editor viewport renders in the webview — that's an architecture decision for another report.

---

## 5. Software fallback for headless CI screenshots

| Option | Ubuntu runner | Windows runner | macOS runner | Notes |
|---|---|---|---|---|
| wgpu + **Mesa lavapipe** (Vulkan, CPU) | **Yes** [B: wgpu's own CI on `ubuntu-26.04` downloads Mesa 26.2.6 from `gfx-rs/ci-build` and points `VK_DRIVER_FILES` at `libvulkan_lvp.so`; distro `mesa-vulkan-drivers` also ships lavapipe] | possible (wgpu CI installs Mesa on Windows too) | via Vulkan SDK/MoltenVK only | lavapipe supports multiview → can test stereo path in CI [B] |
| wgpu + **WARP** (DX12, `force_fallback_adapter: true`) | n/a | **Yes** — verified locally that WARP is found and renders identically (±1) [V]; wgpu CI additionally installs a newer WARP DLL (`cargo xtask install-warp`) next to the test binary [S] | n/a | no MULTIVIEW on WARP [V]; wgpu notes Windows CI hosts sometimes stall (issue #9248) |
| wgpu + **Metal on GitHub macOS runner** | — | — | **Yes** [B: wgpu runs its GPU tests on `macos-26` runners; source comments mention the "paravirtualized CI environment"] | not a CPU fallback, but a working GPU in CI |
| llvmpipe (GL) | yes | — | — | GL backend; less relevant |
| Pure-Rust CPU rasterizer (`euc` 0.5.3, last release 2021; `tiny-skia` 0.12 is 2D only) | always | always | always | would be a second renderer to maintain → reject |

**Recommendation**: golden-image CI on **ubuntu + lavapipe (Vulkan)** as the primary, deterministic job (pin a Mesa version; easiest: copy wgpu's `install-mesa` action approach). Optional Windows job with `force_fallback_adapter` (WARP). The engine should expose `Renderer::new_headless(AdapterChoice::Software)` mapping to `force_fallback_adapter: true` and fail with an actionable error ("no software adapter: install Mesa lavapipe (Linux) / WARP is built into Windows") when none is found. Compare images with a tolerance (see §3.3).

---

## 6. winit

- 0.30.13 [S]: features `rwh_06` (default), `x11`, `wayland`, `android-native-activity`, `android-game-activity`, `serde`, `mint`. Uses `android-activity ^0.6` and `ndk ^0.9` on Android. Same `raw-window-handle 0.6.2` as wgpu 30 — `cargo tree -i raw-window-handle` shows one copy used by wgpu, wgpu-core, wgpu-hal, wgpu-types and winit [V].
- Android: `android_main(app: AndroidApp)` + `EventLoop::builder().with_android_app(app)` compiled and linked for aarch64 [V]. Use `android-native-activity` for Quest (no Java/Gradle GameActivity needed; Meta's OpenXR samples are NativeActivity-based [B]). On Quest, rendering goes to OpenXR swapchains, not a winit surface; winit only provides lifecycle/input — could later be replaced by `android-activity` directly if winit gets in the way.
- 0.31: beta.4 (2026-10-24), rwh 0.6 only, new `winit-android` crate. API changes again (trait-based windows). **Do not adopt betas**; plan a migration once 0.31.0 is stable (risk: wgpu/glyphon/egui ecosystem moves to 0.31 at different speeds).

## 7. Math: glam (+ mint?)

- glam 0.34.3, default `std, all-types`. Useful features: `bytemuck` (Pod/Zeroable on vectors/matrices — verified `bytemuck::bytes_of(&Mat4)` compiles), `serde`, `mint-05` (interop), `libm` (deterministic cross-platform float functions — consider for networking determinism later), `scalar-math` (disable SIMD, also for determinism).
- **Breaking in 0.34** [V]: `Mat4::perspective_rh`, `look_at_*`, `orthographic_*` etc. were removed; use `glam::camera::rh::proj::directx::perspective(...)` (wgpu NDC = DirectX convention: z ∈ [0,1], y up) and `glam::camera::rh::view::look_at(...)`. MSRV jumped to 1.85.
- `mint`: only useful at boundaries (openxr crate has a `mint` feature; winit too). Not needed in the core; enable `glam/mint-05` only in the XR crate if it simplifies conversions.

## 8. Mesh import: gltf vs alternatives

- `gltf` 1.4.1: full glTF 2.0 + KHR extensions behind features (`KHR_lights_punctual`, `KHR_materials_unlit`, `KHR_texture_transform`, `KHR_materials_emissive_strength`, …), `import` (resolves buffers/images; pulls `image` with only `jpeg`+`png` [V], plus `base64`, `urlencoding`), `utils` (accessor readers), `names`, `extras`. Released 2024-05 but repo had commits in 2026-05 (panic fixes) — **slow but maintained**; no realistic alternative (`easy-gltf` 35★ wraps `gltf`; `bevy_gltf` is Bevy-only; `three-d-asset` drags a framework).
- Recommendation: use `gltf` **only in the editor/import pipeline** (convert to Kyanite's own baked mesh format for the runtime — faster loads, no `image`/JSON parsing at runtime, smaller Quest APK). Features: `default-features = false, features = ["import", "utils", "names", "extras", "KHR_materials_unlit", "KHR_texture_transform", "KHR_lights_punctual", "KHR_materials_emissive_strength"]`. Risk: malformed files can panic — wrap import in `catch_unwind` + clear error.

## 9. Screenshot output: png vs image
`png 0.18.1`: deps = flate2, miniz_oxide, fdeflate, crc32fast, bitflags (+adler2, cfg-if) [V via cargo tree]. Verified writing RGBA8 PNG. `image 0.25` default features pull `rayon` and ~15 codecs → only use `image` (with `default-features = false, features = ["png","jpeg"]`) in the asset pipeline where gltf already brings it.

## 10. Text (candidates only)
- `glyphon 0.12` — wgpu 30 text renderer over `cosmic-text 0.19` (shaping, bidi, font fallback). Locked to wgpu major: each wgpu bump waits for glyphon (glyphon 0.12 shipped 2026-07-09, 8 days after wgpu 30.0.0 on 2026-07-01).
- `fontdue 0.9.5` — tiny pure-Rust rasterizer + simple layout; build our own glyph atlas; no shaping (fine for Latin UI, weak for complex scripts).
- `cosmic-text` alone + own atlas — middle ground.
Lean: fontdue for an early debug/HUD overlay (zero coupling to wgpu version), glyphon/cosmic-text when real UI/i18n is needed.

---

## 11. Workspace `Cargo.toml` proposal

```toml
[workspace.dependencies]
wgpu = { version = "=30.0.2", default-features = false, features = ["std", "parking_lot", "wgsl"] }
# per-target backends are added in the renderer crate (see below)
winit = { version = "=0.30.13", default-features = false, features = ["rwh_06"] }
glam = { version = "=0.34.3", features = ["bytemuck", "serde"] }
bytemuck = { version = "1.25", features = ["derive"] }
pollster = "1.0.3"
png = "=0.18.1"
gltf = { version = "=1.4.1", default-features = false, features = ["import", "utils", "names", "extras", "KHR_materials_unlit", "KHR_texture_transform", "KHR_lights_punctual", "KHR_materials_emissive_strength"] }
# later: openxr = "0.22", glyphon = "0.12" or fontdue = "0.9.5"

# in kyanite-render/Cargo.toml
[target.'cfg(windows)'.dependencies]
wgpu = { workspace = true, features = ["dx12", "vulkan"] }
[target.'cfg(target_os = "linux")'.dependencies]
wgpu = { workspace = true, features = ["vulkan"] }
winit = { workspace = true, features = ["x11", "wayland", "wayland-dlopen"] }
[target.'cfg(target_os = "macos")'.dependencies]
wgpu = { workspace = true, features = ["metal"] }
[target.'cfg(target_os = "android")'.dependencies]
wgpu = { workspace = true, features = ["vulkan"] }
winit = { workspace = true, features = ["android-native-activity"] }
[target.'cfg(target_arch = "wasm32")'.dependencies]
wgpu = { workspace = true, features = ["webgpu"] }

[profile.dev.package."*"]
opt-level = 2   # deps optimized, own code fast to rebuild (measured 4–5 s incremental)
```
Exact pins (`=`) are deliberate: wgpu/glam both ship breaking changes frequently; upgrade as a dedicated, tested PR. Commit `Cargo.lock`. MSRV of the set: 1.87 (wgpu); toolchain on host is 1.99.1.
Linux winit features above are untested here (built only on Windows/Android/wasm).

## 12. Engine-design implications (from what broke or surprised)
1. Explicit backend selection + logged adapter info and init time; never rely on all-backend probing (multi-second outliers seen).
2. Explicit `present_mode` (default config gave tearing `Immediate`).
3. Handle every `CurrentSurfaceTexture` variant (Timeout/Occluded/Outdated/Lost) without panicking — reconfigure or skip frame.
4. Readback: honour `COPY_BYTES_PER_ROW_ALIGNMENT` (256) row padding (done in test).
5. Feature-gate stereo: request `MULTIVIEW` (+ `MULTISAMPLE_ARRAY` if MSAA) and fall back to two passes if missing (DX12, WARP report no multiview).
6. Screenshot tests compare with tolerance.

## 13. Risks
| Risk | Severity | Mitigation |
|---|---|---|
| wgpu breaking major every ~3 months (29→30 changed surface acquire/present, instance descriptor, mapped range, from_hal) | High (iteration cost) | Single `kyanite-render` crate owns all wgpu calls; pin exact; upgrade quarterly at most |
| Multiview/Adreno bugs on Quest (draw_indexed_indirect #8801, instance limit #8333, Adreno miscompiles) — untested here | High for VR | Early on-device smoke test on a Quest; avoid indirect draws on Android initially; keep a two-pass fallback |
| OpenXR via wgpu-hal raw-handle APIs is `unsafe` and changes between majors (e.g. `initial_state` arg in 30) | Medium | Isolate in `kyanite-xr`; follow nightshade/other references; test with SteamVR (Vulkan) on this PC first |
| DX12 has no multiview in wgpu | Low | Use Vulkan for PC VR (SteamVR supports it) |
| winit 0.31 migration pending | Medium | Stay on 0.30.13 until 0.31 stable and wgpu ecosystem follows |
| gltf crate slow releases / panics on bad input | Low–Medium | Editor-only use, `catch_unwind`, own baked format at runtime |
| glam 0.34 removed projection methods; future churn | Low | Pin; wrap camera math in engine helpers |
| CI GPU-less rendering differences (±1 LSB) & Windows CI host stalls | Low | Tolerance compare; Linux lavapipe as primary golden job |
| Debug Android `.so` is 90 MB | Low | Release + strip + LTO for APKs (size to be measured by build/packaging research) |

## 14. Unknowns / not done
- No run on a Quest, Linux, or macOS; lavapipe/macOS-runner claims are from wgpu's CI config, not executed by me.
- Cause of the 7.5 s / 21 s windowed-init outliers (machine was under heavy parallel compile load).
- OpenXR swapchain wrapping not prototyped (only the APIs were located in source).
- WebGPU not run in a browser.

Sources: crates.io API; GitHub API for gfx-rs/wgpu (releases v30.0.0 notes, issues #9873, #4282, #8333, #8565, #8571, #8801, #9620, #10621, #11148, `.github/workflows/ci.yml`, `.github/actions/install-mesa`, `install-warp`), rust-windowing/winit, gltf-rs/gltf, bitshifter/glam-rs (CHANGELOG in crate source); crate sources of wgpu 30.0.2 / wgpu-types / wgpu-hal / naga / glam 0.34.3 in the local cargo registry; [nightshade xr/context.rs](https://docs.rs/crate/nightshade/0.13.4/source/src/xr/context.rs); [Meta mobile OpenXR swapchains](https://developers.meta.com/horizon/documentation/native/android/mobile-openxr-swapchains/).
