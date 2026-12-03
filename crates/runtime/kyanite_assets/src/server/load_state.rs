//! `LoadState`: where a load stands.

use kyanite_core::ErrorReport;

/// Progress of an asset load, from [`crate::AssetServer::load_state`].
///
/// ```
/// use kyanite_app::prelude::*;
/// use kyanite_assets::prelude::*;
///
/// let mut app = App::new();
/// app.add_plugin(AssetsPlugin { watch_for_changes: false, ..Default::default() });
/// let server = app.world().resource::<AssetServer>();
/// let missing = server.load::<TextAsset>("does/not/exist.txt");
/// assert!(matches!(server.load_state(&missing), LoadState::Loading | LoadState::Failed(_)));
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoadState {
    /// The file is being read and decoded; the asset is not in `Assets<T>` yet.
    Loading,
    /// The asset is in `Assets<T>` (also reported for runtime-created assets).
    Loaded,
    /// The load failed; the report has the error code (`KY2001`...), the cause and the fix.
    Failed(ErrorReport),
}
