# Checkpoints

Restore points on `dev`. Each tag is pushed; to go back, branch from the tag (never rewrite pushed history).

| Tag | Wave | What works at this point |
|-----|------|--------------------------|
| `checkpoint-04-runtime` | 1–4 | Foundation crates; ECS facade; App loop (deterministic fixed step, headless runner); input + actions + scripted input; winit window runner (example opens/closes a window on Windows); assets with hot reload; JSON scenes/prefabs with schema and coded errors. Workspace build/test/clippy/fmt/xtask green on Windows; Android check of runtime crates OK. No rendering yet. |
