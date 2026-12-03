//! Asset paths: validation (relative, forward slashes, no `..`), extensions, and the
//! "did you mean" suggestions of missing-file errors.

mod asset_path;
mod suggestions;

pub use asset_path::AssetPath;
pub(crate) use suggestions::missing_file_error;
