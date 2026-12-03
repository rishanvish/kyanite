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

- **Link an AI model** of the user's choice: Claude (Anthropic API), ChatGPT (OpenAI API), Kimi,
  Gemini, or any **custom endpoint speaking the OpenAI-compatible API**. Keys come from environment
  variables or the OS keychain, never from the repository.
- **The AI can work on everything** the Studio can do: every Studio action is a serializable,
  undoable command (`kyanite_studio_protocol`), exposed as tools to the linked model and as an
  **MCP server**, so external agents (Claude Code, Codex...) can drive the Studio too.
- **Connectors to other apps** through MCP: Blender (model and export assets), Obsidian (the
  game-design notes vault the AI reads and writes), and any other MCP server.

Foundations scope (see D10): provider abstraction (Anthropic + OpenAI-compatible), Studio command
protocol designed as tool definitions, and the ADR for connectors. Real calls to paid APIs cannot be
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
