//! Manual smoke test: opens a window, prints input actions, closes itself after 120 frames.
//!
//! `cargo run -p kyanite_platform --example open_window`

use kyanite_app::prelude::*;
use kyanite_input::prelude::*;
use kyanite_platform::{GamepadPlugin, PrimaryWindow, WindowPlugin};

const FRAMES_BEFORE_EXIT: u64 = 120;

fn bind_controls(mut actions: ResMut<InputActions>) {
    actions.bind("move", Binding::wasd()).bind("move", Binding::GamepadStick(GamepadStick::Left));
    actions
        .bind("jump", Binding::Key(KeyCode::Space))
        .bind("jump", Binding::GamepadButton(GamepadButton::South));
}

fn report_window(window: Res<PrimaryWindow>) {
    println!(
        "window open: {}x{} px, scale {}, vsync {}",
        window.size_pixels().x,
        window.size_pixels().y,
        window.scale_factor(),
        window.vsync()
    );
}

fn report_input(actions: Res<InputActions>, mouse: Res<Mouse>) {
    if actions.just_pressed("jump") {
        println!("jump! (cursor at {:?})", mouse.position());
    }
}

fn exit_after_frames(time: Res<Time>, mut exit: ResMut<ExitRequest>) {
    if time.frame_index() >= FRAMES_BEFORE_EXIT {
        println!("frame {}: requesting exit", time.frame_index());
        exit.request_exit();
    }
}

fn main() {
    kyanite_log::init_logging(&kyanite_log::LogOptions {
        format: kyanite_log::LogFormat::Human,
        filter: "info".into(),
    });
    let mut app = App::new();
    app.add_plugin(WindowPlugin { title: "Kyanite — open_window".into(), ..WindowPlugin::default() });
    app.add_plugin(GamepadPlugin);
    app.add_systems(Startup, (bind_controls, report_window));
    app.add_systems(Update, (report_input, exit_after_frames));
    let exit = app.run();
    println!("app exited: {exit:?}");
    assert!(exit.is_success());
}
