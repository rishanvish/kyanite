//! Frame order, fixed steps and determinism.

use std::time::Duration;

use kyanite_app::prelude::*;
use kyanite_core::FrameClock;

#[derive(Resource, Default)]
struct Trace(Vec<&'static str>);

fn trace(label: &'static str) -> impl FnMut(ResMut<Trace>) {
    move |mut trace: ResMut<Trace>| trace.0.push(label)
}

#[test]
fn schedules_run_in_documented_order() {
    let mut app = App::new();
    app.init_resource::<Trace>();
    app.set_clock(FrameClock::deterministic(Duration::from_secs_f64(1.0 / 60.0)));
    app.add_systems(Startup, trace("startup"));
    app.add_systems(PreUpdate, trace("pre"));
    app.add_systems(FixedUpdate, trace("fixed"));
    app.add_systems(Update, trace("update"));
    app.add_systems(PostUpdate, trace("post"));
    app.add_systems(Render, trace("render"));
    app.add_systems(Last, trace("last"));
    app.update();
    assert_eq!(
        app.world().resource::<Trace>().0,
        ["startup", "pre", "fixed", "update", "post", "render", "last"]
    );
}

#[derive(Resource, Default)]
struct Position(f32);

fn move_forward(time: Res<Time>, mut position: ResMut<Position>) {
    position.0 += 2.0 * time.delta_seconds();
}

#[test]
fn fixed_update_is_deterministic() {
    let run = |frame_ms: u64| {
        let mut app = App::new();
        app.init_resource::<Position>();
        app.set_clock(FrameClock::deterministic(Duration::from_millis(frame_ms)));
        app.add_systems(FixedUpdate, move_forward);
        for _ in 0..(1000 / frame_ms) {
            app.update();
        }
        (app.world().resource::<Position>().0, app.world().resource::<Time>().fixed_step_index())
    };
    // 1 second of simulation at 60 Hz, whatever the frame rate: same number of steps, same result.
    let (fast, fast_steps) = run(10);
    let (slow, slow_steps) = run(50);
    assert_eq!(fast_steps, slow_steps);
    assert!((fast - slow).abs() < 1e-5);
}

#[test]
#[should_panic(expected = "KY3004")]
fn duplicate_plugin_panics_with_code() {
    struct Game;
    impl Plugin for Game {
        fn build(&self, _app: &mut App) {}
    }
    let mut app = App::new();
    app.add_plugin(Game);
    app.add_plugin(Game);
}
