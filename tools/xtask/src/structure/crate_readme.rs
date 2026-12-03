//! Every crate (folder with a Cargo.toml under `crates/`, `apps/`, `tools/`) has a README.md.

use std::path::Path;

/// Whether a crate folder has its README.
pub fn has_readme(crate_dir: &Path) -> bool {
    crate_dir.join("README.md").is_file()
}
