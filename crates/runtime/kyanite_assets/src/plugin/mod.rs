//! Wiring into an `App`: [`AssetsPlugin`] (server, loading system, text loader) and
//! [`AssetsAppExt`] (`init_asset`, `register_asset_loader`).

mod app_ext;
mod assets_plugin;
mod event_system;

pub use app_ext::AssetsAppExt;
pub use assets_plugin::{AssetsPlugin, default_asset_root};
