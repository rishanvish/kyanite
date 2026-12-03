//! `AssetsPlugin`.

use std::path::PathBuf;

use kyanite_app::{App, Plugin, PreUpdate};

use crate::server::apply_asset_changes;
use crate::{AssetServer, AssetsAppExt, TextAssetLoader};

/// Adds the [`AssetServer`] (root folder, background loading), the `PreUpdate` system that moves
/// finished loads into `Assets<T>`, optional hot reload, and the `.txt` loader ([`crate::TextAsset`]).
///
/// ```
/// use kyanite_app::prelude::*;
/// use kyanite_assets::prelude::*;
///
/// let mut app = App::new();
/// app.add_plugin(AssetsPlugin::default()); // `assets/` of the project, hot reload in debug builds
/// assert!(app.world().contains_resource::<AssetServer>());
/// ```
#[derive(Clone, Debug)]
pub struct AssetsPlugin {
    /// The assets folder. Default: [`default_asset_root`].
    pub root: PathBuf,
    /// Reload changed files while the game runs (sends `AssetEvent::Modified`).
    /// Default: on in debug builds, off in release builds.
    pub watch_for_changes: bool,
}

impl Default for AssetsPlugin {
    fn default() -> Self {
        Self { root: default_asset_root(), watch_for_changes: cfg!(debug_assertions) }
    }
}

impl Plugin for AssetsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(AssetServer::new(self.root.clone(), self.watch_for_changes));
        app.add_systems(PreUpdate, apply_asset_changes);
        app.register_asset_loader(TextAssetLoader);
    }
}

/// The default assets folder: `<CARGO_MANIFEST_DIR>/assets` when run through cargo, else
/// `assets/` next to the executable if it exists, else `assets` in the working directory.
///
/// ```
/// assert!(kyanite_assets::default_asset_root().ends_with("assets"));
/// ```
pub fn default_asset_root() -> PathBuf {
    if let Some(manifest_dir) = std::env::var_os("CARGO_MANIFEST_DIR") {
        return PathBuf::from(manifest_dir).join("assets");
    }
    if let Ok(executable) = std::env::current_exe()
        && let Some(folder) = executable.parent()
        && folder.join("assets").is_dir()
    {
        return folder.join("assets");
    }
    PathBuf::from("assets")
}
