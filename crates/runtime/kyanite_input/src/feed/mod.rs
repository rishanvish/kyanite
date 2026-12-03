//! Raw input entry points shared by platforms, XR and tests.
//!
//! - `input_command.rs`: [`InputCommand`], one raw event, applied to the device resources.
//! - `scripted_input.rs`: [`ScriptedInput`], a frame-indexed command timeline for deterministic runs.

mod input_command;
mod scripted_input;

pub use input_command::InputCommand;
pub use scripted_input::ScriptedInput;
