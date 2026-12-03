//! Iteration over and lookup in the whole catalog.

use super::{assets, audio, build, core, editor, gameplay, network, project, render, xr};
use crate::{ErrorCode, ErrorInfo};

const DOMAIN_TABLES: [&[&ErrorInfo]; 10] = [
    core::ALL,
    project::ALL,
    assets::ALL,
    gameplay::ALL,
    render::ALL,
    xr::ALL,
    audio::ALL,
    network::ALL,
    build::ALL,
    editor::ALL,
];

/// Iterates over every catalog entry, in code order per domain.
///
/// ```
/// assert!(kyanite_core::codes::all().count() > 10);
/// ```
pub fn all() -> impl Iterator<Item = &'static ErrorInfo> {
    DOMAIN_TABLES.into_iter().flat_map(|table| table.iter().copied())
}

/// Finds the catalog entry of a code, used by `kyanite explain KY2001`.
///
/// ```
/// use kyanite_core::{codes, ErrorCode};
/// let info = codes::lookup(ErrorCode::new(2001)).unwrap();
/// assert_eq!(info, &codes::assets::ASSET_FILE_NOT_FOUND);
/// assert!(codes::lookup(ErrorCode::new(9999)).is_none());
/// ```
pub fn lookup(code: ErrorCode) -> Option<&'static ErrorInfo> {
    all().find(|info| info.code == code)
}
