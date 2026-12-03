//! # kyanite_core
//!
//! The lowest layer of the Kyanite engine. It has no internal dependency and contains:
//!
//! - [`error`]: the engine-wide error type [`KyError`] with **stable error codes**
//!   (`KY2001`, ...), a human readable cause, a proposed fix and a documentation link.
//!   Every fallible engine API returns [`KyResult`].
//! - [`time`]: frame clock and deterministic fixed-step accumulator.
//!
//! ```
//! use kyanite_core::{KyError, KyResult, codes};
//!
//! fn load(path: &str) -> KyResult<()> {
//!     Err(KyError::new(&codes::assets::ASSET_FILE_NOT_FOUND, format!("`{path}` does not exist")))
//! }
//! let error = load("level.scene.ron").unwrap_err();
//! assert_eq!(error.code().to_string(), "KY2001");
//! ```

pub mod error;
pub mod time;

pub use error::catalog as codes;
pub use error::{ErrorCode, ErrorDomain, ErrorInfo, ErrorReport, KyError, KyResult};
pub use time::{FixedTimestep, FrameClock};
