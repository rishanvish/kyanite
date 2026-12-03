//! `check-structure`: keeps the code base "airy" (many small, well-named files).
//!
//! - `limits.rs`: line limits and the list of scanned folders.
//! - `file_length.rs`: line counting.
//! - `mod_purity.rs`: `mod.rs` files may only declare and re-export.
//! - `crate_readme.rs`: every crate has a README.md.
//! - `run.rs`: walks the tree and reports.

mod crate_readme;
mod file_length;
mod limits;
mod mod_purity;
mod run;

pub use run::check;
