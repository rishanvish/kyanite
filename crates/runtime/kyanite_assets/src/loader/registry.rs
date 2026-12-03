//! Chooses the loader for a path and an asset type.

use std::any::TypeId;
use std::sync::Arc;

use kyanite_core::{KyError, KyResult, codes};

use super::ErasedLoader;
use crate::AssetPath;

/// Every registered loader. The most recently registered wins when two handle the same
/// extension and asset type.
#[derive(Default)]
pub(crate) struct LoaderRegistry {
    loaders: Vec<Arc<dyn ErasedLoader>>,
}

impl LoaderRegistry {
    pub(crate) fn add(&mut self, loader: Arc<dyn ErasedLoader>) {
        self.loaders.push(loader);
    }

    /// Every registered extension, sorted, without duplicates.
    pub(crate) fn extensions(&self) -> Vec<String> {
        let mut all: Vec<String> = self
            .loaders
            .iter()
            .flat_map(|loader| loader.extensions().iter().map(|ext| ext.to_lowercase()))
            .collect();
        all.sort();
        all.dedup();
        all
    }

    /// The loader producing `asset_type` for `path`. Errors: `KY2101` if the extension is known
    /// for another type only, `KY2002` (listing registered extensions) otherwise.
    pub(crate) fn find(
        &self,
        asset_type: TypeId,
        type_name: &str,
        path: &AssetPath,
    ) -> KyResult<Arc<dyn ErasedLoader>> {
        let mut other_type: Option<&'static str> = None;
        for candidate in path.extension_candidates() {
            for loader in self.loaders.iter().rev() {
                if !loader.extensions().iter().any(|ext| ext.eq_ignore_ascii_case(candidate)) {
                    continue;
                }
                if loader.asset_type() == asset_type {
                    return Ok(Arc::clone(loader));
                }
                other_type.get_or_insert(loader.asset_type_name());
            }
        }
        if let Some(produced) = other_type {
            return Err(KyError::new(
                &codes::assets::ASSET_TYPE_MISMATCH,
                format!(
                    "`{path}` was requested as `{type_name}`, but its extension is loaded as `{produced}`"
                ),
            )
            .with_fix(format!(
                "Load it as `{produced}` (e.g. `asset_server.load::<{produced}>(\"{path}\")`)."
            )));
        }
        let for_type: Vec<String> = self
            .loaders
            .iter()
            .filter(|loader| loader.asset_type() == asset_type)
            .flat_map(|loader| loader.extensions().iter().map(|ext| format!(".{ext}")))
            .collect();
        let all: Vec<String> = self.extensions().into_iter().map(|ext| format!(".{ext}")).collect();
        let detail = format!("no loader for `{path}` as `{type_name}`");
        let fix = if for_type.is_empty() {
            format!(
                "No loader produces `{type_name}`: register one with `app.register_asset_loader(...)` (or add the plugin that provides it). Registered extensions: {}.",
                list_or_none(&all)
            )
        } else {
            format!(
                "Convert the file to a supported format for `{type_name}`: {}. All registered extensions: {}.",
                for_type.join(", "),
                list_or_none(&all)
            )
        };
        Err(KyError::new(&codes::assets::UNSUPPORTED_ASSET_FORMAT, detail).with_fix(fix))
    }
}

fn list_or_none(items: &[String]) -> String {
    if items.is_empty() { "none".to_owned() } else { items.join(", ") }
}
