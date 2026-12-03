//! `rename-engine <new-name> [--dry-run]`: renames the engine everywhere. See README.md.

use std::path::PathBuf;
use std::process::ExitCode;

use rename_engine::{NameVariants, RenameOptions, rename_tree};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let dry_run = args.iter().any(|arg| arg == "--dry-run");
    let Some(new_name) = args.iter().find(|arg| !arg.starts_with("--")) else {
        eprintln!("usage: rename-engine <new-name> [--dry-run]");
        return ExitCode::from(2);
    };
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let root = root.canonicalize().unwrap_or(root);
    let current = match std::fs::read_to_string(root.join("ENGINE_NAME")) {
        Ok(text) => text.trim().to_owned(),
        Err(error) => {
            eprintln!("cannot read ENGINE_NAME at the repository root: {error}");
            return ExitCode::FAILURE;
        }
    };
    let (from, to) = match (NameVariants::new(&current), NameVariants::new(new_name)) {
        (Ok(from), Ok(to)) => (from, to),
        (Err(message), _) | (_, Err(message)) => {
            eprintln!("{message}");
            return ExitCode::from(2);
        }
    };
    match rename_tree(&root, &from, &to, &RenameOptions { dry_run }) {
        Ok(summary) => {
            println!(
                "{} `{}` -> `{}`: {} file(s) edited, {} path(s) renamed",
                if dry_run { "[dry run]" } else { "renamed" },
                from.lower,
                to.lower,
                summary.files_edited,
                summary.paths_renamed
            );
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("rename failed: {message}");
            ExitCode::FAILURE
        }
    }
}
