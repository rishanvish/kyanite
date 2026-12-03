# 0013 — AI agents, MCP and dictation in Kyanite Studio

- Status: Accepted (2026-12-03) — research: [`docs/research/07`](../research/07-studio-agents-dictation.md); owner's requests D10–D12

## Decision
- **Two ways to link an agent, user's choice per agent**: (1) the user's **subscription CLI** hosted in the
  Studio, (2) an **API key**.
- CLI hosting, per CLI:
  - Codex (`codex-acp` adapter), Gemini CLI (`gemini --acp`, native), Kimi **Code** CLI (native ACP; the
    old Kimi CLI was archived 2026-09-22): **Agent Client Protocol** first (`agent-client-protocol` crate,
    protocol v1), embedded terminal fallback.
  - Claude Code: **embedded terminal running the user's own `claude`** by default (Anthropic restricts
    third-party products offering claude.ai login through the Agent SDK, on which the ACP adapter is
    built); ACP adapter available as an opt-in.
  - Embedded terminal: `portable-pty` + xterm.js (documented exception to "no JavaScript": no Rust/WASM
    terminal widget exists).
- **Studio MCP server** (`rmcp`), local HTTP with a per-session token + a tiny stdio bridge binary. Handed to
  ACP agents through `session/new.mcpServers`; for terminal agents through `--mcp-config` / project-level
  config files — **never the user's global config**. Tools = `kyanite_studio_protocol` commands.
- Connectors: Blender through the official Blender Lab MCP add-on (GPL-3.0, separate process — no license
  mixing); Obsidian through third-party MCP servers over the Local REST API plugin.
- API path: thin in-house client on `reqwest` (Anthropic Messages, OpenAI-compatible chat + transcription),
  keys in the OS keychain (`keyring`).
- Dictation: `transcribe-cpp` (C++, the engine behind Handy; accepted exception — no Rust engine of that
  quality) with Vulkan on Windows; default model Parakeet TDT 0.6B v3 (CC-BY-4.0); load on push-to-talk
  key-down, unload after 5 min idle by default; "keep loaded" option. API transcription alternative.

## Consequences
Build needs CMake + Vulkan SDK for dictation (optional feature). Check `codex-acp` license before bundling.
Implementation order: protocol + MCP server first; agent hosting next; dictation last (optional).
