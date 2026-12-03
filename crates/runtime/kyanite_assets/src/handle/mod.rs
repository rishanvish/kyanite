//! Typed references to assets: [`AssetId`] (a plain number) and [`Handle`] (path + lazily
//! resolved id, serialized in scene files as the path string).

mod asset_id;
mod handle_serde;
mod handle_struct;

pub use asset_id::AssetId;
pub(crate) use asset_id::allocate_raw_id;
pub use handle_struct::Handle;
