//! Shared helpers of the integration tests (each test file includes it with `mod common;`).
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use kyanite_app::prelude::*;
use kyanite_assets::prelude::*;

/// A fresh, empty folder unique to this test and process.
pub fn temp_assets_folder(test_name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("kyanite_assets_test_{test_name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

/// Writes `content` to `root/relative`, creating folders.
pub fn write_file(root: &Path, relative: &str, content: &str) {
    let full = root.join(relative);
    std::fs::create_dir_all(full.parent().unwrap()).unwrap();
    std::fs::write(full, content).unwrap();
}

/// An app with `AssetsPlugin` rooted at `root`.
pub fn app_with_assets(root: &Path, watch_for_changes: bool) -> App {
    let mut app = App::new();
    app.add_plugin(AssetsPlugin { root: root.to_path_buf(), watch_for_changes });
    app
}

/// Runs frames until `done` returns true; returns the number of frames, or panics after `timeout`.
pub fn run_until(app: &mut App, timeout: Duration, mut done: impl FnMut(&mut App) -> bool) -> u32 {
    let started = Instant::now();
    let mut frames = 0;
    loop {
        app.update();
        frames += 1;
        if done(app) {
            return frames;
        }
        assert!(started.elapsed() < timeout, "condition not reached after {frames} frames ({timeout:?})");
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// Load state of a text handle.
pub fn load_state(app: &App, handle: &Handle<TextAsset>) -> LoadState {
    app.world().resource::<AssetServer>().load_state(handle)
}
