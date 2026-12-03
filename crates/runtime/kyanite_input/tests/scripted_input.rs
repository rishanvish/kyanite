//! Scripted input through a headless app: deterministic, frame-indexed.

use std::time::Duration;

use kyanite_app::prelude::*;
use kyanite_app::runner::HeadlessRunner;
use kyanite_core::FrameClock;
use kyanite_input::prelude::*;

#[derive(Resource, Default)]
struct Jumps(Vec<u64>);

fn bind_controls(mut actions: ResMut<InputActions>) {
    actions.bind("jump", Binding::Key(KeyCode::Space)).bind("move", Binding::arrow_keys());
}

fn record_jumps(time: Res<Time>, actions: Res<InputActions>, mut jumps: ResMut<Jumps>) {
    if actions.just_pressed("jump") {
        jumps.0.push(time.frame_index());
    }
}

fn app_with(script: ScriptedInput) -> App {
    let mut app = App::new();
    app.set_clock(FrameClock::deterministic(Duration::from_secs_f64(1.0 / 60.0)));
    app.add_plugin(InputPlugin).insert_resource(script).init_resource::<Jumps>();
    app.add_systems(Startup, bind_controls);
    app.add_systems(Update, record_jumps);
    app
}

#[test]
fn taps_are_seen_on_their_exact_frames() {
    let mut script = ScriptedInput::default();
    script.tap_key(3, KeyCode::Space).tap_key(10, KeyCode::Space);
    let mut app = app_with(script);
    for _ in 0..12 {
        app.update();
    }
    assert_eq!(app.world().resource::<Jumps>().0, [3, 10]);
    assert!(app.world().resource::<ScriptedInput>().is_finished());
}

#[test]
fn held_axis_over_a_frame_range() {
    let mut script = ScriptedInput::default();
    script.hold_key(2, 4, KeyCode::ArrowLeft);
    let mut app = app_with(script);
    let mut seen = Vec::new();
    for _ in 0..6 {
        app.update();
        seen.push(app.world().resource::<InputActions>().axis_2d("move").x);
    }
    assert_eq!(seen, [0.0, -1.0, -1.0, -1.0, 0.0, 0.0]);
}

#[test]
fn same_script_gives_same_result_with_headless_runner() {
    fn run_once() -> Vec<u64> {
        let mut script = ScriptedInput::default();
        script.tap_key(1, KeyCode::Space).tap_key(5, KeyCode::Space);
        let mut app = app_with(script);
        app.add_systems(Last, |jumps: Res<Jumps>, mut exit: ResMut<ExitRequest>| {
            if jumps.0.len() == 2 {
                exit.request_exit();
            }
        });
        app.set_runner(HeadlessRunner::frames(100));
        // `run` consumes the app; capture the result through a resource copied on exit.
        let jumps = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let sink = jumps.clone();
        app.add_systems(Last, move |recorded: Res<Jumps>| *sink.lock().unwrap() = recorded.0.clone());
        assert!(app.run().is_success());
        jumps.lock().unwrap().clone()
    }
    assert_eq!(run_once(), [1, 5]);
    assert_eq!(run_once(), run_once());
}

#[test]
fn script_loaded_from_json() {
    let json = r#"{"commands":[[2,{"KeyPress":"Space"}],[3,{"KeyRelease":"Space"}]]}"#;
    let script: ScriptedInput = serde_json::from_str(json).unwrap();
    let mut app = app_with(script);
    for _ in 0..4 {
        app.update();
    }
    assert_eq!(app.world().resource::<Jumps>().0, [2]);
}

#[test]
fn command_scheduled_in_the_past_runs_next_frame() {
    let mut app = app_with(ScriptedInput::default());
    app.update();
    app.update();
    app.world_mut().resource_mut::<ScriptedInput>().at_frame(1, InputCommand::KeyPress(KeyCode::Space));
    app.update();
    assert_eq!(app.world().resource::<Jumps>().0, [3]);
}
