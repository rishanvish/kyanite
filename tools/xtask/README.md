# xtask

Repository maintenance commands, run with `cargo xtask <command>` (alias in `.cargo/config.toml`).

| Command | What it checks / does |
|---|---|
| `check-structure` | File length (warn > 250 lines, fail > 400), `mod.rs` only declares/re-exports, every crate has a `README.md`. |
| `check-layers` | Dependency direction between crate groups (`foundation` < `runtime` < ...), see `src/layering/rules.rs`. |
| `check-all` | Both checks. Run in CI. |

More commands (`gen-llms`, `gen-errors`) are added in `src/commands/`.
