# 0003 — Rendering backend: wgpu with an N-view contract

- Status: Accepted (2026-12-03) — research: [`docs/research/01`](../research/01-rendering-stack.md)

## Context
Targets: flat PC, PC VR (SteamVR/OpenXR), Meta Quest (Android, Adreno). The standalone headset budget
(72–90 Hz on a mobile GPU) sizes the renderer. Headless screenshots must work without GPU in CI.

## Options
`wgpu` (Rust, Vulkan/DX12/Metal/WebGPU) vs raw `ash`/Vulkan (more control, far more code, no DX12/Metal)
vs OpenGL ES (dated, no multiview story in Rust).

## Decision
- `wgpu =30.0.2`, default features off, backends per platform: DX12 + Vulkan on Windows, Vulkan on
  Android, Metal on macOS. **VR always uses Vulkan** (ADR 0008). `winit =0.30.13`.
- Forward renderer, low-poly first (flat shading, vertex colors, untextured materials, fog, one
  directional light with a cheap shadow), instancing/batching from day one.
- **Contract with XR** (`kyanite_render::views`): the renderer draws *N views per frame*; each view gives
  its own view and projection matrices (provided from outside) and a target texture (array layer) that
  may come from an external swapchain. Stereo is drawn in one multiview pass when the device supports it,
  else two passes (fallback required: wgpu issue #8801 on Adreno).
- All wgpu usage stays inside `kyanite_render*` crates (wgpu breaks every ~3 months).
- Headless: render to texture + readback; software fallback = WARP (`force_fallback_adapter`) on Windows,
  Mesa lavapipe on Linux CI. Screenshot comparisons use a per-channel tolerance (±2/255).
- The renderer sits behind `kyanite_render`'s public API so a future high-end renderer can replace it.

## Consequences
Pinned versions; explicit present mode and backend selection; multiview fallback path to test.
