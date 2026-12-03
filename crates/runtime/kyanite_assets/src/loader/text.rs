//! Built-in loader for plain text files (`.txt`).

use kyanite_core::{KyError, KyResult, codes};

use crate::{Asset, AssetLoader, LoadContext};

/// The content of a UTF-8 `.txt` file (dialogue, credits, configuration notes...).
///
/// ```
/// use kyanite_assets::TextAsset;
/// let text = TextAsset { text: "Press Start".into() };
/// assert_eq!(text.text.len(), 11);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextAsset {
    /// The file content.
    pub text: String,
}

impl Asset for TextAsset {}

/// Loads `.txt` files as [`TextAsset`]. Registered by [`crate::AssetsPlugin`].
///
/// ```
/// use kyanite_assets::{AssetLoader, LoadContext, TextAssetLoader};
/// let context = LoadContext::new("assets", "hello.txt");
/// let text = TextAssetLoader.load(b"Hello", &context).unwrap();
/// assert_eq!(text.text, "Hello");
/// assert_eq!(TextAssetLoader.load(&[0xff, 0xfe], &context).unwrap_err().code().to_string(), "KY2102");
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct TextAssetLoader;

impl AssetLoader for TextAssetLoader {
    type Asset = TextAsset;

    fn extensions(&self) -> &[&str] {
        &["txt"]
    }

    fn load(&self, bytes: &[u8], context: &LoadContext) -> KyResult<TextAsset> {
        match std::str::from_utf8(bytes) {
            Ok(text) => Ok(TextAsset { text: text.to_owned() }),
            Err(error) => Err(KyError::new(
                &codes::assets::ASSET_DECODE_FAILED,
                format!("`{}` is not valid UTF-8 text (byte {})", context.asset_path(), error.valid_up_to()),
            )
            .with_fix("Save the file with UTF-8 encoding.")
            .with_source(error)),
        }
    }
}
