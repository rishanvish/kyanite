//! Compares the workspace dependency graph with the layering rules.

use std::collections::HashMap;

use super::metadata::workspace_crates;
use super::rules::{group_of, is_allowed};

/// Fails if a crate depends on a crate of a forbidden group (dev-dependencies included,
/// except dev-dependencies on the facade which examples and tests may use).
pub fn check() -> Result<(), String> {
    let crates = workspace_crates()?;
    let groups: HashMap<&str, Option<String>> =
        crates.iter().map(|krate| (krate.name.as_str(), group_of(&krate.manifest_path))).collect();
    let mut violations = Vec::new();
    for krate in &crates {
        let Some(Some(from)) = groups.get(krate.name.as_str()) else { continue };
        for (dependency, is_dev) in &krate.dependencies {
            let Some(Some(to)) = groups.get(dependency.as_str()) else { continue };
            if *is_dev && to == "facade" {
                continue;
            }
            if !is_allowed(from, to) {
                violations.push(format!("{} ({from}) -> {dependency} ({to})", krate.name));
            }
        }
    }
    if violations.is_empty() {
        println!("check-layers: ok ({} workspace crates)", crates.len());
        Ok(())
    } else {
        Err(format!("forbidden dependency direction:\n  {}", violations.join("\n  ")))
    }
}
