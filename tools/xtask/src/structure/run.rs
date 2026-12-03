//! Walks the repository and applies the structure rules.

use std::fs;
use std::path::{Path, PathBuf};

use super::limits::{IGNORED_FRAGMENTS, MAX_LINES, SCANNED_ROOTS, WARN_LINES};
use super::{crate_readme, file_length, mod_purity};
use crate::workspace_root::workspace_root;

/// Runs every structure rule; returns an error listing all failures.
pub fn check() -> Result<(), String> {
    let root = workspace_root();
    let mut failures = Vec::new();
    let mut warnings = 0usize;
    for scanned in SCANNED_ROOTS {
        let mut files = Vec::new();
        collect(&root.join(scanned), &mut files);
        for path in files {
            let relative = path.strip_prefix(&root).unwrap_or(&path).display().to_string();
            if path.file_name().is_some_and(|name| name == "Cargo.toml") {
                let crate_dir = path.parent().unwrap_or(&root);
                if !crate_readme::has_readme(crate_dir) {
                    failures.push(format!("{}: crate has no README.md", crate_dir.display()));
                }
                continue;
            }
            let Ok(text) = fs::read_to_string(&path) else { continue };
            let lines = file_length::line_count(&text);
            if lines > MAX_LINES {
                failures.push(format!("{relative}: {lines} lines (max {MAX_LINES}); split it"));
            } else if lines > WARN_LINES {
                warnings += 1;
                eprintln!("warning: {relative}: {lines} lines (aim for <= {WARN_LINES})");
            }
            if path.file_name().is_some_and(|name| name == "mod.rs")
                && let Some(statement) = mod_purity::first_impure_statement(&text)
            {
                let short: String = statement.chars().take(60).collect();
                failures.push(format!("{relative}: mod.rs must only declare/re-export, found `{short}`"));
            }
        }
    }
    if failures.is_empty() {
        println!("check-structure: ok ({warnings} warning(s))");
        Ok(())
    } else {
        Err(format!("{} problem(s):\n  {}", failures.len(), failures.join("\n  ")))
    }
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if IGNORED_FRAGMENTS.contains(&name.as_str()) || name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            collect(&path, out);
        } else if name.ends_with(".rs") || name == "Cargo.toml" {
            out.push(path);
        }
    }
}
