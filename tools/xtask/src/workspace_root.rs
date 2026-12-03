//! Locates the workspace root (the directory of the top-level `Cargo.toml`).

use std::path::PathBuf;

/// Returns the workspace root, derived from this crate's location (`tools/xtask`).
pub fn workspace_root() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_dir.ancestors().nth(2).map(PathBuf::from).unwrap_or(manifest_dir)
}
