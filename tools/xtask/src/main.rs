//! `cargo xtask <command>`: repository maintenance tasks. See README.md.

mod commands;
mod layering;
mod structure;
mod workspace_root;

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(command) = args.first() else {
        eprintln!("usage: cargo xtask <command>\n{}", commands::HELP);
        return ExitCode::from(2);
    };
    match commands::run(command, &args[1..]) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("xtask {command}: {message}");
            ExitCode::FAILURE
        }
    }
}
