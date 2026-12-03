//! Static catalog entry describing one error code.

use super::ErrorCode;

/// The catalog entry of an error code: what went wrong in general and how to fix it.
///
/// Entries are `const` values declared in [`crate::codes`]; engine code passes them to
/// [`crate::KyError::new`].
///
/// ```
/// use kyanite_core::codes;
/// let info = &codes::assets::ASSET_FILE_NOT_FOUND;
/// assert_eq!(info.code.to_string(), "KY2001");
/// assert!(!info.fix.is_empty());
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct ErrorInfo {
    /// The stable code.
    pub code: ErrorCode,
    /// Short summary of the problem, without trailing period.
    pub title: &'static str,
    /// Generic instructions to fix the problem.
    pub fix: &'static str,
}

impl ErrorInfo {
    /// Declares a catalog entry. Used by the files of [`crate::codes`].
    ///
    /// ```
    /// use kyanite_core::ErrorInfo;
    /// const EXAMPLE: ErrorInfo = ErrorInfo::new(42, "Example problem", "Do the right thing.");
    /// assert_eq!(EXAMPLE.code.number(), 42);
    /// ```
    pub const fn new(number: u16, title: &'static str, fix: &'static str) -> Self {
        Self { code: ErrorCode::new(number), title, fix }
    }
}
