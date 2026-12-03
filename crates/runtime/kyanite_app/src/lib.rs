//! # kyanite_app
//!
//! The application object and main loop.
//!
//! - `app/`: [`App`] — world, plugins, systems, one frame (`update`) and `run`.
//! - `plugin.rs`: [`Plugin`] — how engine modules and games add themselves to an app.
//! - `schedules.rs`: the fixed list of schedules a frame runs, in order.
//! - `time/`: [`Time`] resource (one way to read the frame's delta time).
//! - `exit.rs`: [`AppExit`] — how a system asks the app to stop.
//! - `runner/`: how frames are driven (headless loop here; window and XR runners live in
//!   `kyanite_platform` and `kyanite_xr`).
//!
//! ```
//! use kyanite_app::prelude::*;
//!
//! #[derive(Resource, Default)]
//! struct FrameCounter(u32);
//!
//! fn count_frames(mut counter: ResMut<FrameCounter>) {
//!     counter.0 += 1;
//! }
//!
//! let mut app = App::new();
//! app.init_resource::<FrameCounter>();
//! app.add_systems(Update, count_frames);
//! app.update();
//! app.update();
//! assert_eq!(app.world().resource::<FrameCounter>().0, 2);
//! ```

mod app;
mod exit;
mod plugin;
pub mod runner;
mod schedules;
mod time;

pub use app::App;
pub use exit::{AppExit, ExitRequest};
pub use plugin::Plugin;
pub use schedules::{FixedUpdate, Last, PostUpdate, PreUpdate, Render, Startup, Update};
pub use time::Time;

/// Everything needed to build an app. Re-exported by `kyanite::prelude`.
pub mod prelude {
    pub use crate::{
        App, AppExit, ExitRequest, FixedUpdate, Last, Plugin, PostUpdate, PreUpdate, Render, Startup, Time,
        Update,
    };
    pub use kyanite_ecs::prelude::*;
}
