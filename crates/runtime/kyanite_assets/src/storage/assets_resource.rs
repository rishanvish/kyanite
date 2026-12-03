//! `Assets<T>`: the storage resource of one asset type.

use std::collections::HashMap;

use kyanite_ecs::bevy_ecs;
use kyanite_ecs::prelude::Resource;

use crate::handle::AssetId;
use crate::{Asset, AssetEvent, AssetPath, Handle};

/// Every loaded or runtime-created asset of type `T`. Read with `Res<Assets<T>>`, write with
/// `ResMut<Assets<T>>`. Created by `app.init_asset::<T>()` (done for you by
/// `register_asset_loader`).
///
/// Loaded assets appear here during `PreUpdate`, once their background load finished.
///
/// ```
/// use kyanite_assets::{Assets, TextAsset};
/// let mut texts = Assets::<TextAsset>::default();
/// let handle = texts.add(TextAsset { text: "Game over".into() });
/// assert_eq!(texts.get(&handle).unwrap().text, "Game over");
/// texts.get_mut(&handle).unwrap().text.push('!');
/// assert_eq!(texts.remove(&handle).unwrap().text, "Game over!");
/// assert!(texts.is_empty());
/// ```
#[derive(Resource)]
pub struct Assets<T: Asset> {
    entries: HashMap<u64, T>,
    ids_by_path: HashMap<AssetPath, u64>,
    pending_events: Vec<AssetEvent<T>>,
    sends_events: bool,
}

impl<T: Asset> Default for Assets<T> {
    /// An empty storage that does not queue [`AssetEvent`]s (the app's storage, created by
    /// `init_asset`, does).
    fn default() -> Self {
        Self {
            entries: HashMap::new(),
            ids_by_path: HashMap::new(),
            pending_events: Vec::new(),
            sends_events: false,
        }
    }
}

impl<T: Asset> Assets<T> {
    /// Storage whose changes are sent as [`AssetEvent`] messages by the assets plugin.
    pub(crate) fn with_events() -> Self {
        Self { sends_events: true, ..Self::default() }
    }

    /// Stores a runtime-created asset (e.g. a procedural mesh) and returns its path-less handle.
    ///
    /// ```
    /// use kyanite_assets::{Assets, TextAsset};
    /// let mut texts = Assets::<TextAsset>::default();
    /// let handle = texts.add(TextAsset { text: "generated".into() });
    /// assert!(handle.path().is_none());
    /// ```
    pub fn add(&mut self, asset: T) -> Handle<T> {
        let raw_id = crate::handle::allocate_raw_id();
        self.entries.insert(raw_id, asset);
        self.queue(AssetEvent::Added { id: AssetId::from_raw(raw_id) });
        Handle::with_id(None, raw_id)
    }

    /// The asset, or `None` if it is not loaded yet, failed to load or was removed.
    /// Works with pending handles (from scene files) once their path is loaded.
    ///
    /// ```
    /// use kyanite_assets::{Assets, Handle, TextAsset};
    /// let texts = Assets::<TextAsset>::default();
    /// assert!(texts.get(&Handle::from_path("not_loaded.txt")).is_none());
    /// ```
    pub fn get(&self, handle: &Handle<T>) -> Option<&T> {
        self.raw_id_of(handle).and_then(|raw_id| self.entries.get(&raw_id))
    }

    /// Mutable access; queues an [`AssetEvent::Modified`].
    ///
    /// ```
    /// use kyanite_assets::{Assets, TextAsset};
    /// let mut texts = Assets::<TextAsset>::default();
    /// let handle = texts.add(TextAsset { text: "a".into() });
    /// texts.get_mut(&handle).unwrap().text = "b".into();
    /// assert_eq!(texts.get(&handle).unwrap().text, "b");
    /// ```
    pub fn get_mut(&mut self, handle: &Handle<T>) -> Option<&mut T> {
        let raw_id = self.raw_id_of(handle).filter(|raw_id| self.entries.contains_key(raw_id))?;
        self.queue(AssetEvent::Modified { id: AssetId::from_raw(raw_id) });
        self.entries.get_mut(&raw_id)
    }

    /// Removes the asset and returns it; queues an [`AssetEvent::Removed`]. A file-backed asset
    /// comes back only if its file changes (hot reload).
    ///
    /// ```
    /// use kyanite_assets::{Assets, TextAsset};
    /// let mut texts = Assets::<TextAsset>::default();
    /// let handle = texts.add(TextAsset { text: "a".into() });
    /// assert!(texts.remove(&handle).is_some());
    /// assert!(!texts.contains(&handle));
    /// ```
    pub fn remove(&mut self, handle: &Handle<T>) -> Option<T> {
        let raw_id = self.raw_id_of(handle)?;
        let asset = self.entries.remove(&raw_id)?;
        if let Some(path) = handle.path() {
            self.ids_by_path.remove(path);
        }
        self.queue(AssetEvent::Removed { id: AssetId::from_raw(raw_id) });
        Some(asset)
    }

    /// Whether the asset is present.
    ///
    /// ```
    /// use kyanite_assets::{Assets, TextAsset};
    /// let mut texts = Assets::<TextAsset>::default();
    /// let handle = texts.add(TextAsset { text: "a".into() });
    /// assert!(texts.contains(&handle));
    /// ```
    pub fn contains(&self, handle: &Handle<T>) -> bool {
        self.get(handle).is_some()
    }

    /// Number of stored assets.
    ///
    /// ```
    /// assert_eq!(kyanite_assets::Assets::<kyanite_assets::TextAsset>::default().len(), 0);
    /// ```
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether no asset is stored.
    ///
    /// ```
    /// assert!(kyanite_assets::Assets::<kyanite_assets::TextAsset>::default().is_empty());
    /// ```
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Every stored asset with its id, in no particular order.
    ///
    /// ```
    /// use kyanite_assets::{Assets, TextAsset};
    /// let mut texts = Assets::<TextAsset>::default();
    /// texts.add(TextAsset { text: "a".into() });
    /// assert_eq!(texts.iter().count(), 1);
    /// ```
    pub fn iter(&self) -> impl Iterator<Item = (AssetId<T>, &T)> {
        self.entries.iter().map(|(raw_id, asset)| (AssetId::from_raw(*raw_id), asset))
    }

    /// Inserts or replaces (hot reload) a file-backed asset.
    pub(crate) fn insert_loaded(&mut self, raw_id: u64, path: AssetPath, asset: T) {
        let id = AssetId::from_raw(raw_id);
        let event = match self.entries.insert(raw_id, asset) {
            Some(_) => AssetEvent::Modified { id },
            None => AssetEvent::Added { id },
        };
        self.ids_by_path.insert(path, raw_id);
        self.queue(event);
    }

    /// Whether events wait to be sent (checked without marking the resource changed).
    pub(crate) fn has_pending_events(&self) -> bool {
        !self.pending_events.is_empty()
    }

    /// Takes the queued events (the buffer keeps its capacity).
    pub(crate) fn drain_events(&mut self) -> std::vec::Drain<'_, AssetEvent<T>> {
        self.pending_events.drain(..)
    }

    fn queue(&mut self, event: AssetEvent<T>) {
        if self.sends_events {
            self.pending_events.push(event);
        }
    }

    fn raw_id_of(&self, handle: &Handle<T>) -> Option<u64> {
        handle.raw_id().or_else(|| handle.path().and_then(|path| self.ids_by_path.get(path).copied()))
    }
}
