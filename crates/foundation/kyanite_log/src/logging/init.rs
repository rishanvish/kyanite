//! Installs the global `tracing` subscriber.

use tracing_subscriber::EnvFilter;

use super::{LogFormat, LogOptions};

/// Name of the environment variable that overrides [`LogOptions::filter`].
pub const LOG_FILTER_ENV: &str = "KYANITE_LOG";

/// Installs the global logger. Calling it again is harmless: later calls are ignored and
/// return `false`. Logs go to standard error so that standard output stays clean for `--json`.
///
/// ```
/// use kyanite_log::{init_logging, LogOptions};
/// let first = init_logging(&LogOptions::default());
/// let second = init_logging(&LogOptions::default());
/// assert!(!second || first);
/// ```
pub fn init_logging(options: &LogOptions) -> bool {
    let filter = EnvFilter::try_from_env(LOG_FILTER_ENV)
        .or_else(|_| EnvFilter::try_new(&options.filter))
        .unwrap_or_else(|_| EnvFilter::new("info"));
    let builder = tracing_subscriber::fmt().with_env_filter(filter).with_writer(std::io::stderr);
    match options.format {
        LogFormat::Human => builder.with_target(false).try_init().is_ok(),
        LogFormat::Json => builder.json().try_init().is_ok(),
    }
}
