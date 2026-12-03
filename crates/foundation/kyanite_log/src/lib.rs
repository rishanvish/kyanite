//! # kyanite_log
//!
//! - `logging/`: [`init_logging`] installs the global logger once (human-readable or JSON lines).
//!   Engine crates log with the re-exported [`tracing`] macros (`info!`, `warn!`, ...).
//! - `diagnostics/`: [`FrameTimeStats`], rolling frame-time statistics without allocation per frame.
//!
//! ```
//! use kyanite_log::{init_logging, LogOptions, LogFormat};
//! init_logging(&LogOptions { format: LogFormat::Human, filter: "warn".into() });
//! kyanite_log::tracing::warn!("logging works");
//! ```

pub mod diagnostics;
pub mod logging;

pub use diagnostics::FrameTimeStats;
pub use logging::{LogFormat, LogOptions, init_logging};
pub use tracing;
