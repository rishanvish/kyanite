# 0008 — OpenXR integration (PC VR and Meta Quest)

- Status: Accepted (2026-12-03) — research: [`docs/research/03`](../research/03-openxr-android-vr.md), spike [`06`](../research/06-spike-openxr-wgpu.md)

## Context
Targets: PC VR through SteamVR (OpenXR) and all Meta Quest headsets (2, 3, 3S, Pro) standalone.
One VR code path serves both (D8).

## Decision
- `openxr 0.22` (`loaded` feature: loader DLL / `.so` shipped with the app), `ash 0.38`, wgpu-hal 30.
- **Vulkan only**, via `XR_KHR_vulkan_enable2`: the runtime creates the Vulkan instance and device, wgpu
  wraps them (`Instance::from_raw`, `Adapter::device_from_raw`), swapchain images are wrapped with
  `create_texture_from_hal`. The setup code is ported (≈400 lines) from `bevy_mod_openxr`, not depended on.
- Stereo in one multiview pass from the start, two-pass fallback (ADR 0003). No foveated rendering in v1
  (`XR_FB_foveation` not exposed by wgpu); refresh rate via `XR_FB_display_refresh_rate` on Quest.
- Frame driving: one `Runner` per mode — window (`kyanite_platform`), XR (`kyanite_xr`), simulated headset
  (`kyanite_xr_sim`, keyboard/mouse, used in CI). If XR setup fails, a clear `KY5xxx` error is returned in
  under ~2 s and the app can fall back to the simulator.
- Quest 2 / Quest Pro: supported, but frozen at Horizon OS v213; Meta stops accepting new apps targeting
  them after December 2027 (per Meta docs read 2026-12). Limits documented in `docs/guides/android-vr.md`.

## Consequences
Medium risk on swapchain image layouts / queue sync between wgpu and the compositor (StardustXR had to fork
wgpu). The spike's findings are the reference implementation.
