//! `SceneAppExt`: registering scene components from a plugin with `app.register_component::<T>()`.

use kyanite_app::App;
use kyanite_ecs::prelude::Component;
use schemars::JsonSchema;
use serde::Serialize;
use serde::de::DeserializeOwned;

use super::ComponentRegistry;

/// Adds component registration to [`App`]. A component must be registered to appear in scene files.
///
/// ```
/// use kyanite_app::prelude::*;
/// use kyanite_scene::{ComponentRegistry, prelude::*};
/// use serde::{Deserialize, Serialize};
///
/// /// Hit points of a character.
/// #[derive(Component, Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
/// #[serde(deny_unknown_fields)]
/// struct Health {
///     current: f32,
///     max: f32,
/// }
///
/// let mut app = App::new();
/// app.add_plugin(ScenePlugin);
/// app.register_component::<Health>();
/// assert!(app.world().resource::<ComponentRegistry>().contains("Health"));
/// ```
pub trait SceneAppExt {
    /// Registers `T` under its type's short name (`"Health"`). See [`ComponentRegistry::register`].
    ///
    /// ```
    /// use kyanite_app::App;
    /// use kyanite_scene::prelude::*;
    /// let mut app = App::new();
    /// app.register_component::<Transform>();
    /// ```
    fn register_component<T>(&mut self) -> &mut Self
    where
        T: Component + Serialize + DeserializeOwned + JsonSchema + Clone;

    /// Registers `T` under an explicit JSON name. See [`ComponentRegistry::register_as`].
    ///
    /// ```
    /// use kyanite_app::App;
    /// use kyanite_scene::prelude::*;
    /// let mut app = App::new();
    /// app.register_component_as::<Transform>("Pose");
    /// ```
    fn register_component_as<T>(&mut self, name: &str) -> &mut Self
    where
        T: Component + Serialize + DeserializeOwned + JsonSchema + Clone;
}

impl SceneAppExt for App {
    fn register_component<T>(&mut self) -> &mut Self
    where
        T: Component + Serialize + DeserializeOwned + JsonSchema + Clone,
    {
        self.world_mut().get_resource_or_init::<ComponentRegistry>().register::<T>();
        self
    }

    fn register_component_as<T>(&mut self, name: &str) -> &mut Self
    where
        T: Component + Serialize + DeserializeOwned + JsonSchema + Clone,
    {
        self.world_mut().get_resource_or_init::<ComponentRegistry>().register_as::<T>(name);
        self
    }
}
