//! # kyanite_assets
//!
//! Loading game files (meshes, textures, sounds, text...) from the project's `assets/` folder.
//!
//! - `asset.rs`: [`Asset`] — marker trait of asset types.
//! - `path/`: [`AssetPath`] — relative, forward slashes, no `..`; "did you mean" on missing files.
//! - `handle/`: [`Handle`] (path + lazily resolved id, a path string in scene files) and [`AssetId`].
//! - `storage/`: [`Assets<T>`] resource and [`AssetEvent<T>`] message.
//! - `loader/`: [`AssetLoader`], [`LoadContext`], built-in [`TextAsset`] loader for `.txt`.
//! - `server/`: [`AssetServer`] — background loading on worker threads, [`LoadState`], hot reload.
//! - `plugin/`: [`AssetsPlugin`] and [`AssetsAppExt`] (`init_asset`, `register_asset_loader`).
//!
//! ```
//! use kyanite_app::prelude::*;
//! use kyanite_assets::prelude::*;
//! # let root = std::env::temp_dir().join("kyanite_doc_crate");
//! # std::fs::create_dir_all(root.join("ui")).unwrap();
//! # std::fs::write(root.join("ui/title.txt"), "Coin Rush").unwrap();
//!
//! let mut app = App::new();
//! app.add_plugin(AssetsPlugin { root, watch_for_changes: false });
//! let title: Handle<TextAsset> = app.world().resource::<AssetServer>().load("ui/title.txt");
//! for _ in 0..1000 {
//!     app.update();
//!     if app.world().resource::<AssetServer>().load_state(&title) == LoadState::Loaded {
//!         break;
//!     }
//!     std::thread::sleep(std::time::Duration::from_millis(1));
//! }
//! assert_eq!(app.world().resource::<Assets<TextAsset>>().get(&title).unwrap().text, "Coin Rush");
//! ```

mod asset;
mod handle;
mod loader;
mod path;
mod plugin;
pub mod prelude;
mod server;
mod storage;

pub use asset::Asset;
pub use handle::{AssetId, Handle};
pub use loader::{AssetLoader, LoadContext, TextAsset, TextAssetLoader};
pub use path::AssetPath;
pub use plugin::{AssetsAppExt, AssetsPlugin, default_asset_root};
pub use server::{AssetServer, LoadState};
pub use storage::{AssetEvent, Assets};
