//! Type-erased view of an `AssetLoader`, so the server can store loaders of any asset type.

use std::any::{Any, TypeId};

use kyanite_core::KyResult;

use crate::{AssetLoader, LoadContext};

/// A decoded asset whose concrete type is known only by [`TypeId`].
pub(crate) type ErasedAsset = Box<dyn Any + Send + Sync>;

/// Object-safe form of [`AssetLoader`].
pub(crate) trait ErasedLoader: Send + Sync + 'static {
    fn asset_type(&self) -> TypeId;
    fn asset_type_name(&self) -> &'static str;
    fn extensions(&self) -> &[&str];
    fn load_erased(&self, bytes: &[u8], context: &LoadContext) -> KyResult<ErasedAsset>;
}

impl<L: AssetLoader> ErasedLoader for L {
    fn asset_type(&self) -> TypeId {
        TypeId::of::<L::Asset>()
    }

    fn asset_type_name(&self) -> &'static str {
        std::any::type_name::<L::Asset>()
    }

    fn extensions(&self) -> &[&str] {
        AssetLoader::extensions(self)
    }

    fn load_erased(&self, bytes: &[u8], context: &LoadContext) -> KyResult<ErasedAsset> {
        self.load(bytes, context).map(|asset| Box::new(asset) as ErasedAsset)
    }
}
