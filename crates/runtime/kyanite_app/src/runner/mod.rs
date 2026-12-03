//! Runners drive frames. The app owns exactly one.
//!
//! - `runner_trait.rs`: [`Runner`], implemented by window (`kyanite_platform`), XR (`kyanite_xr`)
//!   and headless runners.
//! - `headless_runner.rs`: [`HeadlessRunner`], no window: for servers, tests and `--headless --frames N`.

mod headless_runner;
mod runner_trait;

pub use headless_runner::HeadlessRunner;
pub use runner_trait::Runner;
