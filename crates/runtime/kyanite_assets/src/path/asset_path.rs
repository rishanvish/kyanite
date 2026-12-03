//! `AssetPath`: a path relative to the assets root.

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use kyanite_core::{KyError, KyResult, codes};

/// A path relative to the assets root folder, written with forward slashes and case-sensitive,
/// e.g. `"models/ship.glb"`. Cheap to clone.
///
/// Creating an `AssetPath` never fails; [`AssetPath::validate`] checks it (the asset server does
/// it on every load) and rejects absolute paths, backslashes, empty segments and `..`.
///
/// ```
/// use kyanite_assets::AssetPath;
/// let path = AssetPath::new("ui/title.txt");
/// assert_eq!(path.as_str(), "ui/title.txt");
/// assert!(path.validate().is_ok());
/// assert!(AssetPath::new("../secret.txt").validate().is_err());
/// ```
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AssetPath(Arc<str>);

impl AssetPath {
    /// Wraps a path string without validating it.
    ///
    /// ```
    /// let path = kyanite_assets::AssetPath::new("sounds/jump.ogg");
    /// assert_eq!(path.to_string(), "sounds/jump.ogg");
    /// ```
    pub fn new(path: impl Into<Arc<str>>) -> Self {
        Self(path.into())
    }

    /// The path as written.
    ///
    /// ```
    /// assert_eq!(kyanite_assets::AssetPath::new("a/b.txt").as_str(), "a/b.txt");
    /// ```
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The last segment, e.g. `"ship.glb"` for `"models/ship.glb"`.
    ///
    /// ```
    /// assert_eq!(kyanite_assets::AssetPath::new("models/ship.glb").file_name(), "ship.glb");
    /// ```
    pub fn file_name(&self) -> &str {
        self.0.rsplit('/').next().unwrap_or(&self.0)
    }

    /// Possible extensions, longest first: `"level.scene.json"` gives `"scene.json"` then `"json"`.
    /// Loaders are matched against them in that order.
    ///
    /// ```
    /// let path = kyanite_assets::AssetPath::new("levels/one.scene.json");
    /// let candidates: Vec<&str> = path.extension_candidates().collect();
    /// assert_eq!(candidates, ["scene.json", "json"]);
    /// ```
    pub fn extension_candidates(&self) -> impl Iterator<Item = &str> {
        let name = self.file_name();
        name.char_indices()
            .filter(|&(index, character)| character == '.' && index > 0)
            .map(|(index, _)| &name[index + 1..])
    }

    /// Checks that the path is relative to the assets root, uses forward slashes, has no empty,
    /// `.` or `..` segment. Errors carry code `KY2100`.
    ///
    /// ```
    /// use kyanite_assets::AssetPath;
    /// assert!(AssetPath::new("models/ship.glb").validate().is_ok());
    /// let error = AssetPath::new("models/../../secret.txt").validate().unwrap_err();
    /// assert_eq!(error.code().to_string(), "KY2100");
    /// assert!(AssetPath::new("C:/game/ship.glb").validate().is_err());
    /// assert!(AssetPath::new("models\\ship.glb").validate().is_err());
    /// ```
    pub fn validate(&self) -> KyResult<()> {
        let path = self.as_str();
        let invalid = |detail: String, fix: String| {
            Err(KyError::new(&codes::assets::ASSET_PATH_INVALID, detail).with_fix(fix))
        };
        if path.is_empty() {
            return invalid(
                "the asset path is empty".into(),
                "Give a file path such as `models/ship.glb`.".into(),
            );
        }
        if path.contains('\\') {
            let fixed = path.replace('\\', "/");
            return invalid(format!("`{path}` uses backslashes"), format!("Use forward slashes: `{fixed}`."));
        }
        if path.starts_with('/') || path.contains(':') {
            return invalid(
                format!("`{path}` is absolute; asset paths are relative to the assets folder"),
                "Remove the leading folder part so the path starts inside `assets/`, e.g. `models/ship.glb`."
                    .into(),
            );
        }
        for segment in path.split('/') {
            match segment {
                ".." => {
                    return invalid(
                        format!("`{path}` uses `..` and could escape the assets folder"),
                        "Move the file inside the project's `assets/` folder and refer to it without `..`."
                            .into(),
                    );
                }
                "" | "." => {
                    return invalid(
                        format!("`{path}` contains an empty or `.` segment"),
                        "Remove the duplicated `/`, the trailing `/` or the `./` part.".into(),
                    );
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Resolves `relative` against the folder of this path, folding `.` and `..` (used by loaders
    /// that read sibling files, e.g. glTF buffers). Fails with `KY2100` if the result leaves the root.
    ///
    /// ```
    /// use kyanite_assets::AssetPath;
    /// let model = AssetPath::new("models/ship/ship.gltf");
    /// assert_eq!(model.join_relative("../textures/hull.png").unwrap().as_str(), "models/textures/hull.png");
    /// assert!(model.join_relative("../../../outside.png").is_err());
    /// ```
    pub fn join_relative(&self, relative: &str) -> KyResult<AssetPath> {
        let mut segments: Vec<&str> = self.as_str().split('/').collect();
        segments.pop();
        for segment in relative.split('/') {
            match segment {
                "" | "." => {}
                ".." => {
                    if segments.pop().is_none() {
                        return Err(KyError::new(
                            &codes::assets::ASSET_PATH_INVALID,
                            format!("`{relative}` (relative to `{self}`) leaves the assets folder"),
                        ));
                    }
                }
                other => segments.push(other),
            }
        }
        let joined = AssetPath::new(segments.join("/"));
        joined.validate()?;
        Ok(joined)
    }

    /// The file system path of this asset under `root` (no validation).
    pub(crate) fn under_root(&self, root: &Path) -> PathBuf {
        let mut full = root.to_path_buf();
        full.extend(self.as_str().split('/'));
        full
    }
}

impl fmt::Display for AssetPath {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl fmt::Debug for AssetPath {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:?}", &*self.0)
    }
}

impl From<&str> for AssetPath {
    fn from(path: &str) -> Self {
        Self::new(path)
    }
}

impl From<String> for AssetPath {
    fn from(path: String) -> Self {
        Self::new(path)
    }
}
