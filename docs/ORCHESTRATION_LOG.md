# Orchestration log

> Resume protocol: a new session reads this file first, then `docs/DECISIONS_AUTONOMES.md`
> and `docs/CHECKPOINTS.md`, and continues from "Current wave". The question round is over:
> never ask the user anything again (see "User answers" below).

## User answers (question round, 2026-12-03) — binding

1. License: dual MIT / Apache-2.0.
2. Repo: public, `rishanvish/kyanite`.
3. Colleague GitHub handle `omega` (joins later): put in CODEOWNERS for low poly / rendering, create an issue "invite omega", do NOT invite now.
4. Owner has a Meta Quest 3S, not plugged in during the session: everything simulated. Targets: Quest 3S, Quest 3, Quest 2, Quest Pro standalone (Android) + PC VR via SteamVR/OpenXR. Verify Meta's current requirements per headset; document limits instead of dropping a headset.
5. Owner on Windows; colleague on macOS. macOS and Linux verified by CI only.
6. Keep the name Kyanite.
7. gh authenticated as `rishanvish`.
8. Everything on E: (project E:\KYANITE, NDK, caches). Clean `target` at each checkpoint. If disk gets critical, clean caches and continue.
9. Git identity local to repo: `rishanvish` / GitHub noreply address.
10. Install anything needed from official sources, on E:.
11. Gameplay in native Rust only. Scripting and hot reload: roadmap.
12. Standalone: arm64 only.
13. Owner's mic goes through Voicemeeter: on Windows the input is Voicemeeter virtual output B1. Input device selection must be clean: device list, choice by name, choice persisted. Automated tests use audio files.
14. Multilingual: English first, French second. Code, commits, issues, PR: English. Docs: English reference + French translation (`docs/` and `docs/fr/`); README in English with link to French. Editor must be internationalized (English default, French available). This overrides the prompt's "docs in French" rule.
15. No crates.io publication.
16. Keep the PC awake. Windows Defender is not active.
17. No deadline. Priorities: speed, reliability, accessibility, small games.

18. (Follow-up message, 2026-12-03) **Target priorities**: (a) PC VR via SteamVR/OpenXR, (b) Meta Quest (all Quests, Meta Horizon Store), (c) flat PC games. Everything else (other headsets, consoles, web, mobile) is secondary/later. No need for one runtime that adapts to all three: **flat PC and VR can be separate apps/templates**, but **PC VR and Quest must share the same VR code path** (one VR runtime, two packagings). The engine core (ECS, scene, renderer, assets) stays shared. See D8.

22. (Follow-up message, 2026-12-03) "Link Claude" = host the agent CLIs (Claude Code, Codex, Gemini CLI, Kimi CLI) inside the Studio, not API keys. See D12.
21. (Follow-up message, 2026-12-03) Optional local/API dictation in the Studio to talk to the AI; model loaded only on use, optional keep-loaded. See D11.
20. (Follow-up message, 2026-12-03) Studio must link AI models (Claude, ChatGPT, Kimi, Gemini, custom OpenAI-compatible API) and other apps (Blender, Obsidian) so the AI can work on everything. See D10 and docs/STUDIO_VISION.md.
19. (Follow-up message, 2026-12-03) **Kyanite Studio**: the editor is a map/game-building studio with a workflow comparable to Roblox Studio (explorer, properties, part-based building with move/rotate/scale, toolbox of assets, Play/Stop, output). Plus: a **community asset marketplace** (creators opt in to publish each asset; AI moderation to block adult/18+ content), and **AI model generation** inside the Studio: Tripo and Meshy (one API request each), and an LLM connected to the Studio that builds models by scripting Blender (raw for now; maybe a trained model later). **Then corrected by the owner: personal use for now. The Studio is wanted now (for the owner's own use); AI generation and the community marketplace are only noted in `docs/STUDIO_VISION.md` (later).** See D9.

23. (Follow-up message, 2026-12-03) **Usage budget rule**: stop developing when the Claude plan's weekly usage reaches ~65% (hard stop 70%); only finish small in-flight tasks, then hand off. The owner continues with Codex afterwards. Check with the app's usage tool before each wave and before launching subagents. Weekly usage was 36% at the time of this message. **Therefore: keep the repo always hand-off ready (AGENTS.md, this log, ROADMAP with next tasks).**

24. (Follow-up message, 2026-12-03) Build a **sandbox map** with basic functions: run, NPCs, weapons, props (physics-sandbox style). See D13 and docs/examples/sandbox.md. Priority: right after render (wave 5) + physics (wave 6).

## Environment facts

- Windows 10, Ryzen 7 5700X3D, RX 7700 XT, 32 GB RAM. SteamVR is the active OpenXR runtime.
- Rust 1.99.1 stable (MSVC). Targets added: aarch64-linux-android, wasm32-unknown-unknown.
- Android SDK for the project: `E:\kyanite-toolchain\android-sdk` (NDK 29.0.14206865, build-tools 36.1.0, platforms 32/34).
- E: does not record file ownership: `safe.directory` added globally for E:/KYANITE.
- `main` protected by ruleset `protect-main` (id 28697502): no deletion, no force push, PR required. No bypass.

## Current wave

**PROJECT STOPPED (2026-12-03): the owner decided to move to Unity. Do not resume the waves.** Wave 5 subagents (11, 12) were stopped; their partial files were left uncommitted on the owner's disk and are not on `dev`. `checkpoint-04-runtime` is the last consistent state.

Wave 5 — graphics in progress (subagents 11-12, brief E:/kyanite-toolchain/brief-wave5.md; root Cargo.toml already has graphics deps). Wave 4 integrated (checkpoint-04-runtime). After wave 5: integrate, tag checkpoint-05-graphics, then wave 6 physics FIRST (sandbox priority D13).
Done by orchestrator: ADRs 0001–0012, kyanite_ecs facade, kyanite_app (wave 3 contracts), AGENTS.md/CLAUDE.md.
Next: wave 5 graphics (render + lowpoly + mesh), wave 6 modules, then Studio, Android VR, examples, AI-first, docs.

## Plan for the remaining waves (orchestrator notes)

- Briefs: research preamble `E:/kyanite-toolchain/brief-common.md`, runtime-wave brief `E:/kyanite-toolchain/brief-wave4.md` (reuse/adapt for later waves: owned files, no commits by subagents, verification commands, report format).
- Wave 4 integration: when subagents 8-10 finish: build/test/clippy/fmt/xtask whole workspace, fix, commit, push, tag `checkpoint-04-runtime`, update CHECKPOINTS.md + PR #1 body. ADR 0013 written but not yet committed (commit with wave 4).
- Wave 5 graphics (2 agents): `kyanite_render` (wgpu 30 forward renderer, N-view contract per spike section 7 in docs/research/06, surface from `kyanite_platform::PrimaryWindow`, headless render-to-texture + PNG screenshot, WARP fallback) + `kyanite_mesh`/`kyanite_render_lowpoly` (primitives incl. Studio parts cube/sphere/cylinder/wedge/plane, flat shading, vertex colors, fog, directional light + cheap shadow, instancing; glTF import in tooling only).
- Wave 5b (owner priority, D13): `examples/sandbox` per docs/examples/sandbox.md right after physics.
- Wave 6 (4 agents): physics+audio (FIRST: needed by sandbox; raycasts, impulses, kinematic character controller); xr + xr_sim (port spike code from `E:/kyanite-toolchain/scratch/s1/xr_spike`, apply its 6 recommendations); net + server; cli (`kyanite new/run/check/build/explain`, `--json`, headless screenshot) + build (desktop + android-vr APK per ADR 0009, R3 script `E:/kyanite-toolchain/scratch/r3/quest_min/build-apk.sh`).
- Wave 7 voice (1-2), wave 8 Studio (2: backend+protocol+MCP; Leptos UI+viewport), wave 9 Android VR app + guide, wave 10 examples, wave 11 AI-first (llms.txt gen, cookbook, templates incl. AGENTS.md), wave 12 reviews, wave 13 docs FR + issues + PUBLICATION.md, wave 14 AI acceptance test.
- If usage nears 65 %: stop launching agents, integrate what exists, update RAPPORT_FONDATIONS.md, ROADMAP.md (with ready-to-run tasks for Codex), PR body, then stop.

## Subagent counter (max 50)

| # | Wave | Mission | Owned files | Result | Verification |
|---|------|---------|-------------|--------|--------------|
| 1 | 1 | Research: rendering stack (wgpu, winit, glam, gltf, software fallback) | docs/research/01-rendering-stack.md | done: wgpu =30.0.2, winit =0.30.13, glam 0.34.3, gltf 1.4.1 (tooling only), png 0.18.1; WARP fallback works; multiview OK on Vulkan | window+clear, headless+MSAA+PNG, WARP, multiview Vulkan run on host; android cargo build links |
| 2 | 1 | Research: ECS, reflection, scene format, physics, audio playback | docs/research/02-ecs-reflect-physics-audio.md | done: bevy_ecs =0.20.1 standalone behind facade (fallback hecs), serde+schemars (no reflect crate), scenes = strict JSON + JSON Schema + ULID ids, rapier3d =0.36.1 (glam 0.33!), kira =0.12.6, cpal 0.18.2 | builds incl. android link; kira spatial on host; facade proto; scene-format error comparison |
| 3 | 1 | Research: OpenXR, wgpu interop, Meta requirements, Android build chain | docs/research/03-openxr-android-vr.md | done: openxr 0.22 (loaded), Vulkan-only via XR_KHR_vulkan_enable2, port ~400 lines of bevy_mod_openxr setup to wgpu 30; Gradle-free APK pipeline (aapt2/zipalign/apksigner) + vendored loader 1.1.65; minSdk 32 / target 34 | SteamVR probe run; interop type-checks win+android; signed min APK built (not run on device) |
| 4 | 1 | Research: voice stack (cpal, Opus, denoise, jitter) + networking | docs/research/04-voice-network.md | done: cpal 0.18.2 (Voicemeeter B1 found by name), opus-rs 0.1.42 behind codec trait (C opus fallback), sonora 0.3 NS/AGC + nnnoiseless optional, earshot VAD, rubato, own jitter buffer; renet 2.0.1 + renet_netcode, postcard 1.2 | mic capture on host; per-frame CPU measured; opus interop vs libopus; android link of full set |
| 5 | 1 | Research: Tauri, Rust/WASM frontend, viewport options, i18n | docs/research/05-editor-tauri-frontend.md | done: Tauri =2.13.0, Leptos =0.8.23 CSR + trunk 0.22.2 (wasm-bindgen =0.2.130), leptos_i18n 0.6.4; viewport (a) wgpu under transparent webview on Win/mac, streamed frames (WebView2 SharedBuffer / WebSocket) for Play & Linux | bench of 5 frame-transfer paths; overlay compositing proto at 60 fps Vulkan+DX12; 4 frameworks built |
| 6 | 2 | Spike: real OpenXR stereo session rendered by wgpu 30 (SteamVR null driver) | scratch/s1, docs/research/06-spike-openxr-wgpu.md | done: REAL OpenXR stereo session (SteamVR null driver) rendered by wgpu 30, multiview + per-layer fallback, head tracking, clean exit; 0.83 ms CPU/frame; no-XR detected in ≤112 ms; steamvr.vrsettings restored byte-for-byte | run on host, readback images of both eyes checked |
| 7 | 1b | Research: agent CLI hosting (ACP/PTY), MCP, API clients, local dictation | docs/research/07-studio-agents-dictation.md | done: ACP (agent-client-protocol 5.6.1) for Codex/Gemini/Kimi Code, PTY for Claude Code (policy), rmcp 3.12.1 MCP server, reqwest client, keyring 4.2; dictation transcribe-cpp + Parakeet v3 | crates co-build checked; Qwen3-ASR measured via Handy headless (0.32 s for 7.9 s FR on GPU) |
| 8 | 4 | kyanite_scene: Transform/GlobalTransform, propagation, component registry, JSON scenes/prefabs, schema export | crates/runtime/kyanite_scene, docs/scene-format.md | done: contract met + SceneEntityNote; dep serde_path_to_error =0.1.20 | build/test (36 int + 69 doc)/clippy ok per agent |
| 9 | 4 | kyanite_assets: handles, loaders, AssetServer (bg + blocking), hot reload | crates/runtime/kyanite_assets | done: contract met; codes KY2100-2102 | build/test/clippy/xtask ok per agent |
| 10 | 4 | kyanite_input (actions, scripted input) + kyanite_platform (winit window runner) | crates/runtime/kyanite_input, kyanite_platform | done: contract met; KY3101-3102, KY4101; gilrs in platform | tests/clippy host+android; open_window example run on host |
| 11 | 5 | kyanite_mesh: Mesh, parts/primitives, flat shading, glTF (feature) | crates/graphics/kyanite_mesh | running | — |
| 12 | 5 | kyanite_render + kyanite_render_lowpoly: wgpu renderer, headless screenshot, N-view XR contract, low-poly pipeline | crates/graphics/kyanite_render, kyanite_render_lowpoly | running | — |

## Wave history

- Wave 4 (done): integrated, checkpoint-04-runtime. Known issue: just_pressed can be missed by FixedUpdate (issue to fix in app/input).
- Waves 1-3 (done): research R1-R6, spike S1, ADRs 0001-0013, ecs facade, app loop.
- Wave 0 (done): repo created, initial commit on `main` (README, licenses, .gitignore), `main` protected, `dev` pushed.
