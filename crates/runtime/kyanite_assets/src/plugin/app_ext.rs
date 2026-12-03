//! `AssetsAppExt`: registering asset types and loaders on an `App`.

use std::sync::Arc;

use kyanite_app::{App, PreUpdate};
use kyanite_core::{KyError, codes};
use kyanite_ecs::prelude::IntoScheduleConfigs;

use super::event_system::send_asset_events;
use crate::server::apply_asset_changes;
use crate::{Asset, AssetEvent, AssetLoader, AssetServer, Assets};

/// Asset registration on [`App`]. Requires [`crate::AssetsPlugin`] to be added first.
///
/// ```
/// use kyanite_app::prelude::*;
/// use kyanite_assets::prelude::*;
/// use kyanite_assets::{AssetLoader, LoadContext};
/// use kyanite_core::KyResult;
///
/// struct Level(String);
/// impl Asset for Level {}
///
/// struct LevelLoader;
/// impl AssetLoader for LevelLoader {
///     type Asset = Level;
///     fn extensions(&self) -> &[&str] { &["level"] }
///     fn load(&self, bytes: &[u8], _context: &LoadContext) -> KyResult<Level> {
///         Ok(Level(String::from_utf8_lossy(bytes).into_owned()))
///     }
/// }
///
/// let mut app = App::new();
/// app.add_plugin(AssetsPlugin { watch_for_changes: false, ..Default::default() });
/// app.register_asset_loader(LevelLoader);
/// assert!(app.world().contains_resource::<Assets<Level>>());
/// ```
pub trait AssetsAppExt {
    /// Creates the `Assets<T>` storage and the `AssetEvent<T>` message (idempotent). Use it for
    /// asset types that are only created at runtime; `register_asset_loader` calls it for you.
    ///
    /// ```
    /// use kyanite_app::prelude::*;
    /// use kyanite_assets::prelude::*;
    /// struct ProceduralTerrain;
    /// impl Asset for ProceduralTerrain {}
    /// let mut app = App::new();
    /// app.add_plugin(AssetsPlugin { watch_for_changes: false, ..Default::default() });
    /// app.init_asset::<ProceduralTerrain>();
    /// assert!(app.world().contains_resource::<Assets<ProceduralTerrain>>());
    /// ```
    fn init_asset<T: Asset>(&mut self) -> &mut Self;

    /// Registers a loader for its extensions (and its asset type with `init_asset`).
    ///
    /// ```
    /// use kyanite_app::prelude::*;
    /// use kyanite_assets::prelude::*;
    /// use kyanite_assets::TextAssetLoader;
    /// let mut app = App::new();
    /// app.add_plugin(AssetsPlugin { watch_for_changes: false, ..Default::default() });
    /// app.register_asset_loader(TextAssetLoader); // already done by AssetsPlugin; harmless
    /// ```
    fn register_asset_loader<L: AssetLoader>(&mut self, loader: L) -> &mut Self;
}

impl AssetsAppExt for App {
    fn init_asset<T: Asset>(&mut self) -> &mut Self {
        if self.world().contains_resource::<Assets<T>>() {
            return self;
        }
        server(self).register_applier::<T>();
        self.insert_resource(Assets::<T>::with_events());
        self.add_message::<AssetEvent<T>>();
        self.add_systems(PreUpdate, send_asset_events::<T>.after(apply_asset_changes));
        self
    }

    fn register_asset_loader<L: AssetLoader>(&mut self, loader: L) -> &mut Self {
        self.init_asset::<L::Asset>();
        server(self).add_loader(Arc::new(loader));
        self
    }
}

/// The server, or a panic naming the fix: registration happens while building the app.
fn server(app: &App) -> &AssetServer {
    match app.world().get_resource::<AssetServer>() {
        Some(server) => server,
        None => {
            let error = KyError::new(&codes::gameplay::RESOURCE_MISSING, "`AssetServer` does not exist")
                .with_fix("Add `AssetsPlugin` (included in the default plugins) before registering asset types or loaders.");
            panic!("{error}");
        }
    }
}
