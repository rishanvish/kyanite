//! `KY1xxx` — game project layout, `kyanite.toml`, command line usage.

use crate::ErrorInfo;

/// No `kyanite.toml` was found in the directory or its parents.
pub const PROJECT_NOT_FOUND: ErrorInfo = ErrorInfo::new(
    1001,
    "No Kyanite project found",
    "Run the command inside a game project (a folder containing `kyanite.toml`), or create one with `kyanite new <name>`.",
);
/// `kyanite.toml` is invalid.
pub const PROJECT_MANIFEST_INVALID: ErrorInfo = ErrorInfo::new(
    1002,
    "Invalid `kyanite.toml`",
    "Fix the reported field; `kyanite new` generates a valid manifest you can compare with.",
);
/// An unknown template name was given to `kyanite new`.
pub const UNKNOWN_TEMPLATE: ErrorInfo = ErrorInfo::new(
    1003,
    "Unknown project template",
    "Use one of the templates listed by `kyanite new --list-templates`.",
);
/// The destination of `kyanite new` already exists.
pub const DESTINATION_EXISTS: ErrorInfo = ErrorInfo::new(
    1004,
    "Destination folder already exists",
    "Choose another project name or delete the existing folder first.",
);
/// A command line argument is invalid.
pub const INVALID_ARGUMENT: ErrorInfo = ErrorInfo::new(
    1005,
    "Invalid command line argument",
    "Run the command with `--help` to see the accepted arguments.",
);

/// Every entry of this domain.
pub const ALL: &[&ErrorInfo] = &[
    &PROJECT_NOT_FOUND,
    &PROJECT_MANIFEST_INVALID,
    &UNKNOWN_TEMPLATE,
    &DESTINATION_EXISTS,
    &INVALID_ARGUMENT,
];
