//! The `AssetLoader` trait.

use kyanite_core::KyResult;

use crate::{Asset, LoadContext};

/// Decodes files with given extensions into an asset type. Register one with
/// `app.register_asset_loader(loader)` ([`crate::AssetsAppExt`]). Loaders run on background
/// threads; return a [`kyanite_core::KyError`] (e.g. code `KY2102`) for invalid content.
///
/// ```
/// use kyanite_assets::{Asset, AssetLoader, LoadContext};
/// use kyanite_core::{KyError, KyResult, codes};
///
/// struct HighScores(Vec<u32>);
/// impl Asset for HighScores {}
///
/// struct HighScoresLoader;
///
/// impl AssetLoader for HighScoresLoader {
///     type Asset = HighScores;
///
///     fn extensions(&self) -> &[&str] {
///         &["scores"]
///     }
///
///     fn load(&self, bytes: &[u8], context: &LoadContext) -> KyResult<HighScores> {
///         let text = std::str::from_utf8(bytes).map_err(|error| {
///             KyError::new(&codes::assets::ASSET_DECODE_FAILED, format!("`{}` is not UTF-8", context.asset_path()))
///                 .with_source(error)
///         })?;
///         let scores = text.split_whitespace().filter_map(|word| word.parse().ok()).collect();
///         Ok(HighScores(scores))
///     }
/// }
/// # let _ = HighScoresLoader;
/// ```
pub trait AssetLoader: Send + Sync + 'static {
    /// The asset type produced.
    type Asset: Asset;

    /// Handled extensions, without the dot, lowercase (matching ignores case). Compound
    /// extensions such as `"scene.json"` are supported and win over `"json"`.
    fn extensions(&self) -> &[&str];

    /// Decodes the file content. Called on a background thread.
    fn load(&self, bytes: &[u8], context: &LoadContext) -> KyResult<Self::Asset>;
}
