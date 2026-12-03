//! Layering rules between crate groups (folders under `crates/`).
//!
//! A crate may depend on crates of its own group and of the groups listed for it.
//! Cargo already rejects cycles between normal dependencies; these rules also forbid
//! "upward" edges such as `foundation -> runtime` or `runtime -> graphics`.

/// `(group, groups it may depend on besides itself)`.
pub const ALLOWED: &[(&str, &[&str])] = &[
    ("foundation", &[]),
    ("runtime", &["foundation"]),
    ("graphics", &["foundation", "runtime"]),
    ("simulation", &["foundation", "runtime"]),
    ("network", &["foundation", "runtime"]),
    ("audio", &["foundation", "runtime", "network"]),
    ("xr", &["foundation", "runtime", "graphics"]),
    ("facade", &["foundation", "runtime", "graphics", "simulation", "network", "audio", "xr"]),
    ("tooling", &["foundation", "runtime", "graphics", "simulation", "network", "audio", "xr", "facade"]),
];

/// Group of a crate from its manifest path, e.g. `.../crates/runtime/kyanite_app/Cargo.toml` -> `runtime`.
/// The facade crate `crates/kyanite` is the `facade` group. Crates outside `crates/` return `None`
/// (apps, examples and tools may depend on anything).
pub fn group_of(manifest_path: &str) -> Option<String> {
    let normalized = manifest_path.replace('\\', "/");
    let after = normalized.rsplit_once("/crates/")?.1;
    let mut parts = after.split('/');
    let first = parts.next()?;
    let second = parts.next()?;
    if second == "Cargo.toml" { Some("facade".to_owned()) } else { Some(first.to_owned()) }
}

/// Whether `from` may depend on `to`.
pub fn is_allowed(from: &str, to: &str) -> bool {
    from == to || ALLOWED.iter().any(|(group, allowed)| *group == from && allowed.contains(&to))
}

#[cfg(test)]
mod tests {
    use super::{group_of, is_allowed};

    #[test]
    fn groups_from_paths() {
        assert_eq!(group_of("E:/k/crates/runtime/kyanite_app/Cargo.toml").as_deref(), Some("runtime"));
        assert_eq!(group_of("E:\\k\\crates\\kyanite\\Cargo.toml").as_deref(), Some("facade"));
        assert_eq!(group_of("E:/k/apps/player/Cargo.toml"), None);
    }

    #[test]
    fn direction() {
        assert!(is_allowed("runtime", "foundation"));
        assert!(!is_allowed("foundation", "runtime"));
        assert!(!is_allowed("graphics", "xr"));
    }
}
