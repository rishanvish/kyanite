//! Turning file bytes into assets: the [`AssetLoader`] trait, its [`LoadContext`], the
//! type-erased registry used by the server, and the built-in [`TextAssetLoader`].

mod asset_loader;
mod erased;
mod load_context;
mod registry;
mod text;

pub use asset_loader::AssetLoader;
pub(crate) use erased::{ErasedAsset, ErasedLoader};
pub use load_context::LoadContext;
pub(crate) use registry::LoaderRegistry;
pub use text::{TextAsset, TextAssetLoader};
