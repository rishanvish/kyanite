//! Minimal reader of `cargo metadata --no-deps`.

use std::process::Command;

/// A workspace crate and its internal (path) dependencies.
pub struct WorkspaceCrate {
    /// Package name.
    pub name: String,
    /// Path of its Cargo.toml.
    pub manifest_path: String,
    /// `(dependency name, is dev-dependency)` for every dependency.
    pub dependencies: Vec<(String, bool)>,
}

/// Runs `cargo metadata` and returns the workspace crates.
pub fn workspace_crates() -> Result<Vec<WorkspaceCrate>, String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let output = Command::new(cargo)
        .args(["metadata", "--no-deps", "--format-version", "1"])
        .output()
        .map_err(|error| format!("cannot run cargo metadata: {error}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    let json: serde_json::Value = serde_json::from_slice(&output.stdout)
        .map_err(|error| format!("bad cargo metadata output: {error}"))?;
    let packages = json["packages"].as_array().cloned().unwrap_or_default();
    Ok(packages
        .iter()
        .map(|package| WorkspaceCrate {
            name: package["name"].as_str().unwrap_or_default().to_owned(),
            manifest_path: package["manifest_path"].as_str().unwrap_or_default().to_owned(),
            dependencies: package["dependencies"]
                .as_array()
                .map(|dependencies| {
                    dependencies
                        .iter()
                        .map(|dependency| {
                            (
                                dependency["name"].as_str().unwrap_or_default().to_owned(),
                                dependency["kind"].as_str() == Some("dev"),
                            )
                        })
                        .collect()
                })
                .unwrap_or_default(),
        })
        .collect())
}
