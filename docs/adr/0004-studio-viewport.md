# 0004 — Kyanite Studio viewport

- Status: Accepted (2026-12-03) — research: [`docs/research/05`](../research/05-editor-tauri-frontend.md)

## Context
The Studio is a Tauri app (webview UI); the engine renders with wgpu on a native surface.

## Options (measured on Windows, WebView2, 1280×720 RGBA)
| Option | Result |
|---|---|
| (a) wgpu surface under a transparent webview, same window | works on Windows at 60 fps (Vulkan and DX12); documented for macOS; Linux only X11, fragile |
| (b) native child window over the webview | Tauri multi-window APIs unstable; z-order issues |
| (c) separate engine process streaming frames | WebView2 SharedBuffer 2.5–3.4 ms/frame, localhost WebSocket 5–7 ms, Tauri Channel 24–27 ms |
| (d) WebGPU in the webview (engine in WASM) | works in WebView2; unknown in WebKitGTK; duplicates the engine build |

## Decision
- **Edit mode**: option (a) on Windows and macOS. Mouse/keyboard over the viewport area are captured in
  HTML and forwarded through IPC.
- **Play mode, and Linux**: option (c): the game runs in its own process (the editor survives a crash)
  and streams frames: WebView2 SharedBuffer on Windows, binary WebSocket elsewhere.
- A setting forces (c) everywhere (fallback for driver issues, e.g. reported AMD RDNA4 transparency bug).

## Consequences
Two viewport paths to maintain; cross-process shared memory unverified (test in the Studio wave).
