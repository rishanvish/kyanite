//! `App` definition and world access.

use std::collections::HashSet;

use kyanite_core::{FixedTimestep, FrameClock};
use kyanite_ecs::engine::{Schedule, Schedules};
use kyanite_ecs::prelude::World;

use crate::runner::Runner;
use crate::{ExitRequest, FixedUpdate, Last, PostUpdate, PreUpdate, Render, Startup, Time, Update};

/// A Kyanite application: the ECS world, its plugins and systems, and the loop that runs frames.
///
/// ```
/// use kyanite_app::prelude::*;
/// let mut app = App::new();
/// app.update();
/// assert_eq!(app.world().resource::<Time>().frame_index(), 1);
/// ```
pub struct App {
    pub(crate) world: World,
    pub(crate) plugin_names: HashSet<&'static str>,
    pub(crate) runner: Option<Box<dyn Runner>>,
    pub(crate) clock: FrameClock,
    pub(crate) fixed_timestep: FixedTimestep,
    pub(crate) startup_done: bool,
}

impl App {
    /// Creates an empty app with every schedule, the [`Time`] and [`ExitRequest`] resources,
    /// a real-time clock and a 60 Hz fixed timestep.
    ///
    /// ```
    /// let app = kyanite_app::App::new();
    /// assert!(app.world().contains_resource::<kyanite_app::Time>());
    /// ```
    pub fn new() -> Self {
        let mut world = World::new();
        let mut schedules = Schedules::default();
        schedules.insert(Schedule::new(Startup));
        schedules.insert(Schedule::new(PreUpdate));
        schedules.insert(Schedule::new(FixedUpdate));
        schedules.insert(Schedule::new(Update));
        schedules.insert(Schedule::new(PostUpdate));
        schedules.insert(Schedule::new(Render));
        schedules.insert(Schedule::new(Last));
        schedules.add_systems(Last, kyanite_ecs::bevy_ecs::message::message_update_system);
        world.insert_resource(schedules);
        world.init_resource::<Time>();
        world.init_resource::<ExitRequest>();
        Self {
            world,
            plugin_names: HashSet::new(),
            runner: None,
            clock: FrameClock::real_time(),
            fixed_timestep: FixedTimestep::default(),
            startup_done: false,
        }
    }

    /// Read access to the ECS world.
    ///
    /// ```
    /// let app = kyanite_app::App::new();
    /// assert!(app.world().contains_resource::<kyanite_app::ExitRequest>());
    /// ```
    pub fn world(&self) -> &World {
        &self.world
    }

    /// Write access to the ECS world (tests, tools, editor).
    ///
    /// ```
    /// let mut app = kyanite_app::App::new();
    /// let entity = app.world_mut().spawn_empty().id();
    /// assert!(app.world().get_entity(entity).is_ok());
    /// ```
    pub fn world_mut(&mut self) -> &mut World {
        &mut self.world
    }

    /// Replaces the frame clock, e.g. `FrameClock::deterministic(..)` for headless runs and tests.
    ///
    /// ```
    /// use std::time::Duration;
    /// use kyanite_core::FrameClock;
    /// let mut app = kyanite_app::App::new();
    /// app.set_clock(FrameClock::deterministic(Duration::from_millis(10)));
    /// app.update();
    /// assert_eq!(app.world().resource::<kyanite_app::Time>().elapsed_seconds(), 0.01);
    /// ```
    pub fn set_clock(&mut self, clock: FrameClock) -> &mut Self {
        self.clock = clock;
        self
    }

    /// Changes the rate of [`FixedUpdate`] (steps per second, default 60).
    ///
    /// ```
    /// let mut app = kyanite_app::App::new();
    /// app.set_fixed_rate_hz(120);
    /// ```
    pub fn set_fixed_rate_hz(&mut self, hz: u32) -> &mut Self {
        self.fixed_timestep = FixedTimestep::from_hz(hz);
        self
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}
