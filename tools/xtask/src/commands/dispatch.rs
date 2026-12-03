//! Maps command names to their implementation.

use crate::{layering, structure};

/// Help text listing the commands.
pub const HELP: &str = "commands:\n  check-structure   file length, mod.rs purity, crate READMEs\n  check-layers      crate group dependency direction\n  check-all         every check";

/// Runs a command by name.
pub fn run(command: &str, _args: &[String]) -> Result<(), String> {
    match command {
        "check-structure" => structure::check(),
        "check-layers" => layering::check(),
        "check-all" => {
            let structure_result = structure::check();
            let layers_result = layering::check();
            structure_result.and(layers_result)
        }
        other => Err(format!("unknown command `{other}`\n{HELP}")),
    }
}
