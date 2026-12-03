//! `KY0xxx` — engine internals, configuration and I/O.

use crate::ErrorInfo;

/// A file system operation failed.
pub const IO_FAILURE: ErrorInfo = ErrorInfo::new(
    1,
    "File system operation failed",
    "Check that the path exists, that you have permission to access it and that the disk is not full.",
);
/// A text file (RON, TOML, JSON) could not be parsed.
pub const TEXT_PARSE_FAILURE: ErrorInfo = ErrorInfo::new(
    2,
    "Text file could not be parsed",
    "Open the file at the reported line and column and fix the syntax; compare with the documented schema.",
);
/// A value is outside its allowed range.
pub const VALUE_OUT_OF_RANGE: ErrorInfo =
    ErrorInfo::new(3, "Value out of allowed range", "Use a value inside the range given in the message.");
/// An engine invariant was broken: this is a bug in Kyanite itself.
pub const INTERNAL_BUG: ErrorInfo = ErrorInfo::new(
    999,
    "Internal engine error (bug in Kyanite)",
    "This is not your fault. Report it with the full message at https://github.com/rishanvish/kyanite/issues.",
);

/// Every entry of this domain.
pub const ALL: &[&ErrorInfo] = &[&IO_FAILURE, &TEXT_PARSE_FAILURE, &VALUE_OUT_OF_RANGE, &INTERNAL_BUG];
