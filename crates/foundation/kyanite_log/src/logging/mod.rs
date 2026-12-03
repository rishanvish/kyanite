//! Global logger installation.
//!
//! - `options.rs`: [`LogOptions`] and [`LogFormat`].
//! - `init.rs`: [`init_logging`].

mod init;
mod options;

pub use init::init_logging;
pub use options::{LogFormat, LogOptions};
