//! Engine-wide error handling.
//!
//! - `code.rs`: [`ErrorCode`], the stable `KYnnnn` identifier.
//! - `domain.rs`: [`ErrorDomain`], the engine area a code belongs to (one range of 1000 codes each).
//! - `info.rs`: [`ErrorInfo`], the static catalog entry (title + generic fix).
//! - `ky_error.rs`: [`KyError`], the runtime error value returned by engine APIs.
//! - `report.rs`: [`ErrorReport`], the serializable form used by `--json` outputs.
//! - `catalog/`: every known error code, one file per domain.

pub mod catalog;
mod code;
mod domain;
mod info;
mod ky_error;
mod report;

pub use code::{ERROR_DOCS_URL, ErrorCode, ParseErrorCodeError};
pub use domain::ErrorDomain;
pub use info::ErrorInfo;
pub use ky_error::{KyError, KyResult};
pub use report::ErrorReport;
