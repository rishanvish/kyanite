# Autonomous decisions

Decisions taken alone during the unattended session (the owner cannot be asked). Each entry:
decision, reason, how to revert. Architecture decisions have their own ADR in `docs/adr/`.

| # | Date | Decision | Reason | How to revert |
|---|------|----------|--------|---------------|
| D1 | 2026-12-03 | Android SDK/NDK for the project installed in `E:\kyanite-toolchain\android-sdk` (licenses copied from the existing SDK, already accepted by the owner). | Owner asked for everything on E:. | Delete the folder; point `ANDROID_HOME` back to the default SDK. |
| D2 | 2026-12-03 | Cargo registry cache stays in the default `CARGO_HOME` (C:). | Moving `CARGO_HOME` would break the rustup proxies and global tools; the registry is ~1-2 GB. Build output (`target/`) is on E:. | Set `CARGO_HOME` to a folder on E:. |
| D3 | 2026-12-03 | `git config --global --add safe.directory E:/KYANITE`. | The E: file system does not record ownership; git refuses to work otherwise. | `git config --global --unset-all safe.directory E:/KYANITE`. |
| D4 | 2026-12-03 | E: does not support hard links: cargo copies incremental caches instead (warning shown). Accepted. | No other disk has space. Costs some incremental-build speed. | Move `CARGO_TARGET_DIR` to an NTFS volume. |
| D5 | 2026-12-03 | Rename tool lives in `tools/rename` (package `rename-engine`, deliberately not prefixed) and reads the current name from the root file `ENGINE_NAME`. Error-code prefix `KY` is not renamed. | The tool must not rename itself; codes are stable identifiers. | — |
| D6 | 2026-12-03 | Maintenance checks in `tools/xtask` (`cargo xtask check-all`). | Standard Rust pattern, no extra tool to install. | — |
| D7 | 2026-12-03 | `main` protection uses a repository ruleset (no deletion, no force push, PR required, 0 approvals, no bypass). | Owner merges alone; a required approval would block him since PRs are authored with his account. | Edit ruleset `protect-main` in GitHub settings. |
| D8 | 2026-12-03 | Product targets split in two families, per the owner's follow-up message: **flat PC** (`apps/player`, template `lowpoly-3d`; Windows first, Linux/macOS compiled in CI as secondary) and **VR** (one shared VR runtime and `apps/player_vr` built both for PC VR via SteamVR/OpenXR on Windows and for Meta Quest on Android; template `vr-basic`). No runtime switching between flat and VR inside one game. Other headsets, consoles, web, phones: later. | Owner prioritizes PC VR + Meta Quest store + flat PC; a single adaptive runtime adds complexity for no current need. | Re-merge the apps behind a runtime switch; the shared core and the N-view renderer contract keep this possible. |
