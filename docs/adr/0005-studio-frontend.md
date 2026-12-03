# 0005 — Kyanite Studio frontend framework and i18n

- Status: Accepted (2026-12-03) — research: [`docs/research/05`](../research/05-editor-tauri-frontend.md)

## Decision
- Shell: Tauri `=2.13.0`, `tauri-build =2.8.0` (Tauri 3 alpha later).
- Frontend: **Leptos `=0.8.23`** in client-side mode, built with `trunk 0.22.2`; `wasm-bindgen =0.2.130`
  pinned in both `Cargo.toml` and `Trunk.toml`. Compared with Dioxus, Yew, Sycamore (built the same app
  with each): Leptos has the best maturity / size / AI-familiarity balance and works with plain Tauri.
- Tauri calls from WASM: small typed wrapper over `window.__TAURI__.core.invoke` with `serde-wasm-bindgen`.
- i18n: `leptos_i18n 0.6.4` (missing keys are compile errors), English default, French available.
- No JavaScript framework. Minimal HTML/CSS.

## Consequences
Linux CI needs `libwebkit2gtk-4.1-dev` and friends; Windows needs `rc.exe` on PATH. Leptos 0.9 migration expected.
