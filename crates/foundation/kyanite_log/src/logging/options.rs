//! Logger configuration.

/// Output format of the logs.
///
/// ```
/// assert_eq!(kyanite_log::LogFormat::default(), kyanite_log::LogFormat::Human);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LogFormat {
    /// Colored, one line per event, for terminals.
    #[default]
    Human,
    /// One JSON object per line, for tools and AI agents (`--json`).
    Json,
}

/// Logger configuration.
///
/// ```
/// let options = kyanite_log::LogOptions::default();
/// assert_eq!(options.filter, "info");
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogOptions {
    /// Output format.
    pub format: LogFormat,
    /// Filter in `tracing` env-filter syntax, e.g. `info` or `warn,kyanite_render=debug`.
    /// The `KYANITE_LOG` environment variable overrides it.
    pub filter: String,
}

impl Default for LogOptions {
    fn default() -> Self {
        Self { format: LogFormat::Human, filter: "info".to_owned() }
    }
}
