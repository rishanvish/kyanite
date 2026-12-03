//! `check-layers`: dependencies between crate groups only go "downwards".
//!
//! - `rules.rs`: the group of each folder and which groups it may depend on.
//! - `metadata.rs`: reads `cargo metadata`.
//! - `run.rs`: compares the real dependency graph with the rules.

mod metadata;
mod rules;
mod run;

pub use run::check;
