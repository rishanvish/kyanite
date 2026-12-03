//! Serializable error report for machine-readable (`--json`) outputs.

use super::ErrorCode;

/// A plain-data view of a [`crate::KyError`], stable across releases, used by `--json` outputs.
///
/// ```
/// use kyanite_core::{KyError, codes};
/// let report = KyError::new(&codes::core::IO_FAILURE, "cannot write").report();
/// let json = serde_json::to_string(&report).unwrap();
/// assert!(json.contains("\"code\":\"KY0001\""));
/// ```
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct ErrorReport {
    /// Stable code, serialized as `"KY0001"`.
    pub code: ErrorCode,
    /// Catalog title.
    pub title: String,
    /// Concrete cause of this occurrence.
    pub detail: String,
    /// Fix to apply.
    pub fix: String,
    /// Documentation URL.
    pub docs: String,
    /// Text of the underlying error, if any.
    pub caused_by: Option<String>,
}
