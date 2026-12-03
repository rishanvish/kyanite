//! Library part of `rename-engine`, so it can be tested on a temporary copy.
//!
//! - `name_variants.rs`: the three spellings of a name.
//! - `walk.rs`: lists files and folders to process.
//! - `rename_tree.rs`: applies the rename to a folder.

mod name_variants;
mod rename_tree;
mod walk;

pub use name_variants::NameVariants;
pub use rename_tree::{RenameOptions, RenameSummary, rename_tree};
