//! `LoadContext`: what a loader knows about the file it decodes.

use std::path::{Path, PathBuf};

use kyanite_core::{KyError, KyResult, codes};

use crate::AssetPath;
use crate::path::missing_file_error;

/// Information given to [`crate::AssetLoader::load`]: the asset path, the file on disk, and a way
/// to read sibling files (e.g. a glTF's external buffers) without leaving the assets folder.
///
/// ```
/// use kyanite_assets::LoadContext;
/// let context = LoadContext::new("assets", "models/ship.gltf");
/// assert_eq!(context.asset_path().as_str(), "models/ship.gltf");
/// assert!(context.full_path().ends_with("ship.gltf"));
/// ```
#[derive(Clone, Debug)]
pub struct LoadContext {
    root: PathBuf,
    asset_path: AssetPath,
    full_path: PathBuf,
}

impl LoadContext {
    /// A context for `asset_path` under the assets folder `root` (useful to test a loader alone).
    ///
    /// ```
    /// let context = kyanite_assets::LoadContext::new("assets", "a.txt");
    /// assert_eq!(context.asset_path().file_name(), "a.txt");
    /// ```
    pub fn new(root: impl Into<PathBuf>, asset_path: impl Into<AssetPath>) -> Self {
        let root = root.into();
        let asset_path = asset_path.into();
        let full_path = asset_path.under_root(&root);
        Self { root, asset_path, full_path }
    }

    /// The path of the asset being loaded, relative to the assets folder.
    ///
    /// ```
    /// let context = kyanite_assets::LoadContext::new("assets", "ui/title.txt");
    /// assert_eq!(context.asset_path().to_string(), "ui/title.txt");
    /// ```
    pub fn asset_path(&self) -> &AssetPath {
        &self.asset_path
    }

    /// The file on disk.
    ///
    /// ```
    /// let context = kyanite_assets::LoadContext::new("assets", "ui/title.txt");
    /// assert!(context.full_path().starts_with("assets"));
    /// ```
    pub fn full_path(&self) -> &Path {
        &self.full_path
    }

    /// Reads a file given relative to the asset's folder (`..` allowed while staying inside the
    /// assets folder). Errors: `KY2100` (leaves the folder), `KY2001` (missing), `KY0001` (I/O).
    ///
    /// ```
    /// # let root = std::env::temp_dir().join("kyanite_doc_load_context");
    /// # std::fs::create_dir_all(root.join("models")).unwrap();
    /// # std::fs::write(root.join("models/ship.bin"), [1u8, 2, 3]).unwrap();
    /// let context = kyanite_assets::LoadContext::new(&root, "models/ship.gltf");
    /// assert_eq!(context.read_relative("ship.bin").unwrap(), [1, 2, 3]);
    /// assert!(context.read_relative("../../escape.bin").is_err());
    /// ```
    pub fn read_relative(&self, relative: &str) -> KyResult<Vec<u8>> {
        let sibling = self.asset_path.join_relative(relative)?;
        read_asset_file(&sibling, &sibling.under_root(&self.root))
    }

    /// Reads the bytes of the asset itself.
    pub(crate) fn read_own_bytes(&self) -> KyResult<Vec<u8>> {
        read_asset_file(&self.asset_path, &self.full_path)
    }
}

/// Reads a file, mapping "not found" to `KY2001` with suggestions and other failures to `KY0001`.
fn read_asset_file(path: &AssetPath, full_path: &Path) -> KyResult<Vec<u8>> {
    std::fs::read(full_path).map_err(|error| match error.kind() {
        std::io::ErrorKind::NotFound => missing_file_error(path, full_path),
        _ => KyError::new(
            &codes::core::IO_FAILURE,
            format!("cannot read asset `{path}` (`{}`)", full_path.display()),
        )
        .with_source(error),
    })
}
