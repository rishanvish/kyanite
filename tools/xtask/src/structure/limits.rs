//! Structure limits.

/// Files above this line count produce a warning.
pub const WARN_LINES: usize = 250;
/// Files above this line count fail the check.
pub const MAX_LINES: usize = 400;
/// Top-level folders scanned for Rust sources.
pub const SCANNED_ROOTS: &[&str] = &["crates", "apps", "examples", "tools", "templates", "docs/cookbook"];
/// Path fragments that are never scanned.
pub const IGNORED_FRAGMENTS: &[&str] = &["target", "node_modules", "dist", "gen"];
