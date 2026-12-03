//! `AssetServer`: the public loading API.

use std::any::TypeId;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Mutex, OnceLock, RwLock};

use kyanite_core::KyResult;
use kyanite_ecs::bevy_ecs;
use kyanite_ecs::prelude::Resource;

use super::LoadState;
use super::apply::ApplyFn;
use super::file_watcher::FileWatcher;
use super::load_job::CompletedLoad;
use super::sync::{lock, read};
use super::tracking::Tracking;
use super::worker_pool::WorkerPool;
use crate::loader::LoaderRegistry;
use crate::{Asset, AssetPath, Handle};

/// Loads asset files from the assets folder (`AssetsPlugin::root`, by default the project's
/// `assets/`). Read it with `Res<AssetServer>`.
///
/// Paths are relative to that folder, use forward slashes and are case-sensitive. Each
/// (path, type) pair is loaded once; loading it again returns an equal handle.
///
/// ```
/// use kyanite_app::prelude::*;
/// use kyanite_assets::prelude::*;
///
/// #[derive(Resource)]
/// struct Credits(Handle<TextAsset>);
///
/// fn start_loading(mut commands: Commands, asset_server: Res<AssetServer>) {
///     commands.insert_resource(Credits(asset_server.load("credits.txt")));
/// }
///
/// let mut app = App::new();
/// app.add_plugin(AssetsPlugin { watch_for_changes: false, ..Default::default() });
/// app.add_systems(Startup, start_loading);
/// app.update();
/// ```
#[derive(Resource)]
pub struct AssetServer {
    pub(super) root: PathBuf,
    pub(super) loaders: RwLock<LoaderRegistry>,
    pub(super) tracking: Mutex<Tracking>,
    pub(super) appliers: RwLock<HashMap<TypeId, ApplyFn>>,
    pub(super) completed_sender: Sender<CompletedLoad>,
    pub(super) completed_receiver: Mutex<Receiver<CompletedLoad>>,
    pub(super) workers: OnceLock<WorkerPool>,
    pub(super) watcher: Mutex<Option<FileWatcher>>,
}

impl AssetServer {
    /// Server for the folder `root`, watching it for changes if asked (failures are logged).
    pub(crate) fn new(root: PathBuf, watch_for_changes: bool) -> Self {
        let root = std::path::absolute(&root).unwrap_or(root);
        let watcher = if watch_for_changes {
            FileWatcher::start(&root).map_err(|error| tracing::warn!("hot reload disabled: {error}")).ok()
        } else {
            None
        };
        let (completed_sender, completed_receiver) = mpsc::channel();
        Self {
            root,
            loaders: RwLock::default(),
            tracking: Mutex::default(),
            appliers: RwLock::default(),
            completed_sender,
            completed_receiver: Mutex::new(completed_receiver),
            workers: OnceLock::new(),
            watcher: Mutex::new(watcher),
        }
    }

    /// The absolute assets folder.
    ///
    /// ```
    /// use kyanite_app::prelude::*;
    /// use kyanite_assets::prelude::*;
    /// let mut app = App::new();
    /// app.add_plugin(AssetsPlugin { root: "my_assets".into(), watch_for_changes: false });
    /// assert!(app.world().resource::<AssetServer>().root().ends_with("my_assets"));
    /// ```
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Starts loading `path` in the background and returns its handle immediately. The asset
    /// appears in `Assets<T>` during a later `PreUpdate`; follow progress with [`Self::load_state`].
    /// Errors (missing file `KY2001`, unknown extension `KY2002`, invalid path or `..` `KY2100`...)
    /// are logged and reported as [`LoadState::Failed`]. A failed path is not retried
    /// automatically, except by hot reload when the file changes.
    ///
    /// ```
    /// use kyanite_app::prelude::*;
    /// use kyanite_assets::prelude::*;
    /// let mut app = App::new();
    /// app.add_plugin(AssetsPlugin { watch_for_changes: false, ..Default::default() });
    /// let server = app.world().resource::<AssetServer>();
    /// let escaping = server.load::<TextAsset>("../outside.txt");
    /// let LoadState::Failed(report) = server.load_state(&escaping) else { panic!() };
    /// assert_eq!(report.code.to_string(), "KY2100");
    /// ```
    pub fn load<T: Asset>(&self, path: &str) -> Handle<T> {
        let handle = Handle::from_path(path);
        self.resolve(&handle);
        handle
    }

    /// Loads `path` on the calling thread (headless tools, tests). The decoded asset is in
    /// `Assets<T>` after the next `app.update()`; errors are returned directly.
    ///
    /// ```
    /// use kyanite_app::prelude::*;
    /// use kyanite_assets::prelude::*;
    /// # let root = std::env::temp_dir().join("kyanite_doc_load_blocking");
    /// # std::fs::create_dir_all(&root).unwrap();
    /// # std::fs::write(root.join("hello.txt"), "Hello").unwrap();
    /// let mut app = App::new();
    /// app.add_plugin(AssetsPlugin { root: root.clone(), watch_for_changes: false });
    /// let server = app.world().resource::<AssetServer>();
    /// let handle = server.load_blocking::<TextAsset>("hello.txt").unwrap();
    /// let error = server.load_blocking::<TextAsset>("missing.txt").unwrap_err();
    /// assert_eq!(error.code().to_string(), "KY2001");
    /// app.update();
    /// assert_eq!(app.world().resource::<Assets<TextAsset>>().get(&handle).unwrap().text, "Hello");
    /// ```
    pub fn load_blocking<T: Asset>(&self, path: &str) -> KyResult<Handle<T>> {
        self.load_now::<T>(AssetPath::new(path))
    }

    /// Resolves a pending handle (e.g. deserialized from a scene file): starts loading its path
    /// if needed and fills in its id. No effect on resolved or path-less handles. The scene
    /// loader calls this when it inserts a component holding a handle.
    ///
    /// ```
    /// use kyanite_app::prelude::*;
    /// use kyanite_assets::prelude::*;
    /// let mut app = App::new();
    /// app.add_plugin(AssetsPlugin { watch_for_changes: false, ..Default::default() });
    /// let pending: Handle<TextAsset> = serde_json::from_str("\"intro.txt\"").unwrap();
    /// app.world().resource::<AssetServer>().resolve(&pending);
    /// assert!(pending.is_resolved());
    /// ```
    pub fn resolve<T: Asset>(&self, handle: &Handle<T>) {
        if handle.is_resolved() {
            return;
        }
        if let Some(path) = handle.path() {
            handle.resolve_to(self.request_background::<T>(path));
        }
    }

    /// Progress of the load of `handle`. A pending handle is resolved (its load starts).
    /// Path-less handles (from `Assets::add`) are reported `Loaded`.
    ///
    /// ```
    /// use kyanite_app::prelude::*;
    /// use kyanite_assets::prelude::*;
    /// let mut app = App::new();
    /// app.add_plugin(AssetsPlugin { watch_for_changes: false, ..Default::default() });
    /// let server = app.world().resource::<AssetServer>();
    /// let model = server.load::<TextAsset>("model.unknown_extension");
    /// let LoadState::Failed(report) = server.load_state(&model) else { panic!() };
    /// assert_eq!(report.code.to_string(), "KY2002");
    /// ```
    pub fn load_state<T: Asset>(&self, handle: &Handle<T>) -> LoadState {
        let Some(path) = handle.path() else { return LoadState::Loaded };
        self.resolve(handle);
        lock(&self.tracking)
            .get(TypeId::of::<T>(), path)
            .map_or(LoadState::Loading, |(_, state)| state.clone())
    }

    /// Every registered loader extension, sorted (e.g. `["txt"]`), for tools and error messages.
    ///
    /// ```
    /// use kyanite_app::prelude::*;
    /// use kyanite_assets::prelude::*;
    /// let mut app = App::new();
    /// app.add_plugin(AssetsPlugin { watch_for_changes: false, ..Default::default() });
    /// assert!(app.world().resource::<AssetServer>().registered_extensions().contains(&"txt".to_owned()));
    /// ```
    pub fn registered_extensions(&self) -> Vec<String> {
        read(&self.loaders).extensions()
    }

    /// Whether hot reload is active (asked for and the folder could be watched).
    ///
    /// ```
    /// use kyanite_app::prelude::*;
    /// use kyanite_assets::prelude::*;
    /// let mut app = App::new();
    /// app.add_plugin(AssetsPlugin { watch_for_changes: false, ..Default::default() });
    /// assert!(!app.world().resource::<AssetServer>().is_watching_for_changes());
    /// ```
    pub fn is_watching_for_changes(&self) -> bool {
        lock(&self.watcher).is_some()
    }
}
