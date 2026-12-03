# 07 — Studio: agent CLIs (ACP / PTY), MCP, API providers, dictation

Research subagent R6, 2026-12-03. Scope: decisions D10–D12 and `docs/STUDIO_VISION.md` ("AI assistants and
connectors", "dictation"). Legend: **[V]** verified (how stated), **[B]** believed (source named), **[?]** unknown.

## 0. Summary

- **ACP is real, stable (protocol version `1`) and now covers all four target CLIs**, but two of them only via
  adapters: Gemini CLI (`gemini --acp`) and Kimi Code CLI (`kimi acp`) are native; Claude Code goes through
  `claude-agent-acp` and Codex through `codex-acp` (both maintained under the `agentclientprotocol` org).
- **Big change since D12 was written: the Python "Kimi CLI" was archived on 2026-09-22.** Its successor is
  **Kimi Code CLI** (`MoonshotAI/kimi-code`, TypeScript, MIT), which has full native ACP.
- **ACP lets the client hand its MCP servers to the agent per session** (`session/new { mcpServers }`), so on the
  ACP path the Studio does **not** need to edit any CLI config file. Config-file registration is only needed on the
  PTY / headless path.
- **Policy risk for Claude**: Anthropic's Agent SDK docs say third parties may not offer claude.ai login or rate
  limits in their products unless approved; `claude-agent-acp` is built on the Agent SDK. Running the real
  `claude` TUI in an embedded terminal is unambiguous. → Claude: **PTY-first**, ACP opt-in.
- **Rust crates compile together** (`agent-client-protocol 5.6.1`, `rmcp 3.12.1`, `reqwest 0.13.5`,
  `keyring 4.2.0`, `portable-pty 0.9.0`, tokio): `cargo check` OK on Windows in 1 m 21 s.
- **Dictation**: the best open stack today is **transcribe.cpp** (ggml/GGUF, MIT, made by the Handy team, 16 model
  families, Vulkan backend works on the RX 7700 XT). Measured here: **Qwen3-ASR-1.7B Q8_0 on Vulkan transcribes
  7.9 s of French in 0.32 s, word-perfect**; on CPU 3.5 s. Recommended default: **Parakeet TDT 0.6B v3 /
  parakeet-ultra** (FR+EN, 740 MB, CC-BY-4.0, fast on CPU), Whisper large-v3-turbo as the "99 languages" option.

## 1. Agent Client Protocol (ACP)

| Item | Value | Status |
|---|---|---|
| Spec repo | github.com/agentclientprotocol/agent-client-protocol (moved from zed-industries), Apache-2.0, 4.8k stars, pushed 2026-12-03 | [V] `gh api` |
| Protocol version | **`1` is the current stable wire version** (negotiated in `initialize.protocolVersion`); **v2 is a draft** behind `unstable_protocol_v2` | [V] repo README |
| Schema crate | `agent-client-protocol-schema` 1.22.0 (2026-11-23), Apache-2.0 | [V] crates.io |
| Runtime crate | **`agent-client-protocol` 5.6.1** (2026-11-25), Apache-2.0, deps: futures, serde_json, uuid, tracing; features `stdio`, `process` (spawn agent subprocess), many `unstable_*` | [V] crates.io |
| Companion crates | `agent-client-protocol-rmcp` (bridge to rmcp), `-http` (HTTP/SSE/WebSocket transports), `-conductor`, `-polyfill` | [V] rust-sdk repo |
| Transport | JSON-RPC 2.0, newline-delimited, over the agent's **stdin/stdout**; logs on stderr | [V] kimi-acp doc, ACP README |
| Async runtime | runtime-agnostic (futures/async-io); coexists with tokio (Tauri) | [V] cargo check |

Main methods (names verified from Kimi Code's capability matrix, which follows `@agentclientprotocol/sdk@1.x`):

- Client → agent: `initialize` (capabilities, `authMethods`), `authenticate`, `logout`, `session/new {cwd, mcpServers,
  additionalDirectories}`, `session/load`, `session/resume`, `session/list`, `session/fork`, `session/close`,
  `session/prompt {content blocks: text, image, resource, resource_link}`, `session/cancel`, `session/set_mode`,
  `session/set_config_option` (model / thinking / mode picker).
- Agent → client: `session/update` notifications (`agent_message_chunk`, `tool_call`, `tool_call_update`, `plan`,
  `available_commands_update`, `config_option_update`), `session/request_permission` (tool approvals, includes full
  bash command + cwd), `fs/read_text_file`, `fs/write_text_file` (only if the client advertises fs capability),
  `terminal/create|output|release|kill|wait_for_exit` (only if client advertises `terminal`), `elicitation/create`.
- **MCP-over-ACP** (`mcpServers: [{type:"acp", name, serverId}]`, traffic in `mcp/message`): **draft RFD**,
  unstable feature `unstable_mcp_over_acp`. Claude and Codex adapters already advertise it. Do not depend on it yet.

### 1.1 Per-CLI support (as of 2026-12-03)

| CLI | Version seen | ACP | Launch (Studio spawns, stdio) | Auth (we never touch credentials) | Notes |
|---|---|---|---|---|---|
| **Claude Code** | local `claude` 2.1.325 [V] | **Adapter** `@agentclientprotocol/claude-agent-acp` v0.114.0 (2026-12-01), Apache-2.0 [V] | `npx -y @agentclientprotocol/claude-agent-acp` or standalone release binary (bundles `claude`); `CLAUDE_CODE_EXECUTABLE` to reuse the installed CLI (**needs Claude Code ≥ 2.1.328**; this machine has 2.1.325) [V README] | Uses the user's existing Claude Code login ("needs a Claude login") [V README] | Built on the Claude Agent SDK → **policy caveat, see §1.3**. Supports client MCP servers incl. http and MCP-over-ACP. |
| **Codex CLI** | local `codex` 0.157.1; upstream rust-v0.175 alpha [V] | **Adapter** `@agentclientprotocol/codex-acp` v2.13.0 (2026-12-02) [V]. Old `zed-industries/codex-acp` is **archived** | `npx -y @agentclientprotocol/codex-acp` (bundles a compatible `@openai/codex`; `CODEX_PATH` to override) [V README] | ACP auth methods: **ChatGPT login** (browser, hide with `NO_BROWSER=1`), API key (`CODEX_API_KEY`/`OPENAI_API_KEY`), custom gateway [V README] | Wraps Codex's own JSON-RPC "App Server". Client MCP servers over stdio/HTTP/ACP. Repo license field NOASSERTION [V] — check before bundling. |
| **Gemini CLI** | v0.72.0 stable (2026-12-02) [V] | **Native**: `--acp` (the old `--experimental-acp` is deprecated) [V `packages/cli/src/config/config.ts`] | `gemini --acp` | Cached Google login from `gemini` interactive login, or API key / Vertex [B docs] | Not installed here; not run. Docs page `cli-reference.md` still lists `--experimental-acp` (stale). |
| **Kimi Code CLI** (replaces archived Kimi CLI) | kimi-code, MIT, TypeScript, pushed 2026-12-03 [V] | **Native**: `kimi acp` [V docs/en/reference/kimi-acp.md] | `kimi acp` | `/login` once in the TUI (Kimi Code OAuth or Moonshot key); ACP `authenticate` with `method_id='login'` returns `authRequired` if missing; `authMethods` advertises `type:'terminal'` [V] | Full core + session surface, fs + terminal reverse-RPC, `mcpCapabilities.http/sse = true`. Install: `npm i -g @moonshot-ai/kimi-code` or official script. |

Auth handling rule for the Studio: if `session/new` fails with `authRequired` (-32000), show "Log in" which opens the
CLI's own login **in an embedded PTY** (`claude`, `codex login`, `gemini`, `kimi` → `/login`). The Studio never
reads, stores or forwards subscription tokens.

### 1.2 Non-ACP fallbacks

| CLI | Headless streaming mode | Status |
|---|---|---|
| Claude Code | `claude -p --output-format stream-json [--input-format stream-json] --mcp-config <file> [--strict-mcp-config] [--permission-prompt-tool …]` | [V] local `claude --help` |
| Codex | `codex exec --json` (JSONL events; alias `--experimental-json`) | [V] `codex-rs/exec/src/cli.rs` |
| Gemini | `gemini -p "<prompt>" -o stream-json` | [V] docs/cli/cli-reference.md |
| Kimi Code | not investigated (ACP is native, so no need) | [?] |

Headless modes are one-shot per prompt and each has its own event schema → only useful as a scripted fallback, not
as the primary UI.

**PTY embedding** (the universal fallback, and the default for Claude Code):

- Backend: **`portable-pty` 0.9.0** (MIT, from wezterm; last release 2025-02-11 — stable but slow-moving; uses ConPTY
  on Windows). [V crates.io, compiles]
- Terminal state: parse the byte stream in Rust with **`alacritty_terminal` 0.26.0** (Apache-2.0, 2026-04) or
  **`vt100` 0.18.1** (MIT, 2026-10). [V crates.io]
- Renderer in the webview — options:
  1. **xterm.js** (MIT, 21k stars, pushed 2026-11-27): the de-facto standard, WebGL renderer, best compatibility with
     full-screen TUIs like Claude Code. It is JS → needs a documented exception to the "Rust/WASM frontend" rule.
  2. **ghostty-web** (coder/ghostty-web, MIT, 3k stars, pushed 2026-11-23): Ghostty's VT parser compiled to WASM with
     an xterm.js-compatible API. Still a JS wrapper; younger.
  3. **Pure Rust/WASM**: run `alacritty_terminal`/`vt100` in the backend (or in WASM), send the cell grid diff to the
     frontend and draw it on a `<canvas>` ourselves. No ready-made widget exists (`ratzilla` 0.3.1 renders ratatui
     apps in the browser, it is not a terminal emulator). Cost: ~1–2 k lines (glyph cache, selection, IME, mouse
     reporting, scrollback). Highest effort, most risk of TUI rendering bugs.
  **Recommendation: option 1 (xterm.js, vendored, ~300 KB, pinned) as the one explicit JS exception**, isolated in
  one panel component; revisit option 3 later if the exception bothers us. Reliability (priority 2) beats purity here.

### 1.3 Claude subscription policy caveat

The Agent SDK overview page states (quote): "Unless previously approved, Anthropic does not allow third party
developers to offer claude.ai login or rate limits for their products, including agents built on the Claude Agent SDK."
[V code.claude.com/docs/en/agent-sdk/overview]. Zed ships `claude-agent-acp`, but we do not know Zed's agreement.
For Kyanite (open source, public later) the conservative design is:

- **Claude Code default = embedded PTY running the user's own `claude`** (the user is simply using Claude Code in a
  terminal) + the Studio MCP server registered in Claude's config. Fully compliant.
- ACP via `claude-agent-acp` = opt-in "experimental" toggle, with the caveat shown; with an **API key** it is
  unambiguously allowed.
- Same reasoning does not apply to Codex/Gemini/Kimi, whose vendors ship or document ACP mode themselves.

## 2. MCP

### 2.1 Studio as MCP server — `rmcp`

- **`rmcp` 3.12.1** (2026-12-02), official `modelcontextprotocol/rust-sdk`, Apache-2.0 per crate (repo license field
  NOASSERTION), 58 M downloads. [V]
- Features: `server` (default), `macros` (`#[tool]` derive), `transport-io` (stdio), `transport-streamable-http-server`
  (hyper-based, sessions), `transport-child-process` + `client` (for the Studio as MCP **client**),
  `transport-streamable-http-client-reqwest`. [V crates.io features; cargo check OK with these]
- Studio commands (`kyanite_studio_protocol`) → one `#[tool]` per command, JSON Schema via `schemars` 1.x.

Transport design for the Studio server:

1. **Loopback streamable HTTP** inside the Studio process (`127.0.0.1:<random port>/mcp`, per-launch bearer token,
   reject non-loopback Origin). Simple; Claude/Codex/Gemini/Kimi all support HTTP MCP. [V docs for all four]
2. **`kyanite-studio-mcp` stdio shim** (tiny binary: stdio ⇄ loopback HTTP of the running Studio, same pattern as the
   Blender Lab MCP server). Needed because ACP only *requires* agents to accept stdio MCP servers; HTTP is a
   capability (`mcpCapabilities.http`). Use HTTP when the agent advertises it, the shim otherwise.

### 2.2 Registration per CLI

| CLI | ACP path | Config / CLI registration (PTY & headless path) | Status |
|---|---|---|---|
| Claude Code | `session/new.mcpServers` | `claude mcp add --transport http kyanite <url> --header "Authorization: Bearer …"` or stdio `claude mcp add kyanite -- <shim>`; scopes: local (`~/.claude.json` under the project), project (`.mcp.json`, needs approval), user. One-off: `claude --mcp-config <file>` | [V docs + local help] |
| Codex | `session/new.mcpServers` | `~/.codex/config.toml` or trusted-project `.codex/config.toml`: `[mcp_servers.kyanite]` with `command`/`args` or `url` + `bearer_token_env_var`; `codex mcp add kyanite -- <cmd>` | [V learn.chatgpt.com/docs/extend/mcp] |
| Gemini CLI | `session/new.mcpServers` | `~/.gemini/settings.json` or `.gemini/settings.json`: `"mcpServers": {"kyanite": {"httpUrl": "…"}}` (`url` = SSE only); `gemini mcp add --transport http kyanite <url>` (default scope project) | [V geminicli.com docs] |
| Kimi Code | `session/new.mcpServers` | `~/.kimi-code/mcp.json` or repo `.kimi-code/mcp.json` (`mcpServers`, `command` = stdio, `url` = HTTP); project file only in trusted workspaces | [V kimi-code docs] |

Recommendation: prefer **per-process injection** (ACP `mcpServers`, `claude --mcp-config`) over writing user config
files; when we must write (PTY Codex/Gemini/Kimi), write the **project-scoped** file of the open game project and
tell the user. Never edit global `~/.*` files silently.

### 2.3 External MCP servers (Studio as MCP host/client)

| App | Server | License / maintenance | How it connects |
|---|---|---|---|
| Blender | **Blender Lab `blender_mcp`** (official, projects.blender.org/lab/blender_mcp), v1.0.3 (2026-09-11), last commit 2026-09-29 | GPL-3.0+ (separate process → no license contamination of Kyanite) [V Gitea API] | Blender add-on (TCP socket server inside Blender) + `blender-mcp` Python process spoken to over **MCP stdio**. Needs Blender 5.1+ [B aggregator] |
| Blender | `ahujasid/blender-mcp` (now `mcp-for-blender`), 37k stars, pushed 2026-12-03 | GPL-3.0 [V] | Add-on socket (port 9876) + `uvx blender-mcp` stdio server; more tools (Poly Haven, Sketchfab, Hyper3D…) |
| Obsidian | No official MCP. Obsidian has an **official CLI** since 1.12.4 (2026-02-27) [B search] | — | — |
| Obsidian | `MarkusPfundstein/mcp-obsidian` (MIT, 4.6k stars, pushed 2026-08) | [V] | Python stdio server → Obsidian **Local REST API** plugin (`coddingtonbear/obsidian-local-rest-api`, MIT, pushed 2026-11-27) with API key |
| Obsidian | `cyanheads/obsidian-mcp-server` (Apache-2.0, pushed 2026-11-11); `aaronsb/obsidian-mcp-plugin` (MIT, in-app plugin, pushed 2026-11-30) | [V] | REST plugin / in-Obsidian HTTP MCP |

Note: an Obsidian vault is a folder of Markdown. The simplest robust "connector" is the Studio's own MCP tools
(read/write/search notes in a configured vault path) — no Obsidian process required; use the REST-plugin servers only
when live Obsidian features (open note, graph) are wanted.

## 3. API-key path (`kyanite_ai`)

| Provider | Endpoint | Streaming | Status |
|---|---|---|---|
| Anthropic Messages | `POST https://api.anthropic.com/v1/messages`, headers `x-api-key`, `anthropic-version: 2023-06-01`; SSE events `message_start`, `content_block_start/delta/stop`, `message_delta`, `message_stop`, `ping`, `error` | SSE | [B Anthropic docs, long-stable] |
| OpenAI-compatible | `POST {base}/chat/completions`, `stream: true` → `data: {...}` chunks, `data: [DONE]` | SSE | [B] |
| Gemini | base `https://generativelanguage.googleapis.com/v1beta/openai/`, streaming supported | SSE | [V aistudio.google.com/docs/openai] |
| Kimi (Moonshot) | `https://api.moonshot.ai/v1` (OpenAI-compatible; `.cn` for China) and `https://api.moonshot.ai/anthropic` (Anthropic-compatible) | SSE | [B several secondary sources; official page did not render URLs] |
| Custom | user-supplied base URL + header name | — | — |

Crates:

| Crate | Version | Notes |
|---|---|---|
| `reqwest` | 0.13.5 (2026-09) | async, `stream` feature, rustls; already pulled by `rmcp` HTTP client → zero extra cost [V] |
| `ureq` | 3.5.2 (2026-11) | blocking, tiny; SSE by reading lines; fine but a second HTTP stack |
| `async-openai` | 0.43.0 (2026-11) | MIT, large typed surface, OpenAI-only types, frequent breaking bumps — **not recommended** |
| `reqwest-eventsource` / `eventsource-stream` | 0.6.0 (2024-03) / 0.2.3 (2022) | stale; SSE line parsing is ~60 lines, write it |
| `keyring` | **4.2.0** (2026-08), MIT/Apache | v4 = `keyring-core` + per-OS stores; default feature `v1` pulls Windows Credential Manager, macOS Keychain, Secret Service (zbus) [V deps, compiles] |

**Recommendation: write a thin client ourselves** on `reqwest` + a ~60-line SSE parser, two wire formats
(Anthropic, OpenAI chat-completions) behind one `Provider` trait, with a mock HTTP server in tests (D10). Keys only in
`keyring`; never in project files or logs.

## 4. Dictation

### 4.1 Handy (reference architecture)

`cjpais/Handy`: MIT, 41k stars, v0.10.2 (2026-11-24), pushed 2026-12-03, Tauri 2.11. [V gh api]
Architecture (from `src-tauri/Cargo.toml` and `src/`):

- **Inference: `transcribe-cpp` 0.5.0** (Rust bindings of `handy-computer/transcribe.cpp`, ggml/GGUF). Handy has
  **dropped `transcribe-rs`** (ONNX/whisper-rs, 0.3.12) in favour of it. Windows x64 build: `dynamic-backends` +
  `vulkan` (ships `ggml-vulkan.dll` + per-ISA CPU DLLs); Apple Silicon: static Metal. [V]
- Capture: `handy-recorder` 0.1.1 (own crate, cpal-like); resampling `rubato` 5; VAD: **`earshot` 2.0.0** (pure Rust,
  pykeio, MIT/Apache) plus Silero VAD v6.2 GGUF shipped in resources; global keys: `handy-keys` 0.3.5
  (push-to-talk hold-or-toggle); models downloaded from Hugging Face (`hf-hub` fork with cancellable downloads),
  73-model catalog. [V]
- Lazy load/unload: `ModelUnloadTimeout { Never, Immediately, Sec15, Min2, Min5, Min10, Min15, Hour1 }` → exactly
  the D11 `OnDemand { unload_after_idle } | KeepLoaded` policy. [V settings.rs]
- Headless CLI: `handy.exe -f file.wav --model <id> --device-index N --repeat N --json` (used for the benchmark below).

### 4.2 Engines compared

| Engine (Rust) | Version | License | GPU on AMD Windows | Models | Verdict |
|---|---|---|---|---|---|
| **`transcribe-cpp`** (transcribe.cpp/ggml) | 0.5.2 (2026-11-29) | MIT | **Vulkan** [V measured] | Whisper, Parakeet, Canary, Qwen3-ASR, Cohere Transcribe, Moonshine, Granite, Voxtral, SenseVoice… (16 families, WER-verified GGUFs) | **Recommended.** Needs CMake + MSVC (+ Vulkan SDK/glslc for the Vulkan backend) at build time; CMake is **not installed** on this machine. |
| `whisper-rs` (whisper.cpp) | 0.16.0 (2026-03), now on Codeberg | Unlicense | Vulkan feature | Whisper only | Solid but Whisper-only; superseded by the above for our needs |
| `candle-transformers` Whisper | 0.11.1 (2026-10) | MIT/Apache | CUDA/Metal only → **CPU on our machine** [B] | Whisper (+ others manually) | Pure Rust, but slowest path here, no AMD GPU |
| `ort` (ONNX Runtime) + Parakeet ONNX | 2.0.0-**rc.15** (2026-10) | MIT/Apache | DirectML / ROCm EPs | Parakeet, Moonshine, Silero… | Still RC after years; downloads ORT binaries at build; heavier |
| `transcribe-rs` | 0.3.12 (2026-10) | MIT | via ort/whisper-rs features | Whisper, Parakeet (ONNX), OpenAI API | Abandoned by its own main user (Handy) |
| `sherpa-onnx` | 2.0.3 (2026-11) | Apache-2.0 | ORT-based | many | Alternative; C++ + ORT |

Models (WER from transcribe.cpp catalog, Q8_0; FLEURS-fr = French accuracy) [V model docs]:

| Model | Size Q8_0 | Langs | LibriSpeech WER | **FLEURS fr WER** | License |
|---|---:|---|---:|---:|---|
| parakeet-ultra (post-trained v3) | 740 MB | 25 EU + auto | 1.80 % | **4.66 %** | CC-BY-4.0 |
| parakeet-tdt-0.6b-v3 | 740 MB | 25 EU + auto | 1.94 % | 5.30 % | CC-BY-4.0 |
| cohere-transcribe-03-2026 (the "Cohen" of D11 is most likely this) | 2.41 GB | 14 (fr, en…), **no auto-detect** | 1.27 % | 5.23 % | Apache-2.0 (gated upstream) |
| whisper-large-v3-turbo | 886 MB | 100 + auto | 2.01 % | 5.51 % | MIT |
| qwen3-asr-0.6b | 850 MB | 30 + auto | 2.11 % | 7.76 % | Apache-2.0 |
| qwen3-asr-1.7b | 2.19 GB | 30 + auto | 1.62 % | n/a here | Apache-2.0 |
| whisper-small | 270 MB | 99 | 3.33 % | 13.3 % | Apache-2.0 (as listed) |
| moonshine-base | 77 MB | **en only** (other langs under restrictive community license) | 3.26 % | — | MIT |

### 4.3 Measurement on this machine [V]

Setup: Ryzen 7 5700X3D, RX 7700 XT (Vulkan0, 12 GB), Handy 0.10.2 headless (`transcribe.cpp`), model
**Qwen3-ASR-1.7B Q8_0** (the only STT GGUF already on disk; no download performed). Input: 16 kHz mono WAV
synthesized with Windows SAPI (Hortense fr-FR, Zira en-US), files in `E:\kyanite-toolchain\scratch\r6\`.
`--repeat 3`, best of 3.

| Device | Clip | Load (ms) | Transcribe best / runs (ms) | Speed | Output |
|---|---|---:|---|---:|---|
| Vulkan (RX 7700 XT) | fr 7.92 s | 7 860 (cold) | **324** / 520, 338, 324 | 24× RT | word-perfect, accents correct |
| Vulkan | en 7.07 s | 3 196 (warm file cache) | **279** / 360, 279, 285 | 25× RT | perfect (one "," → ".") |
| CPU (8 cores) | fr 7.92 s | 2 156 | 3 524 / 3524, 3995, 4321 | 2.2× RT | word-perfect |
| CPU | en 7.07 s | 2 531 | 3 538 / 3857, 3538, 4401 | 2.0× RT | perfect |

Takeaways: (1) Vulkan on RDNA3 works out of the box with ggml; (2) load cost is 2–8 s for a 2 GB model → the first
push-to-talk after idle must show "loading model…", or pre-warm on PTT key-down; (3) a 1.7B LLM-style model is too
slow on CPU for comfortable dictation (3.5 s for 8 s of speech) — a 0.6B Parakeet is the CPU default (Parakeet is
non-autoregressive TDT and the catalog rates it ~2.4× faster than Qwen3-ASR-0.6B; not measured here). Caveat: TTS
audio is much easier than real microphone speech.

### 4.4 API option

OpenAI-compatible `POST {base}/v1/audio/transcriptions` (multipart: `file`, `model`, optional `language`, `prompt`,
`response_format`) [B OpenAI docs]. Works with OpenAI, Groq-style hosts and local servers (e.g. whisper-local). Gemini's
OpenAI-compat layer has **no** transcriptions endpoint (audio goes through chat `input_audio`) [V].
**Wispr Flow**: cloud-only REST/WebSocket API (api-docs.wisprflow.ai), its help says it needs internet for all
features; **no local or self-hostable API** [V llms.txt + B secondary].

## 5. Recommendation

### 5.1 Integration architecture

```
kyanite_studio (Tauri backend, tokio)
├─ agent_host
│   ├─ AcpBackend   — agent-client-protocol 5.6 (features stdio, process), protocol v1 only, no unstable_* features
│   │                 spawn: gemini --acp | kimi acp | codex-acp | (opt-in) claude-agent-acp
│   │                 Studio = ACP client: renders session/update, answers request_permission in UI,
│   │                 advertises fs (routes through undoable Studio file ops) and terminal (portable-pty)
│   ├─ PtyBackend   — portable-pty 0.9 + xterm.js panel (single JS exception); default for Claude Code
│   └─ ApiBackend   — kyanite_ai: reqwest 0.13 + own SSE; Anthropic + OpenAI-compatible; keys in keyring 4.2
├─ mcp_server       — rmcp 3.12 #[tool] per kyanite_studio_protocol command;
│                     loopback streamable HTTP + bearer token; kyanite-studio-mcp stdio shim
├─ mcp_host         — rmcp client (transport-child-process / streamable-http-client) → Blender Lab MCP, Obsidian…
└─ dictation        — kyanite_dictation: kyanite_voice capture → earshot VAD trim → transcribe-cpp | HTTP API
                      → text inserted into the active agent prompt box (user reviews, presses Enter)
```

| CLI | Default | Fallback | MCP registration |
|---|---|---|---|
| Claude Code | **PTY** (`claude` in project dir) | ACP via claude-agent-acp (opt-in, caveat) or API key | `claude --mcp-config <generated file>` at spawn (no persistent edit) |
| Codex | **ACP** (`codex-acp`) | PTY (`codex`) | ACP `mcpServers`; PTY: project `.codex/config.toml` |
| Gemini CLI | **ACP** (`gemini --acp`) | PTY | ACP `mcpServers`; PTY: `.gemini/settings.json` |
| Kimi Code | **ACP** (`kimi acp`) | PTY | ACP `mcpServers`; PTY: `.kimi-code/mcp.json` |

Detect installed CLIs by probing `<cli> --version` on PATH; adapters via `npx` only after the user clicks "install
adapter" (it downloads from npm — user-visible action).

### 5.2 Dictation

- Engine: **`transcribe-cpp` 0.5.x** with `dynamic-backends` + `vulkan` on Windows x64 (CPU fallback auto), Metal on
  macOS, Vulkan/CPU on Linux. Feature-gated (`dictation-local`) so builds without CMake still work.
- Default model: **parakeet-ultra** (or `parakeet-tdt-0.6b-v3` if the former's catalog status changes) — FR 4.7 % WER,
  740 MB, CC-BY-4.0 (attribution in About). Options: whisper-large-v3-turbo (more languages, MIT), qwen3-asr-1.7b
  (GPU users, measured 0.3 s per 8 s). English-only tiny option: moonshine-base (77 MB, MIT).
- Model files: download on first enable from `handy-computer/*-gguf` HF repos with pinned revision + SHA-256, into the
  Studio data dir (never in the repo). Reuse an existing HF cache entry if present.
- Lazy load: `LoadPolicy::OnDemand { unload_after_idle: 5 min }` (default) | `KeepLoaded`. Load on PTT **key-down**
  in a worker thread (overlaps loading with speaking), transcribe on key-up, unload timer reset per use. Nothing is
  downloaded or loaded if dictation is never enabled.
- Backend 2: OpenAI-compatible `/v1/audio/transcriptions` with key in `keyring`.

## 6. Risks

1. **Claude subscription via Agent SDK** (policy) — mitigated by PTY default.
2. **ACP churn**: rust SDK went to 5.x quickly; adapters release several times a week; v2 draft in flight. Pin crate
   version, use only stable v1 methods, gate features on advertised capabilities, integration-test against each agent
   in CI-less manual smoke tests.
3. **Kimi CLI rename** (Python `kimi-cli` archived, `kimi-code` replaces it, data dir `~/.kimi-code`). D12 wording
   should say "Kimi Code CLI".
4. **transcribe.cpp is young** (repo created 2026-04-07, 2.2k stars) though very active and battle-tested by Handy's
   41k-star user base; C++ build needs CMake + Vulkan SDK on dev machines; Windows-on-ARM is CPU-only.
5. **xterm.js** = a JS dependency in a Rust/WASM frontend (accepted exception, isolated).
6. **portable-pty** last release Feb 2025 (stable, but watch ConPTY issues).
7. **Model licenses**: CC-BY-4.0 needs attribution; Moonshine non-English and Cohere upstream are restricted/gated.
8. Real paid-API and subscription calls were **not** exercised (no keys; no agent sessions started).

## 7. Verification log

- crates.io API for every crate version/date/license above; `gh api` for repo metadata/releases/READMEs/source files.
- `cargo check` of `agent-client-protocol 5.6.1 (stdio, process)` + `rmcp 3.12.1 (server, transport-io,
  transport-streamable-http-server, transport-child-process, client)` + `reqwest 0.13.5` + `keyring 4.2.0` +
  `portable-pty 0.9.0` + tokio: **OK** (project `E:\kyanite-toolchain\scratch\r6\depcheck`, shared target dir).
- Local `claude --help` (2.1.325) for headless flags; `codex-rs/exec/src/cli.rs` for `--json`; gemini-cli
  `config.ts` for `--acp`; kimi-code `docs/en/reference/kimi-acp.md` for ACP coverage.
- Benchmark via installed Handy 0.10.2 headless mode (no microphone, no download).
- Web: agentclientprotocol.com (agents list, MCP-over-ACP RFD), code.claude.com (MCP, Agent SDK), Codex MCP docs,
  geminicli.com MCP docs, aistudio Gemini OpenAI docs, Wispr Flow API docs, Blender Lab Gitea API.
- Not done: running any ACP session (would download adapters from npm and spend the user's subscription), Gemini/Kimi
  not installed, Parakeet not measured (model not on disk; downloads avoided).
