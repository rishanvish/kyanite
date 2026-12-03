//! Where loaded assets live: the [`Assets<T>`] resource, and the [`AssetEvent<T>`] message
//! announcing additions, modifications (hot reload) and removals.

mod asset_event;
mod assets_resource;

pub use asset_event::AssetEvent;
pub use assets_resource::Assets;
