# 0006 — Scene and prefab format

- Status: Accepted (2026-12-03) — research: [`docs/research/02`](../research/02-ecs-reflect-physics-audio.md)

## Context
AI agents create and edit scenes by writing files. Errors must point at the exact field.

## Options
JSON, RON, TOML were tested with the same typo: JSON reported the exact field and position; RON named the
wrong type; TOML pointed at a table header.

## Decision
- **Scenes and prefabs are strict JSON** (`*.scene.json`, `*.prefab.json`), first keys `"$schema"` and
  `"format_version": 1`, validated against a **JSON Schema generated from the Rust types** (`schemars`).
- Entities have a **string `id` unique in the file**, chosen freely (e.g. `"player"`, `"coin_1"`; the
  Studio generates short unique ids). Hierarchy via `"parent": "<id>"`. No array-index references.
- Components are a JSON object keyed by registered component name:
  `"components": { "Transform": { ... }, "MeshRenderer": { ... } }`.
- `deny_unknown_fields` everywhere; errors report `file:line:column`, the JSON path and the expected fields.
- Deterministic writer (stable key order, short numeric arrays on one line) for clean diffs.
- No runtime reflection crate: serde + schemars; the Studio inspector renders from the JSON Schema.
- Project settings: `kyanite.toml` (TOML).

## Consequences
No comments in scene files (an optional `"note"` string per entity instead).
