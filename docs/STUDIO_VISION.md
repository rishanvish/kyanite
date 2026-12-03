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
