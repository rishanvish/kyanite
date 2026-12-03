//! `AssetEvent<T>`: what happened to an asset this frame.

use std::fmt;

use kyanite_ecs::bevy_ecs;
use kyanite_ecs::prelude::Message;

use crate::{Asset, AssetId, Handle};

/// Message sent when an asset of type `T` is added (first load or [`crate::Assets::add`]),
/// modified (hot reload or [`crate::Assets::get_mut`]) or removed ([`crate::Assets::remove`]).
/// Sent during `PreUpdate`, readable with `MessageReader<AssetEvent<T>>`.
///
/// ```
/// use kyanite_app::prelude::*;
/// use kyanite_assets::prelude::*;
///
/// fn react_to_text_changes(mut events: MessageReader<AssetEvent<TextAsset>>) {
///     for event in events.read() {
///         if let AssetEvent::Modified { id } = event {
///             println!("text {id:?} was reloaded");
///         }
///     }
/// }
/// let mut app = App::new();
/// app.add_plugin(AssetsPlugin { watch_for_changes: false, ..Default::default() });
/// app.add_systems(Update, react_to_text_changes);
/// app.update();
/// ```
#[derive(Message)]
pub enum AssetEvent<T: Asset> {
    /// The asset now exists in [`crate::Assets<T>`].
    Added {
        /// The asset.
        id: AssetId<T>,
    },
    /// The asset was replaced in place (hot reload) or mutably accessed.
    Modified {
        /// The asset.
        id: AssetId<T>,
    },
    /// The asset was removed from [`crate::Assets<T>`].
    Removed {
        /// The asset.
        id: AssetId<T>,
    },
}

impl<T: Asset> AssetEvent<T> {
    /// The asset concerned.
    ///
    /// ```
    /// use kyanite_assets::{AssetEvent, Assets, TextAsset};
    /// let mut texts = Assets::<TextAsset>::default();
    /// let id = texts.add(TextAsset { text: "x".into() }).id().unwrap();
    /// assert_eq!(AssetEvent::Added { id }.id(), id);
    /// ```
    pub fn id(&self) -> AssetId<T> {
        match self {
            Self::Added { id } | Self::Modified { id } | Self::Removed { id } => *id,
        }
    }

    /// Whether the event concerns the asset of `handle` (false while the handle is pending).
    ///
    /// ```
    /// use kyanite_assets::{AssetEvent, Assets, TextAsset};
    /// let mut texts = Assets::<TextAsset>::default();
    /// let handle = texts.add(TextAsset { text: "x".into() });
    /// assert!(AssetEvent::Modified { id: handle.id().unwrap() }.is_for(&handle));
    /// ```
    pub fn is_for(&self, handle: &Handle<T>) -> bool {
        handle.id() == Some(self.id())
    }
}

impl<T: Asset> Clone for AssetEvent<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Asset> Copy for AssetEvent<T> {}

impl<T: Asset> PartialEq for AssetEvent<T> {
    fn eq(&self, other: &Self) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(other) && self.id() == other.id()
    }
}

impl<T: Asset> Eq for AssetEvent<T> {}

impl<T: Asset> fmt::Debug for AssetEvent<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kind = match self {
            Self::Added { .. } => "Added",
            Self::Modified { .. } => "Modified",
            Self::Removed { .. } => "Removed",
        };
        write!(formatter, "AssetEvent::{kind}({:?})", self.id())
    }
}
