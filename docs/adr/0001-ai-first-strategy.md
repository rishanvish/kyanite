# 0001 — AI-first engine strategy

- Status: Accepted (2026-12-03)
- Deciders: orchestrator (autonomous session), within the owner's brief

## Context

Kyanite's primary "user" is a language model: people build games by describing them to an AI agent,
which writes the game code, scenes and settings. The agent discovers the engine cold, from the
repository, `llms.txt` and the project's `AGENTS.md`. It does not read engine internals.
Success criterion for every design choice: *does an agent that has never seen the engine succeed
on the first try, and when it fails, can it repair the problem alone?*

## Options considered

1. **Conventional engine API** (many convenience variants, macros, implicit registration) plus docs.
   Familiar to humans, but agents mix variants, guess hidden ordering and get opaque macro errors.
2. **Visual-editor-first** (Unity style). Agents cannot drive a GUI reliably.
3. **Text-and-CLI-first, single-way API** (chosen): everything an agent needs is text it can write
   and a command it can run to get a machine-readable verdict.

## Decision

1. **One obvious way per task.** No competing variants in the gameplay API, no opaque macros
   (plain derives only), long explicit names, no hidden initialization order.
2. **One prelude**: `use kyanite::prelude::*;` is enough to write a game.
3. **Types prevent mistakes**: typed handles, explicit units (`Degrees`, meters/seconds conventions),
   sensible defaults.
4. **Errors explain the fix**: every engine error is a `KyError` with a stable code `KYnnnn`, the
   concrete cause, a proposed fix and a docs link; `kyanite explain KYnnnn` prints the entry.
5. **Everything is diffable text**: scenes, prefabs, project settings, with a documented and
   validated schema; an agent can create a whole scene by writing a file.
6. **A feedback loop the agent can run alone**: `kyanite check` (validation), `--json` on every
   command (stable output schema), `kyanite run --headless --frames N --screenshot out.png`
   (software rendering fallback without GPU), deterministic fixed-step simulation and scriptable inputs.
7. **Docs written for models**: generated `llms.txt` / `llms-full.txt`, a cookbook of complete,
   CI-compiled recipes, doc examples on every public item (`missing_docs` + doctests), an `AGENTS.md`
   generated in every new game project, and game templates.
8. **Acceptance test**: a fresh agent given only `llms.txt` and a generated `AGENTS.md` must build a
   small game and validate it with `kyanite check` and a headless screenshot.

Roadmap (designed for, not built now): MCP server over `kyanite_editor_protocol`, gameplay hot reload.

## Consequences

- API reviews ask "is there now a second way to do this?" — if yes, remove one.
- Some verbosity is accepted in exchange for predictability.
- Every new error path needs a catalog entry (`kyanite_core::codes`) — enforced by tests.
- CI must compile docs, cookbook and templates, which costs CI time; accepted.
