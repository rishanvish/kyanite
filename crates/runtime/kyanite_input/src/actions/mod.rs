//! Named actions: the one way gameplay reads input.
//!
//! - `binding.rs`: [`Binding`], a physical input bound to an action (keys, buttons, 2D axes).
//! - `input_actions.rs`: [`InputActions`], the resource gameplay queries by action name.

mod binding;
mod input_actions;

pub use binding::Binding;
pub use input_actions::InputActions;
