# rename-engine (`tools/rename`)

Renames the engine everywhere in one command. The current name is read from the root file
`ENGINE_NAME`, so this tool never hardcodes it.

```
cargo run -p rename-engine -- <new-name> [--dry-run]
```

- `<new-name>`: lowercase ASCII letters and digits, starting with a letter (e.g. `polyrune`).
- Replaces the three spellings in every UTF-8 text file: `name` → `new`, `Name` → `New`, `NAME` → `NEW`
  (crate prefix `kyanite_*`, display names, Android application ids, environment variables, URLs).
- Renames files and folders whose name contains the old name (deepest first).
- Skips `.git/`, `target/` and binary files.
- Error-code prefix `KY` is **not** changed (codes are stable identifiers).

After renaming: `cargo build --workspace`, then rename the GitHub repository if wanted (URLs were updated).
Tested by `tests/rename_copy.rs` (renames a temporary copy of a mini workspace).
