//! `AssetId`: the typed number that identifies an asset in its storage.

use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;
use std::sync::atomic::{AtomicU64, Ordering as AtomicOrdering};

use crate::Asset;

/// Next raw id. Ids are never reused, so a stale id can never point to another asset.
static NEXT_RAW_ID: AtomicU64 = AtomicU64::new(1);

/// Allocates a fresh, never used raw id.
pub(crate) fn allocate_raw_id() -> u64 {
    NEXT_RAW_ID.fetch_add(1, AtomicOrdering::Relaxed)
}

/// Identifies one asset of type `T` in [`crate::Assets<T>`]. Copyable; ids are never reused.
/// Carried by [`crate::AssetEvent`]; compare it with [`crate::Handle::id`].
///
/// ```
/// use kyanite_assets::{Assets, TextAsset};
/// let mut texts = Assets::<TextAsset>::default();
/// let handle = texts.add(TextAsset { text: "hi".into() });
/// let id = handle.id().unwrap();
/// assert_eq!(texts.iter().next().unwrap().0, id);
/// ```
pub struct AssetId<T: Asset> {
    raw: u64,
    marker: PhantomData<fn() -> T>,
}

impl<T: Asset> AssetId<T> {
    pub(crate) fn from_raw(raw: u64) -> Self {
        Self { raw, marker: PhantomData }
    }

    /// The untyped number, unique across all asset types of the process.
    ///
    /// ```
    /// use kyanite_assets::{Assets, TextAsset};
    /// let mut texts = Assets::<TextAsset>::default();
    /// let first = texts.add(TextAsset { text: "a".into() }).id().unwrap();
    /// let second = texts.add(TextAsset { text: "b".into() }).id().unwrap();
    /// assert_ne!(first.raw(), second.raw());
    /// ```
    pub fn raw(&self) -> u64 {
        self.raw
    }
}

impl<T: Asset> Clone for AssetId<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Asset> Copy for AssetId<T> {}

impl<T: Asset> PartialEq for AssetId<T> {
    fn eq(&self, other: &Self) -> bool {
        self.raw == other.raw
    }
}

impl<T: Asset> Eq for AssetId<T> {}

impl<T: Asset> PartialOrd for AssetId<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T: Asset> Ord for AssetId<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.raw.cmp(&other.raw)
    }
}

impl<T: Asset> Hash for AssetId<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.raw.hash(state);
    }
}

impl<T: Asset> fmt::Debug for AssetId<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "AssetId<{}>({})", short_type_name::<T>(), self.raw)
    }
}

/// `"my_game::Level"` -> `"Level"`, for readable debug output.
pub(crate) fn short_type_name<T>() -> &'static str {
    let full = std::any::type_name::<T>();
    let without_generics = full.split('<').next().unwrap_or(full);
    without_generics.rsplit("::").next().unwrap_or(full)
}
