# 05 — Editor stack: Tauri, Rust/WASM frontend, 3D viewport, i18n

Research subagent R5, 2026-12-03. Labels used below: **[V]** = I checked it myself (crates.io API, GitHub API, crate source in `~/.cargo/registry`, or a build/run on this machine). **[B]** = I believe it from the source cited but did not check it. **[?]** = unknown.
Prototypes are in `E:\kyanite-toolchain\scratch\r5\` (`bench\` = frame transfer benchmark, `overlay\` = wgpu under a transparent webview, `fw\` = WASM framework size and compile-time test).
Test machine: Windows 10 19045, AMD RX 7700 XT, WebView2 runtime 158.0.4370.45, rustc 1.99.1.

---

## TL;DR recommendation

| Topic | Pick | Version to pin |
|---|---|---|
| Shell | Tauri 2 (stay off 3.0 alphas) | `tauri =2.13.0`, `tauri-build =2.8.0`, `tauri-cli 2.13.0` |
| Frontend | **Leptos 0.8, CSR mode, built with Trunk** | `leptos =0.8.23` (`features=["csr"]`), `trunk 0.22.2`, `wasm-bindgen =0.2.130` |
| Tauri bridge | A small hand-written `wasm-bindgen` extern on `window.__TAURI__.core.invoke` plus `serde-wasm-bindgen 0.6.5`, wrapped in one typed Rust module. Do not use `tauri-sys` (git-only, needs esbuild). | |
| Viewport (main) | **Option (a): wgpu renders directly into the Tauri window, with the webview made transparent on top.** Mouse and keyboard input are taken in HTML over the viewport area and forwarded by IPC. | wgpu 30 |
| Viewport (fallback, and for play-mode isolation) | **Option (c): the game runs in its own process and streams frames.** Windows uses the WebView2 SharedBuffer (shared memory, measured 2.5–3.3 ms per 720p frame). macOS and Linux use a localhost binary WebSocket (5–7 ms per 720p frame on Windows). | |
| i18n | **`leptos_i18n 0.6.4`**: keys are checked at compile time and locale files are JSON. Use `fluent-bundle 0.16` only if backend and frontend must share one catalog. | |
| CI | `windows-latest`, `macos-latest` and `ubuntu-22.04`/`24.04` can all build it. Linux needs `libwebkit2gtk-4.1-dev` and the other packages listed below. | |

---

## 1. Tauri

### Versions [V crates.io API, 2026-12-03]
| Crate | Latest stable | Date | Notes |
|---|---|---|---|
| `tauri` | 2.13.0 | 2026-11-28 | 3.0.0-alpha.6 exists (2026-11-06). Do not use it yet. |
| `tauri-build` | 2.8.0 | 2026-11-28 | |
| `tauri-cli` (`cargo tauri`) | 2.13.0 | 2026-11-28 | Not installed on this machine. Plain `cargo build` was enough for the prototypes. |
| `tauri-runtime-wry` | 2.13.0 | | Pinned `~2.13.0` by tauri |
| `wry` | 0.58.2 | 2026-11-26 | Uses `raw-window-handle ^0.6`, `webview2-com ^0.39`, `webkit2gtk ^3` (= the 4.1 API), `gtk ^0.19`, `objc2-web-kit ^0.3.2` |
| `tao` | 0.38.0 | 2026-11-24 | |
| `tauri-runtime-cef` | 3.0.0-alpha.7 | 2026-11-06 | **A CEF (Chromium) runtime is in progress for Tauri 3.** It would give the same Chromium engine on all three OSes, WebGPU on Linux included. Worth watching; it is alpha and has open Linux focus bugs (tauri#16351). |

Repo health [V gh API]: tauri-apps/tauri has 113k stars and 1,477 open issues, with a push today. Apache-2.0 OR MIT.

### Webview per OS
| OS | Engine | Notes |
|---|---|---|
| Windows | WebView2 (Chromium, evergreen) | Preinstalled on Windows 10 1803+ and Windows 11 [B tauri docs]. This machine runs **Edge/WebView2 158** [V]. WebGPU and WebGL2 both work, through ANGLE on D3D11 [V benchmark]. |
| macOS | WKWebView (system Safari version) | Needs 10.15+ [B tauri docs]. WebGPU is on by default from macOS 26 / Safari 26 [B web.dev, Apple forums]. Older macOS versions have no WebGPU in WKWebView. |
| Linux | WebKitGTK **4.1 API** (`libwebkit2gtk-4.1`), versions 2.4x–2.52 depending on distro | Tauri 2 requires 4.1, so Ubuntu 22.04 is the minimum [B]. WebGPU in WebKitGTK is **[?]**: an upstream "Enable WebGPU in OpenSource builds" landed in Jan 2026 (webkit bug 306223), but no GTK release note says it is on by default. There are known GPU/driver quirks (NVIDIA explicit sync, DMABUF renderer, AMD Skia) [B tauri "Linux graphics issues" page, block/buzz#2643]. |

### System dependencies and CI
- **Ubuntu (CI runner), from the official prerequisites page [B v2.tauri.app/start/prerequisites]:**
  `sudo apt-get update && sudo apt-get install -y libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev`
  If you build the engine with wgpu or winit in the same workspace, add `libx11-dev libxkbcommon-dev libwayland-dev` [B]. To *run* the editor in CI (e2e or smoke tests), add `xvfb` and wrap the command in `xvfb-run` [B].
- **Windows:** MSVC Build Tools ("Desktop development with C++") and WebView2 (already on the runners) [B]. **Pitfall [V]:** `tauri-build` → `tauri-winres` panics with *"Are you sure you have RC.EXE in your $PATH"* when cargo runs from a shell without the VS developer environment (this happened in Git Bash here). Fix: run inside a VS developer prompt, or set `RC=C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x64\rc.exe`. GitHub `windows-latest` runners usually find it; set `RC` explicitly in CI to be safe.
- **macOS:** Xcode Command Line Tools are enough [B]. `macOSPrivateApi` (needed for transparent windows) is a **no-op since Tauri 2.12.1, because the API is now always enabled** [V, doc comment in `tauri-utils-2.11.0/src/config.rs`]. Check the App Store implications before shipping there.
- **Conclusion:** a Tauri 2 app builds on all three GitHub-hosted OS images. This is standard practice (`tauri-apps/tauri-action`) [B]. I verified Windows only (two apps built and run here). Clean `--release` build of a minimal Tauri app took about 4.5 min on this machine, including the first compile of all Tauri dependencies. Incremental rebuilds took 28–38 s, which is mostly the release-profile link.

---

## 2. Rust → WASM frontend framework

### Facts [V crates.io / GitHub API, 2026-12-03]
| | Leptos | Dioxus | Yew | Sycamore |
|---|---|---|---|---|
| Latest stable | 0.8.23 (2026-10-31) | 0.7.10 (2026-07-30) | 0.23.0 (2026-03-10) | 0.9.4 (2026-10-06) |
| Next | 0.9.0-rc1 (2026-10-31). Release notes say "mostly compatible"; the breaking changes are mostly about server functions and the `lazy` feature. | 0.8.0-alpha.4 (2026-11-27). GitHub has a v0.7.11 tag but it is **not on crates.io**. | — | 0.10.0-beta.1 |
| Stars / open issues | 21.6k / 118 | 40.0k / 962 | 32.9k / 111 | 3.4k / 24 |
| License | MIT | MIT/Apache | MIT/Apache | MIT |
| Recent downloads (90 d) | 2.25 M | 1.59 M | 0.48 M | 0.02 M |
| Official `create-tauri-app` template | yes (`template-leptos`: leptos 0.8 csr + Trunk + `serde-wasm-bindgen 0.6`) | yes (`template-dioxus`: dioxus 0.7 `web` + `dx`) | yes | yes |
| Build tool | Trunk (CSR). `cargo-leptos 0.3.13` is only for SSR/full-stack, so not needed here. | `dx` (dioxus-cli), its own toolchain | Trunk | Trunk |
| Reactivity | Fine-grained signals, no VDOM | Signals + VDOM-ish diffing | VDOM (React-like) | Fine-grained signals |

### Measured: hello counter + list, `wasm32-unknown-unknown`, release with `opt-level="z"`, `lto`, `codegen-units=1`, `panic=abort`. The size is the raw `.wasm` *before* wasm-bindgen and wasm-opt. Each framework used its own clean target dir. [V `scratch\r5\fw`]
| | Leptos 0.8.23 csr | Dioxus 0.7.10 web | Yew 0.23.0 csr | Sycamore 0.9.4 |
|---|---|---|---|---|
| Clean release build | 109 s | 79 s | 37 s | 35 s |
| Incremental release build (touch main.rs) | 13 s | 11 s | 5 s | 5 s |
| Clean debug build | 68 s | 97 s | 45 s | 52 s |
| Incremental debug build | 2 s | <1 s | 6 s | 9 s |
| Raw .wasm (total / without custom sections) | 1.45 MB / **543 KB** | 1.78 MB / **821 KB** | 1.26 MB / **504 KB** | 0.99 MB / **381 KB** |

Caveats: other research agents were compiling on the same machine at the same time, so the timings are noisy (±30%). This is a single sample with no wasm-opt; after `wasm-opt -Oz` and gzip, expect about 3–5× smaller [B]. For an editor loaded from local disk, WASM size does not matter much (no network). The 2–9 s incremental debug rebuild is what matters for iteration. All four are acceptable. None of them is a deal-breaker on speed.

### API stability across releases
- **Leptos:** 0.6 → 0.7 was a big rewrite (new `tachys` renderer, `signal()` API). 0.7 → 0.8 was small. The 0.9 RC says most apps need no changes. The API has been stable since early 2025 [B, release notes].
- **Dioxus:** each 0.x release has reshaped things (0.5 signals, 0.6 CLI/asset system, 0.7 hot-patching and `dioxus-native`). Open issues are high (962). Its desktop renderer is its *own* wry shell (`dioxus-desktop 0.7.10` → `wry ^0.53`, `tao ^0.34` [V]), which is older than Tauri's wry 0.58. Using Dioxus *desktop* means dropping Tauri (bundler, updater, plugins, capability ACL). Using Dioxus *web* inside Tauri works, but then you need the `dx` CLI rather than Trunk. `dioxus-native` (Blitz, renders HTML/CSS through wgpu) would be the only way to get "UI + 3D in one native wgpu surface". It is still beta/alpha (`blitz-dom 0.3.0-beta.6`).
- **Yew:** stable but slow-moving (two years between 0.21 and 0.22). VDOM, and boilerplate-heavy with `Callback`/`clone` patterns.
- **Sycamore:** clean API but a small community (24 open issues, 20k downloads). That is a bus-factor risk.

### Ease for an AI agent
Leptos has the largest body of recent example code among the signal-based frameworks. `view!` is close to HTML, and compile errors are usable. The cost is long macro-error messages and the `move ||` closure discipline. Dioxus's `rsx!` is also very AI-friendly, but its API churn per minor release makes model memory go stale faster. Yew's API is the most "React-like", which helps, but its patterns are verbose.

### Tauri integration (calling commands from WASM)
- Recommended pattern, used by the official template [V `create-tauri-app/templates/template-leptos/src/app.rs.lte`]:
  ```rust
  #[wasm_bindgen] extern "C" {
      #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], catch)]
      async fn invoke(cmd: &str, args: JsValue) -> Result<JsValue, JsValue>;
  }
  ```
  This needs `app.withGlobalTauri: true`. Wrap it in **one** Kyanite module, `editor_ipc`, with typed functions (`fn spawn_entity(req: SpawnEntity) -> Result<EntityId, EditorError>`) generated from shared Rust types in a crate used by both backend and frontend. Use `serde-wasm-bindgen 0.6.5` (last release Feb 2024, stable, 20 M recent downloads) for args and results. For binary payloads, a command returning `tauri::ipc::Response` arrives in JS as an `ArrayBuffer` [V].
- `tauri-sys` (JonasKruckenberg): **not published on crates.io** [V], git-only, needs a global `esbuild`. Last commit 2026-11-07. Avoid it as a dependency; copy ideas from it instead.
- Options to generate TS/Rust bindings (`tauri-specta`) are not needed, because both sides are Rust. Share the types crate instead.

### Tooling pitfalls
- `trunk 0.22.2` (2026-11-18; MSRV 1.90). Trunk downloads a `wasm-bindgen-cli` that matches the `wasm-bindgen` version in `Cargo.lock`. **Pitfall:** if the CLI and the crate versions differ you get "schema version mismatch" errors. A `cargo update` can silently bump `wasm-bindgen` (current 0.2.130, which moved to the `wasm-bindgen/wasm-bindgen` org). **Pin `wasm-bindgen = "=0.2.130"`** in the frontend crate and set `[tools] wasm_bindgen = "0.2.130"` in `Trunk.toml` (also `wasm_opt`). Have CI fail if the lockfile and the pins diverge. Pinning `js-sys`/`web-sys` (0.3.107) alongside is also wise, because they are released in lockstep.
- Trunk 0.22.0 added retrying tool downloads and directory locking. CI should cache `~/.cache/trunk`, or pre-install `wasm-bindgen-cli` with `cargo install --locked wasm-bindgen-cli --version 0.2.130` (or `cargo binstall`) to stay offline-safe.
- `tauri.conf.json`: `build.beforeDevCommand = "trunk serve"`, `devUrl = "http://localhost:1420"`, `beforeBuildCommand = "trunk build --release"`, `frontendDist = "../dist"` (the template's layout).

---

## 3. 3D viewport inside the editor (the hard problem)

### Measurements on this machine [V, `scratch\r5\bench`, Tauri 2.13 / WebView2 158, 1280×720 RGBA = 3.69 MB per frame, N=120, two runs]
| Path (Rust → pixels on a webview canvas) | Per-frame, mean (p95) | Notes |
|---|---|---|
| Tiny IPC round trip (`invoke('ping')`) | **1.2 ms** (1.4) | Baseline IPC latency |
| `invoke` → `tauri::ipc::Response` (3.7 MB), transfer only | **34–41 ms** (36–49) | About 90–110 MB/s. **Too slow for raw frames.** |
| `invoke` + `putImageData` | 37–52 ms | |
| `invoke` (async cmd) + WebGL2 `texSubImage2D` | 44 ms | |
| Custom URI scheme protocol + `fetch().arrayBuffer()` | 41–58 ms | Just as slow. WebView2's WebResourceRequested path is the bottleneck. |
| `tauri::ipc::Channel` push (Raw bytes) | 24–27 ms gap → **37–41 fps max** | |
| **Localhost WebSocket (tungstenite 0.30), request/response, binary + WebGL2 upload** | **5.3–7.1 ms** (p95 7–10.5) | Same path works cross-process and on all OSes |
| **WebView2 SharedBuffer** (`ICoreWebView2Environment12::CreateSharedBuffer` + `PostSharedBufferToScript`; the renderer memcpys in; a 1-byte IPC notify; WebGL2 upload) | **2.5–3.4 ms** (p95 3.8) | Zero-copy into JS. Windows-only. The mapping handle can be duplicated into an engine process. |
| WebGL2 upload alone (`texSubImage2D` 720p + blit + `finish`) | 0.9–1.1 ms | |
| `putImageData` alone | 1.5 ms | |
| Native: allocate and fill a 720p frame | 1.05 ms | Included in all the end-to-end rows above |
| WebGPU in WebView2 | **available**: `navigator.gpu` present, adapter `amd / rdna-3`, device created, maxTex2D 8192 | |
| WebGL2 backend | ANGLE D3D11 on the RX 7700 XT | |

Not measured: the GPU→CPU readback cost on the engine side. With wgpu `copy_texture_to_buffer` + `map_async` at 720p, expect roughly 0.5–2 ms plus one frame of pipelining latency [B]. Also not measured: JPEG/WebP encoding (lower bandwidth, but 3–8 ms of CPU encode per frame [B]).

### Option (a): wgpu on the window handle, transparent webview on top (same window) — **verified working on Windows**
- Prototype `scratch\r5\overlay`: Tauri 2.13 window with `"transparent": true`. wgpu 30 surface created from the `WebviewWindow` (`instance.create_surface(window.clone())`). A render thread clears the surface every frame. The HTML body is `background: transparent` with an opaque side panel and an `rgba(0,255,0,.5)` box. **Screenshots confirm correct compositing on both the Vulkan and DX12 backends**: the HTML panel is opaque, the half-transparent box blends over the wgpu output, and the wgpu output shows wherever the HTML is transparent. Steady 60 fps (Fifo), RX 7700 XT. The surface only exposes `alpha_modes [Opaque]`, which is fine because the webview composites above it.
- Upstream reference: `wry/examples/wgpu.rs` [V, wry 0.58 source] does the same with winit + `build_as_child`. On Windows it sets `with_clip_children(false)`. The example panics on Wayland. FabianLars/tauri-v2-wgpu (2024) is the Tauri-level demo.
- **Input:** the webview covers the whole window, so it receives all mouse and keyboard events, including over the viewport area. Put a transparent `<div id=viewport>` there, capture pointer/keyboard/wheel (use the Pointer Lock API for fly-cam), and forward them via IPC (1.2 ms measured). The gizmo/selection logic runs in Rust. A plus: HTML overlays (gizmo labels, toolbars, stats) layer naturally over the 3D view.
- **macOS:** the wry wgpu example is documented as working, and transparency is always enabled since 2.12.1 [B]. A transparent-window-white-after-bundling bug was reported (tauri#13415) [B]. Not tested here.
- **Linux: the weak spot.** Tauri's window is a GTK window, and the webview is a GTK widget filling it. Rendering wgpu to the toplevel's X11 handle under a transparent WebKitGTK needs a compositor, works only on X11 (wry example rejects Wayland), and is subject to WebKitGTK GPU driver bugs (a transparent window may show the desktop if the webview fails to paint, block/buzz#2643). Treat it as **not supported on Linux** until proven. On Linux, use option (c).
- **Crash isolation:** none. The engine runs in the editor process. Mitigate by running the edit-mode viewport renderer in-process (it is our own code, kept simple) and running **play mode** out-of-process (option c).
- **Known risks:** a webview-transparency regression on some AMD RDNA4 drivers [B buzz#2643]; DPI/resize sync between the swapchain and the viewport rectangle (resize the swapchain on `WindowEvent::Resized`; the viewport rect comes from JS `ResizeObserver` → IPC, so use a scissor/viewport); one more layer of DWM compositing.

### Option (b): native child window over the webview region
- Tauri's `Window::add_child` exists only behind the **`unstable`** cargo feature and adds *webviews*, not raw native surfaces [V tauri-2.13.0 `src/window/mod.rs:1235`]. You would create your own child HWND / NSView / X11 window from the Tauri window's raw handle (wry's `build_as_child` doc: Windows child window, macOS NSView subview, Linux **X11 only, not Wayland** [V wry source]).
- **Airspace problem:** HTML cannot draw over a native child window, so no HTML overlays, dropdowns or tooltips can go over the viewport. Input goes straight to the native window, which is good for latency but needs a second input path. Positioning has to track the DOM rect through IPC on every layout change, and z-order/focus bugs are a classic source of problems.
- Cross-process variant (engine owns the child window): `SetParent` works across processes on Windows (with focus/input-queue quirks), XEmbed on X11, nothing practical on macOS or Wayland.
- **Verdict:** strictly worse than (a) on Windows/macOS for a same-process renderer. Only interesting as a cross-process trick on Windows. Not recommended.

### Option (c): engine process streams frames to the webview canvas
- Measured above. **Never send raw frames through Tauri `invoke`, the custom protocol or a Channel at 720p+** (25–58 ms/frame). Use:
  - **Windows: WebView2 SharedBuffer**, about 3 ms end-to-end at 720p, which leaves headroom for 1080p (about 8.3 MB; expect roughly 6–7 ms [B, extrapolated]). The editor creates the buffer, gets `FileMappingHandle`, and duplicates it to the engine process. The engine writes, then signals with a tiny IPC/pipe message, and JS uploads to WebGL2. Requires `webview2-com 0.39` + `windows 0.62` and `with_webview` (verified in the prototype, single process).
  - **macOS / Linux: localhost WebSocket** with binary frames: 5–7 ms on Windows here. Expect the same order on others [B]. Raw RGBA at 60 fps is about 220 MB/s over loopback, which is fine. Optionally use half-res while orbiting, or send only on change (editor views are mostly static).
- Latency: one or two frames higher than (a), and the swap-chain-free copy limits you to about 60 fps at 1080p on fast machines.
- **Pluses:** identical on 3 OSes (WebSocket path), **the editor survives game crashes** (just restart the player process), the player can be the *real runtime binary* (what you test is what ships), and it works for remote and headless sessions (an AI agent can also grab frames).
- **Prior art:** Clypra (video editor, Tauri v2 + Rust GPU decoding → preview canvas over IPC, 3.4k stars) [V repo description]. Electrobun's "wgpu tag" takes approach (a) [B]. Most commercial engines with web UIs (e.g. PlayCanvas's editor) render inside the browser, not via streaming.

### Option (d): engine compiled to WASM, WebGPU inside the webview
- WebView2: **WebGPU works** [V]. WKWebView: macOS 26+ only [B]. WebKitGTK: **[?], probably not by default** → Linux is broken. Also: compiling the whole engine to wasm32 doubles the targets to support, puts WASM threading/SharedArrayBuffer (COOP/COEP headers) and asset I/O through IPC in the way, limits performance (wasm, no native SIMD/threads parity), and gives no isolation (a WASM panic kills the editor UI too).
- **Verdict:** not as the primary path. It remains a cheap "web preview/export" bonus later, since wgpu targets WebGPU anyway.

### Comparison
| | (a) same-window wgpu | (b) native child | (c) stream | (d) WASM+WebGPU |
|---|---|---|---|---|
| Latency | best (native swapchain) | best | +1–2 frames, 3 ms (Win SHM) / 6 ms (WS) per 720p | good |
| Per-frame CPU cost | ~0 | ~0 | readback + 3.7 MB copy + upload | ~0 |
| Windows | ✅ verified | ok | ✅ verified | ✅ verified (WebGPU present) |
| macOS | likely ✅ [B] | ok | ✅ (WS) [B] | macOS 26+ only |
| Linux | ❌ X11-only, fragile | X11-only | ✅ (WS) [B] | ❌ [?] |
| HTML overlays on viewport | ✅ | ❌ airspace | ✅ | ✅ |
| Input | via HTML → IPC (1.2 ms) | native | via HTML → socket | in-page |
| Editor survives game crash | ❌ | ❌ (unless cross-proc) | ✅ | ❌ |
| Complexity | low–medium | high | medium | very high |

### Viewport recommendation
Build **one `ViewportHost` abstraction with two backends**:
1. **`InProcessSurface` (option a)**: the default for edit mode on Windows and macOS. Lowest latency, HTML overlays work.
2. **`FrameStream` (option c)**: the default for **play mode** on all OSes (crash isolation, real runtime binary), and the **only** mode on Linux. Transport is SharedBuffer on Windows and a binary WebSocket elsewhere (a later optimization: a shared-memory file + a small notify).
Start with (c) via WebSocket, because it is portable and needs fewer platform hacks. Then add (a) as an optimization once the editor works. Revisit when Tauri 3 + CEF lands: Chromium's off-screen-rendering shared textures could unify things.

---

## 4. Internationalization (English default, French)

| Crate | Version / date [V] | Model | Fit |
|---|---|---|---|
| `leptos_i18n` | 0.6.4 (2026-11-23), MIT, 171★, 17 issues; for leptos 0.8 (0.6.x ↔ leptos 0.8 per README) | Locales loaded **at compile time**. **Keys, interpolation variables and locales are checked by the compiler.** `t!(i18n, key, count = …)`, plurals via ICU4X 2.x (`icu_plurals`), reactive locale switch. JSON/YAML/JSON5 files. | **Best for AI-first**: a wrong key is a compile error, not a silent fallback. Bus factor is one maintainer, but it tracks Leptos releases closely. |
| `fluent-bundle` / `fluent` | 0.16.0 / 0.17.0 (May 2025), Apache/MIT, Mozilla's Project Fluent; repo active (push 2026-09) | Runtime `.ftl` catalogs, rich grammar (plurals, gender, selectors), natural for translators | Best if **backend and frontend share one catalog** (e.g. engine error messages shown in the editor). Unchecked keys at compile time unless you add a build-script check. More code to wire into Leptos signals. |
| `rust-i18n` | 4.2.4 (2026-09-29), MIT | `t!("key")` macro, YAML/JSON/TOML embedded at compile time, runtime lookup | Simple, works in WASM too, but **missing keys fall back to the key string at runtime** (no compile error). |

**Recommendation:** `leptos_i18n` for all editor UI strings (`locales/en.json` default, `locales/fr.json`). For engine/backend messages that reach the UI, send **stable error codes + structured args** (e.g. `E0412 {entity: 42}`) and translate them in the frontend with the same `leptos_i18n` keys. That avoids a second catalog system. Add a CI check that `fr.json` has every key in `en.json`. `leptos_i18n` reports missing keys as warnings or errors depending on config [B book], so verify this when integrating.

---

## 5. Recommended stack and CI checklist

```toml
# frontend crate (wasm32-unknown-unknown)
leptos = { version = "=0.8.23", features = ["csr"] }
leptos_i18n = "=0.6.4"
wasm-bindgen = "=0.2.130"
wasm-bindgen-futures = "0.4"
js-sys = "0.3.107"
web-sys = "0.3.107"
serde = { version = "1", features = ["derive"] }
serde-wasm-bindgen = "0.6.5"
# editor shell crate
tauri = "=2.13.0"          # features: none needed; "unstable" NOT needed
tauri-build = "=2.8.0"
wgpu = "30"                # same version as the engine (see other reports)
# windows-only, for SharedBuffer frame transport
webview2-com = "0.39"
windows = "0.62"
```
Tools: `trunk 0.22.2`, `tauri-cli 2.13.0` (`cargo install tauri-cli --version 2.13.0 --locked`), `wasm-bindgen-cli 0.2.130` (pinned), `rustup target add wasm32-unknown-unknown`.

CI matrix: `windows-latest` (set `RC`, or rely on the runner's VS environment), `macos-latest`, `ubuntu-24.04` (the apt line above + `xvfb` for smoke runs). Cache `~/.cargo`, `target`, and Trunk's tool cache. Run `trunk build --release` then `cargo tauri build --no-bundle` (or `--bundles` per OS).

## 6. Risks
1. **Linux viewport:** option (a) is not viable on Wayland. Linux users get the streamed viewport (higher latency). WebKitGTK GPU and driver bugs can even break the plain UI (workaround env vars `WEBKIT_DISABLE_DMABUF_RENDERER=1` etc.) [B].
2. **WebView2 IPC throughput is low** (about 100 MB/s via invoke/protocol) [V]. Any design that pushes large binary data (thumbnails, meshes, frames) through `invoke` will stutter. Use SharedBuffer or WebSocket for bulk data.
3. **Transparent-window driver bugs** (AMD RDNA4 report, macOS bundle white background) [B]. Keep a runtime switch to fall back to the streamed viewport.
4. **Leptos 0.9 is at RC.** Expect one small migration in 2027. Dioxus 0.8 and Tauri 3 are alphas. Pin exact versions and upgrade deliberately.
5. **wasm-bindgen version skew** between the crate, the CLI and Trunk is the most common frontend build break. Pin it.
6. `tauri-build` on Windows needs `rc.exe` (Windows SDK) on PATH [V].
7. Option (a) was verified only on Windows 10 + AMD (Vulkan and DX12). macOS was not tested here.
