//! The schedules of a frame. Each is a label passed to [`crate::App::add_systems`].
//!
//! Order of one frame (see [`crate::App::update`]):
//!
//! 1. [`Startup`] — only once, before the first frame.
//! 2. [`PreUpdate`] — engine: read input, poll network, load assets.
//! 3. [`FixedUpdate`] — **gameplay and physics**, 0..n times per frame at a fixed rate (60 Hz by default).
//! 4. [`Update`] — per-frame logic that does not need determinism (UI, camera smoothing).
//! 5. [`PostUpdate`] — engine: propagate transforms, audio positions.
//! 6. [`Render`] — engine: draw the frame.
//! 7. [`Last`] — engine: cleanup, diagnostics.

use kyanite_ecs::bevy_ecs;
use kyanite_ecs::engine::ScheduleLabel;

/// Runs once before the first frame. Spawn the initial entities here.
#[derive(ScheduleLabel, Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Startup;

/// Engine stage before gameplay: input, network, asset loading.
#[derive(ScheduleLabel, Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct PreUpdate;

/// Gameplay and physics at a fixed rate. The recommended place for game logic: it is deterministic.
#[derive(ScheduleLabel, Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct FixedUpdate;

/// Once per rendered frame, after the fixed steps.
#[derive(ScheduleLabel, Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Update;

/// Engine stage after gameplay: transform propagation, audio listener positions.
#[derive(ScheduleLabel, Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct PostUpdate;

/// Engine stage that draws the frame.
#[derive(ScheduleLabel, Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Render;

/// Last engine stage of the frame: cleanup and diagnostics.
#[derive(ScheduleLabel, Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Last;
