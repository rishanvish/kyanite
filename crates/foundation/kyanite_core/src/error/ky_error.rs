//! The engine-wide error value.

use std::fmt;

use super::{ErrorCode, ErrorInfo, ErrorReport};

/// Result type returned by every fallible Kyanite API.
pub type KyResult<T> = Result<T, KyError>;

type BoxedSource = Box<dyn std::error::Error + Send + Sync + 'static>;

/// An engine error: a stable code, the concrete cause, a proposed fix and a documentation link.
///
/// It is designed so that an AI agent reading the message can repair the problem alone.
///
/// ```
/// use kyanite_core::{KyError, codes};
///
/// let error = KyError::new(&codes::assets::ASSET_FILE_NOT_FOUND, "`assets/player.glb` does not exist")
///     .with_fix("Check the spelling; asset paths are relative to the project's `assets/` folder.");
/// let text = error.to_string();
/// assert!(text.starts_with("error[KY2001]"));
/// assert!(text.contains("fix:"));
/// ```
pub struct KyError {
    info: &'static ErrorInfo,
    detail: String,
    specific_fix: Option<String>,
    source: Option<BoxedSource>,
}

impl KyError {
    /// Creates an error from a catalog entry and a concrete description of what happened.
    ///
    /// ```
    /// use kyanite_core::{KyError, codes};
    /// let error = KyError::new(&codes::core::IO_FAILURE, "cannot write `out.png`");
    /// assert_eq!(error.code().number(), 1);
    /// ```
    pub fn new(info: &'static ErrorInfo, detail: impl Into<String>) -> Self {
        Self { info, detail: detail.into(), specific_fix: None, source: None }
    }

    /// Replaces the catalog's generic fix with one specific to this occurrence.
    ///
    /// ```
    /// use kyanite_core::{KyError, codes};
    /// let error = KyError::new(&codes::core::IO_FAILURE, "disk full").with_fix("Free some disk space.");
    /// assert_eq!(error.fix(), "Free some disk space.");
    /// ```
    pub fn with_fix(mut self, fix: impl Into<String>) -> Self {
        self.specific_fix = Some(fix.into());
        self
    }

    /// Attaches the underlying error that caused this one.
    ///
    /// ```
    /// use kyanite_core::{KyError, codes};
    /// let io = std::io::Error::other("denied");
    /// let error = KyError::new(&codes::core::IO_FAILURE, "cannot open file").with_source(io);
    /// assert!(std::error::Error::source(&error).is_some());
    /// ```
    pub fn with_source(mut self, source: impl std::error::Error + Send + Sync + 'static) -> Self {
        self.source = Some(Box::new(source));
        self
    }

    /// Returns the stable code.
    ///
    /// ```
    /// use kyanite_core::{KyError, codes};
    /// assert_eq!(KyError::new(&codes::core::IO_FAILURE, "x").code().to_string(), "KY0001");
    /// ```
    pub fn code(&self) -> ErrorCode {
        self.info.code
    }

    /// Returns the catalog entry.
    ///
    /// ```
    /// use kyanite_core::{KyError, codes};
    /// let error = KyError::new(&codes::core::IO_FAILURE, "x");
    /// assert_eq!(error.info().title, codes::core::IO_FAILURE.title);
    /// ```
    pub fn info(&self) -> &'static ErrorInfo {
        self.info
    }

    /// Returns the concrete description of this occurrence.
    ///
    /// ```
    /// use kyanite_core::{KyError, codes};
    /// assert_eq!(KyError::new(&codes::core::IO_FAILURE, "disk full").detail(), "disk full");
    /// ```
    pub fn detail(&self) -> &str {
        &self.detail
    }

    /// Returns the fix to apply: the specific one if set, the catalog's generic one otherwise.
    ///
    /// ```
    /// use kyanite_core::{KyError, codes};
    /// let error = KyError::new(&codes::core::IO_FAILURE, "x");
    /// assert_eq!(error.fix(), codes::core::IO_FAILURE.fix);
    /// ```
    pub fn fix(&self) -> &str {
        self.specific_fix.as_deref().unwrap_or(self.info.fix)
    }

    /// Returns the serializable report used by `--json` outputs.
    ///
    /// ```
    /// use kyanite_core::{KyError, codes};
    /// let report = KyError::new(&codes::core::IO_FAILURE, "x").report();
    /// assert_eq!(report.code.to_string(), "KY0001");
    /// ```
    pub fn report(&self) -> ErrorReport {
        ErrorReport {
            code: self.info.code,
            title: self.info.title.to_owned(),
            detail: self.detail.clone(),
            fix: self.fix().to_owned(),
            docs: self.info.code.docs_url(),
            caused_by: self.source.as_ref().map(|source| source.to_string()),
        }
    }
}

impl fmt::Display for KyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "error[{}]: {}: {}", self.info.code, self.info.title, self.detail)?;
        if let Some(source) = &self.source {
            write!(formatter, "\n  caused by: {source}")?;
        }
        write!(formatter, "\n  fix: {}", self.fix())?;
        write!(formatter, "\n  docs: {}", self.info.code.docs_url())
    }
}

impl fmt::Debug for KyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, formatter)
    }
}

impl std::error::Error for KyError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.source.as_deref().map(|source| source as &(dyn std::error::Error + 'static))
    }
}
