# Kyanite Studio — vision and later phases

*[Version française](fr/STUDIO_VISION.md)*

Captured from the owner's messages of 2026-12-03. **Current focus: personal use.**
Only the "Now" section is in scope of the foundations work; the rest is roadmap.

## Now (foundations)

Kyanite Studio is the desktop editor (Tauri) used by the owner to build maps and games. Its workflow
is comparable to Roblox Studio, with Kyanite's own look and names:

- Explorer (scene hierarchy), Properties (inspector), 3D viewport, asset browser ("toolbox").
- Part-based map building: insert primitives (cube, sphere, cylinder, wedge, plane), move / rotate /
  scale them, color them, group them.
- Play / Stop, output console.

## Now (designed in foundations) — AI assistants and connectors in the Studio

The Studio is AI-first for the owner's own "vibe coding" use:

- **Link an AI coding agent CLI, not an API key**: the Studio hosts the agent CLIs the user already
  has and is logged into — **Claude Code**, **Codex CLI**, **Gemini CLI**, **Kimi CLI** — running in
  the open game project. Preferred integration: the **Agent Client Protocol (ACP)**, a standard
  JSON-RPC protocol between an editor and an agent CLI (the Studio is the ACP client and renders the
  conversation, tool calls and diffs); fallback: an embedded terminal (PTY) running the CLI as-is.
  Exact ACP support per CLI is verified during research, not assumed.
- **Or an API key, equally supported**: direct API providers (Anthropic Messages API,
  OpenAI-compatible APIs, custom endpoints). The user chooses, per agent: subscription CLI or API.
- **The AI can work on everything** the Studio can do: every Studio action is a serializable,
  undoable command (`kyanite_studio_protocol`), exposed through an **MCP server** that the Studio
  registers automatically in each linked CLI, so Claude Code / Codex / Gemini / Kimi act on the open
  scene (create entities, move parts, run Play, read errors) in addition to editing files.
- **Connectors to other apps** through MCP: Blender (model and export assets), Obsidian (the
  game-design notes vault the AI reads and writes), and any other MCP server.

- **Talk to the AI instead of typing (optional dictation)**, in the spirit of Wispr Flow / Handy:
  push-to-talk in the Studio → speech-to-text → the text goes to the linked AI. Two backends:
  a **local model hosted on the user's PC** (Whisper-family or similar open model, runs offline), or a
  **transcription API** (OpenAI-compatible `/audio/transcriptions` endpoint, or a custom one).
  Model loading policy chosen by the user: **on demand** (loaded on the first press, unloaded after a
  period without use — never loaded if never used) or **keep loaded**. Microphone selection reuses the
  voice pipeline's device-by-name choice (e.g. Voicemeeter Out B1). Spoken replies (text-to-speech) are
  a later option. Architecture taken from open-source dictation tools (e.g. Handy: Tauri + Rust, local
  models, push-to-talk, voice activity detection), re-implemented inside the Studio, not bundled.

Foundations scope (see D10, D11): Studio command protocol designed as MCP tools, the agent-CLI host
design (ACP / PTY) in an ADR, and as much of the host as the budget allows. Real calls to paid APIs cannot be
verified without the owner's keys and are reported as such.

## Later — AI model generation inside the Studio

- Generate a 3D model from a prompt through **Tripo** or **Meshy** (one API request each, key supplied
  by the user, never stored in the repository).
- An **LLM connected to the Studio** that builds models by writing Blender scripts run by a local
  Blender in the background, exported as glTF and imported into the project.
- Possibly later: a model trained specifically to produce better game-ready low-poly assets.
- Architecture hook: an asset-generation provider interface (`kyanite_assetgen`, not built yet) that
  returns a glTF file plus metadata; the Studio's asset browser shows generated assets like any other.

## Later — community asset marketplace

- Creators choose, per asset, whether to publish it to the community marketplace (opt-in, never automatic).
- Assets carry a license and an author.
- **Moderation**: an AI classifier blocks adult (18+) content before publication, plus user reports and
  human review.
- Requires a hosted service (accounts, storage, moderation pipeline): out of scope until the engine is
  used publicly.
- Architecture hook: the asset browser has a "source" abstraction (local project, local library,
  later: marketplace).
