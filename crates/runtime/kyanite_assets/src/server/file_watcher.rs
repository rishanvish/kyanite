//! Hot reload: watches the assets folder and reports files whose changes have settled.

use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use kyanite_core::{KyError, KyResult, codes};
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};

use crate::AssetPath;

/// Editors write files in several steps; a file is reloaded once it has not changed for this long.
const SETTLE_TIME: Duration = Duration::from_millis(50);

pub(crate) struct FileWatcher {
    _watcher: RecommendedWatcher,
    events: Receiver<notify::Result<Event>>,
    root: PathBuf,
    last_change: HashMap<AssetPath, Instant>,
    settled: Vec<AssetPath>,
}

impl FileWatcher {
    /// Watches `root` (absolute) recursively.
    pub(crate) fn start(root: &Path) -> KyResult<Self> {
        let failed = |error: notify::Error| {
            KyError::new(
                &codes::core::IO_FAILURE,
                format!("cannot watch `{}` for hot reload", root.display()),
            )
            .with_fix("Create the assets folder, or set `AssetsPlugin { watch_for_changes: false, .. }`.")
            .with_source(error)
        };
        let (sender, events) = mpsc::channel();
        let mut watcher = notify::recommended_watcher(sender).map_err(failed)?;
        watcher.watch(root, RecursiveMode::Recursive).map_err(failed)?;
        Ok(Self {
            _watcher: watcher,
            events,
            root: root.to_path_buf(),
            last_change: HashMap::new(),
            settled: Vec::new(),
        })
    }

    /// Drains file events and returns the paths whose last change is older than [`SETTLE_TIME`].
    pub(crate) fn collect_settled(&mut self, now: Instant) -> &[AssetPath] {
        self.settled.clear();
        while let Ok(event) = self.events.try_recv() {
            match event {
                Ok(event) if is_content_change(&event.kind) => {
                    for path in &event.paths {
                        if let Some(asset_path) = relative_asset_path(&self.root, path) {
                            self.last_change.insert(asset_path, now);
                        }
                    }
                }
                Ok(_) => {}
                Err(error) => tracing::warn!("hot reload watcher error: {error}"),
            }
        }
        let settled = &mut self.settled;
        self.last_change.retain(|path, changed_at| {
            let done = now.duration_since(*changed_at) >= SETTLE_TIME;
            if done {
                settled.push(path.clone());
            }
            !done
        });
        &self.settled
    }
}

fn is_content_change(kind: &EventKind) -> bool {
    matches!(kind, EventKind::Create(_) | EventKind::Modify(_) | EventKind::Any)
}

/// `<root>/models/ship.glb` -> `models/ship.glb`; `None` outside the root or for odd names.
fn relative_asset_path(root: &Path, path: &Path) -> Option<AssetPath> {
    let relative = path.strip_prefix(root).ok()?;
    let mut segments = Vec::new();
    for component in relative.components() {
        match component {
            Component::Normal(name) => segments.push(name.to_str()?),
            _ => return None,
        }
    }
    if segments.is_empty() { None } else { Some(AssetPath::new(segments.join("/"))) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_are_made_relative_with_forward_slashes() {
        let root = Path::new("project").join("assets");
        let file = root.join("models").join("ship.glb");
        assert_eq!(relative_asset_path(&root, &file).unwrap().as_str(), "models/ship.glb");
        assert!(relative_asset_path(&root, Path::new("elsewhere/a.txt")).is_none());
    }
}
