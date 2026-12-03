//! The [`App`] type, split by concern.
//!
//! - `app_struct.rs`: the struct, construction and world access.
//! - `app_building.rs`: plugins, systems, resources, messages.
//! - `app_frame.rs`: one frame (`update`) and `run`.

mod app_building;
mod app_frame;
mod app_struct;

pub use app_struct::App;
