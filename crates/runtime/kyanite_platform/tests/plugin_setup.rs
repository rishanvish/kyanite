//! Plugin wiring that does not need a display (the window itself opens only in `app.run()`).
#![cfg(not(target_os = "android"))]

use kyanite_app::prelude::*;
use kyanite_input::prelude::*;
use kyanite_platform::{WindowCloseRequested, WindowPlugin, WindowResized};

#[test]
fn window_plugin_adds_input_and_messages_without_opening_a_window() {
    let mut app = App::new();
    app.add_plugin(WindowPlugin::default());
    app.update();
    assert!(app.world().contains_resource::<Keyboard>());
    assert!(app.world().contains_resource::<InputActions>());
    app.world_mut().write_message(WindowResized { width: 10, height: 10 });
    app.world_mut().write_message(WindowCloseRequested);
}

#[test]
fn input_plugin_added_first_is_reused() {
    let mut app = App::new();
    app.add_plugin(InputPlugin);
    app.add_plugin(WindowPlugin::default());
    app.update();
}
