//! `Handle<T>`: the typed, cheap-to-clone reference to an asset.

use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;
use std::sync::{Arc, OnceLock};

use super::AssetId;
use super::asset_id::short_type_name;
use crate::{Asset, AssetPath};

/// A typed reference to an asset of type `T`, stored in components (`MeshRenderer { mesh: Handle<Mesh> }`).
/// Cloning is cheap (one `Arc`).
///
/// A handle has either a **path** (from [`crate::AssetServer::load`] or a scene file) or only an
/// **id** (from [`crate::Assets::add`], runtime-created assets).
///
/// # Scene files and pending handles
///
/// In scene files a handle is written as its asset path string: `"mesh": "models/ship.glb"`.
/// Deserializing creates a *pending* handle: it knows its path but not yet its id. The id is
/// resolved lazily and shared by all clones:
/// - the scene loader calls [`crate::AssetServer::resolve`] when it inserts the component, which
///   starts loading the file (once per path and type) and fills in the id;
/// - [`crate::AssetServer::load_state`] also resolves a pending handle;
/// - [`crate::Assets::get`] finds the asset of a pending handle by its path once it is loaded.
///
/// Two handles are equal when they have the same path, or, for path-less handles, the same id.
///
/// ```
/// use kyanite_assets::{Handle, TextAsset};
/// let pending: Handle<TextAsset> = serde_json::from_str("\"ui/title.txt\"").unwrap();
/// assert_eq!(pending.path().unwrap().as_str(), "ui/title.txt");
/// assert!(!pending.is_resolved());
/// assert_eq!(serde_json::to_string(&pending).unwrap(), "\"ui/title.txt\"");
/// assert_eq!(pending, Handle::from_path("ui/title.txt"));
/// ```
pub struct Handle<T: Asset> {
    inner: Arc<HandleInner>,
    marker: PhantomData<fn() -> T>,
}

struct HandleInner {
    path: Option<AssetPath>,
    raw_id: OnceLock<u64>,
}

impl<T: Asset> Handle<T> {
    /// A pending handle to the asset at `path` (relative to the assets folder). Games normally use
    /// [`crate::AssetServer::load`], which also starts loading; this is for tools and scene code.
    ///
    /// ```
    /// use kyanite_assets::{Handle, TextAsset};
    /// let handle = Handle::<TextAsset>::from_path("ui/title.txt");
    /// assert!(handle.id().is_none());
    /// ```
    pub fn from_path(path: impl Into<AssetPath>) -> Self {
        Self::build(Some(path.into()), None)
    }

    pub(crate) fn with_id(path: Option<AssetPath>, raw_id: u64) -> Self {
        Self::build(path, Some(raw_id))
    }

    fn build(path: Option<AssetPath>, raw_id: Option<u64>) -> Self {
        let cell = OnceLock::new();
        if let Some(raw_id) = raw_id {
            let _ = cell.set(raw_id);
        }
        Self { inner: Arc::new(HandleInner { path, raw_id: cell }), marker: PhantomData }
    }

    /// The asset path, or `None` for runtime-created assets ([`crate::Assets::add`]).
    ///
    /// ```
    /// use kyanite_assets::{Handle, TextAsset};
    /// assert_eq!(Handle::<TextAsset>::from_path("a.txt").path().unwrap().as_str(), "a.txt");
    /// ```
    pub fn path(&self) -> Option<&AssetPath> {
        self.inner.path.as_ref()
    }

    /// The id, or `None` while the handle is pending (see the type documentation).
    ///
    /// ```
    /// use kyanite_assets::{Assets, TextAsset};
    /// let mut texts = Assets::<TextAsset>::default();
    /// assert!(texts.add(TextAsset { text: "x".into() }).id().is_some());
    /// ```
    pub fn id(&self) -> Option<AssetId<T>> {
        self.raw_id().map(AssetId::from_raw)
    }

    /// Whether the id is known.
    ///
    /// ```
    /// use kyanite_assets::{Handle, TextAsset};
    /// assert!(!Handle::<TextAsset>::from_path("a.txt").is_resolved());
    /// ```
    pub fn is_resolved(&self) -> bool {
        self.inner.raw_id.get().is_some()
    }

    pub(crate) fn raw_id(&self) -> Option<u64> {
        self.inner.raw_id.get().copied()
    }

    /// Sets the id of a pending handle (no effect if already resolved). Shared by all clones.
    pub(crate) fn resolve_to(&self, raw_id: u64) {
        let _ = self.inner.raw_id.set(raw_id);
    }
}

impl<T: Asset> Clone for Handle<T> {
    fn clone(&self) -> Self {
        Self { inner: Arc::clone(&self.inner), marker: PhantomData }
    }
}

impl<T: Asset> PartialEq for Handle<T> {
    fn eq(&self, other: &Self) -> bool {
        match (self.path(), other.path()) {
            (Some(left), Some(right)) => left == right,
            (None, None) => self.raw_id() == other.raw_id(),
            _ => false,
        }
    }
}

impl<T: Asset> Eq for Handle<T> {}

impl<T: Asset> Hash for Handle<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        match self.path() {
            Some(path) => path.hash(state),
            None => self.raw_id().hash(state),
        }
    }
}

impl<T: Asset> fmt::Debug for Handle<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let type_name = short_type_name::<T>();
        match (self.path(), self.raw_id()) {
            (Some(path), _) => write!(formatter, "Handle<{type_name}>({path:?})"),
            (None, Some(raw_id)) => write!(formatter, "Handle<{type_name}>(#{raw_id})"),
            (None, None) => write!(formatter, "Handle<{type_name}>(empty)"),
        }
    }
}
