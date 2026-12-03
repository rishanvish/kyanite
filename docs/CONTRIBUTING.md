# Contributing to Kyanite

*[Version française](fr/CONTRIBUTING.md)*

Kyanite is built by two developers, each assisted by AI agents (Claude, ChatGPT/Codex). Everything a
contributor — human or agent — needs is in the repository: start with [`AGENTS.md`](../AGENTS.md)
(identical to `CLAUDE.md`).

## Branch model

| Branch | Role | Who writes |
|--------|------|-----------|
| `main` | Validated version. Protected: PR only, no force push, no deletion. | Merged by the owner only. |
| `dev` | Integration branch. Everything lands here first. | Developers and agents. |
| `work/<topic>` | Short-lived branches (`work/vr-controllers`, `work/lowpoly-fog`). | One developer or agent. |

- One pull request `dev → main` stays open; the owner merges it when `dev` is validated.
- Work branches are merged into `dev` once CI is green.
- Restore points on `dev` are tags `checkpoint-NN-name`, listed in [`CHECKPOINTS.md`](CHECKPOINTS.md).
- Never rewrite pushed history; revert instead.

## Before pushing

```
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo xtask check-all
```

## Rules

1. **Verify before claiming.** "Done" means the command that proves it was run. Otherwise write
   "not verified: <reason>".
2. **No ghost code.** No silent `todo!()`, no empty function pretending to work. Unimplemented =
   absent, or explicitly marked and listed in [`ROADMAP.md`](ROADMAP.md).
3. **Airy structure.** One concept per file; aim for < 250 lines, never > 400. `mod.rs` only declares
   and re-exports, with a short comment describing the folder. Each crate has a README.
4. **One-way dependencies** between crate groups (checked by `cargo xtask check-layers`).
5. **`unsafe` is denied** by default; any exception carries a `// SAFETY:` comment.
6. **No allocation per frame** in hot paths.
7. **Errors** use `kyanite_core::KyError` with a catalog code and an actionable fix.
8. **Language.** Code, identifiers, comments, commits, issues, PRs: English. Documentation: English
   reference in `docs/`, French translation in `docs/fr/`.
9. **Decisions.** Important architecture choices get an ADR in `docs/adr/`.
10. **Secrets** never enter the repository.

## Commit messages

Imperative mood, English, short summary line (< 72 chars), body explaining why.
