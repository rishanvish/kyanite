//! The [`AssetServer`] resource: starts loads (background worker threads or blocking), tracks
//! their [`LoadState`], moves finished assets into `Assets<T>` during `PreUpdate`, and reloads
//! changed files when hot reload is on.

mod apply;
mod asset_server;
mod file_watcher;
mod load_job;
mod load_state;
mod server_loading;
mod sync;
mod tracking;
mod worker_pool;

pub(crate) use apply::apply_asset_changes;
pub use asset_server::AssetServer;
pub use load_state::LoadState;
