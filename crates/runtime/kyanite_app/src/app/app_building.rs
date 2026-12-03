//! Adding plugins, systems, resources and messages to an `App`.

use kyanite_core::{KyError, codes};
use kyanite_ecs::engine::{ScheduleLabel, ScheduleSystem, Schedules};
use kyanite_ecs::prelude::{IntoScheduleConfigs, Message, Resource};

use super::App;
use crate::Plugin;

impl App {
    /// Adds a plugin. Adding the same plugin twice is a programming error: the app panics at
    /// startup with error `KY3004`, which names the plugin.
    ///
    /// ```
    /// use kyanite_app::prelude::*;
    /// struct Empty;
    /// impl Plugin for Empty { fn build(&self, _app: &mut App) {} }
    /// let mut app = App::new();
    /// app.add_plugin(Empty);
    /// ```
    pub fn add_plugin(&mut self, plugin: impl Plugin) -> &mut Self {
        let name = plugin.name();
        if !self.plugin_names.insert(name) {
            let error =
                KyError::new(&codes::gameplay::PLUGIN_ADDED_TWICE, format!("`{name}` was added twice"));
            panic!("{error}");
        }
        plugin.build(self);
        self
    }

    /// Whether a plugin with this name (default: its Rust type name) was added.
    ///
    /// ```
    /// let app = kyanite_app::App::new();
    /// assert!(!app.has_plugin("my_game::GamePlugin"));
    /// ```
    pub fn has_plugin(&self, name: &str) -> bool {
        self.plugin_names.contains(name)
    }

    /// Adds systems to a schedule (`Startup`, `FixedUpdate`, `Update`...).
    ///
    /// ```
    /// use kyanite_app::prelude::*;
    /// fn first() {}
    /// fn second() {}
    /// let mut app = App::new();
    /// app.add_systems(Update, (first, second).chain());
    /// ```
    pub fn add_systems<M>(
        &mut self,
        schedule: impl ScheduleLabel,
        systems: impl IntoScheduleConfigs<ScheduleSystem, M>,
    ) -> &mut Self {
        let mut schedules = self.world.resource_mut::<Schedules>();
        schedules.add_systems(schedule, systems);
        self
    }

    /// Inserts a resource, replacing any previous value of the same type.
    ///
    /// ```
    /// use kyanite_app::prelude::*;
    /// #[derive(Resource)]
    /// struct Gravity(f32);
    /// let mut app = App::new();
    /// app.insert_resource(Gravity(-9.81));
    /// assert_eq!(app.world().resource::<Gravity>().0, -9.81);
    /// ```
    pub fn insert_resource<R: Resource>(&mut self, resource: R) -> &mut Self {
        self.world.insert_resource(resource);
        self
    }

    /// Inserts a resource built with `Default` (if not already present).
    ///
    /// ```
    /// use kyanite_app::prelude::*;
    /// #[derive(Resource, Default)]
    /// struct Score(u32);
    /// let mut app = App::new();
    /// app.init_resource::<Score>();
    /// assert_eq!(app.world().resource::<Score>().0, 0);
    /// ```
    pub fn init_resource<R: Resource + Default>(&mut self) -> &mut Self {
        self.world.init_resource::<R>();
        self
    }

    /// Registers a message type so systems can use `MessageWriter<M>` / `MessageReader<M>`.
    /// Messages live for two frames, then are dropped.
    ///
    /// ```
    /// use kyanite_app::prelude::*;
    /// #[derive(Message)]
    /// struct CoinPicked;
    /// let mut app = App::new();
    /// app.add_message::<CoinPicked>();
    /// ```
    pub fn add_message<M: Message>(&mut self) -> &mut Self {
        if !self.world.contains_resource::<kyanite_ecs::bevy_ecs::message::Messages<M>>() {
            kyanite_ecs::bevy_ecs::message::MessageRegistry::register_message::<M>(&mut self.world);
        }
        self
    }
}
