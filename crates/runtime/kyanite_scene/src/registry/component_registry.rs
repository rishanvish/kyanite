//! `ComponentRegistry`: every component that may appear in a scene file, by JSON name.

use std::any::TypeId;

use indexmap::IndexMap;
use kyanite_ecs::bevy_ecs;
use kyanite_ecs::prelude::{Component, Resource};
use schemars::JsonSchema;
use serde::Serialize;
use serde::de::DeserializeOwned;

use super::ComponentRegistration;

/// The components scene files may use, keyed by JSON name. Filled by
/// [`crate::SceneAppExt::register_component`]; [`crate::ScenePlugin`] registers `Transform` and `Name`.
///
/// ```
/// use kyanite_scene::{ComponentRegistry, prelude::*};
/// let mut registry = ComponentRegistry::default();
/// registry.register::<Transform>();
/// assert!(registry.contains("Transform"));
/// assert_eq!(registry.names().collect::<Vec<_>>(), ["Transform"]);
/// ```
#[derive(Resource, Default)]
pub struct ComponentRegistry {
    by_name: IndexMap<String, ComponentRegistration>,
}

impl ComponentRegistry {
    /// Registers `T` under its Rust type's short name (`my_game::Health` → `"Health"`).
    /// Registering the same type again under the same name does nothing.
    ///
    /// # Panics
    /// If the name is already used by another type, or the type is registered under another name
    /// (a programming error found at startup; use [`ComponentRegistry::register_as`]).
    ///
    /// ```
    /// use kyanite_scene::{ComponentRegistry, prelude::*};
    /// let mut registry = ComponentRegistry::default();
    /// registry.register::<Transform>().register::<Transform>();
    /// assert_eq!(registry.len(), 1);
    /// ```
    pub fn register<T>(&mut self) -> &mut Self
    where
        T: Component + Serialize + DeserializeOwned + JsonSchema + Clone,
    {
        self.register_as::<T>(short_type_name(std::any::type_name::<T>()))
    }

    /// Registers `T` under an explicit JSON name (e.g. to avoid a clash between two crates).
    ///
    /// ```
    /// use kyanite_scene::{ComponentRegistry, prelude::*};
    /// let mut registry = ComponentRegistry::default();
    /// registry.register_as::<Transform>("Pose");
    /// assert!(registry.contains("Pose"));
    /// ```
    pub fn register_as<T>(&mut self, name: &str) -> &mut Self
    where
        T: Component + Serialize + DeserializeOwned + JsonSchema + Clone,
    {
        self.add(ComponentRegistration::of::<T>(name))
    }

    /// Adds a prepared registration, with the same rules as [`ComponentRegistry::register`].
    pub(crate) fn add(&mut self, registration: ComponentRegistration) -> &mut Self {
        if let Some(existing) = self.by_name.get(registration.name()) {
            assert!(
                existing.type_id() == registration.type_id(),
                "scene component name `{}` is already registered for `{}`; register `{}` with \
                 `register_component_as::<T>(\"OtherName\")`",
                registration.name(),
                existing.type_name(),
                registration.type_name(),
            );
            return self;
        }
        if let Some(existing) = self.by_type(registration.type_id()) {
            panic!(
                "`{}` is already registered as scene component `{}`; a type has one JSON name",
                registration.type_name(),
                existing.name(),
            );
        }
        self.by_name.insert(registration.name().to_owned(), registration);
        self
    }

    /// The registration named `name`.
    ///
    /// ```
    /// let registry = kyanite_scene::ComponentRegistry::default();
    /// assert!(registry.get("Transform").is_none());
    /// ```
    pub fn get(&self, name: &str) -> Option<&ComponentRegistration> {
        self.by_name.get(name)
    }

    /// The JSON name of component type `T`, if registered.
    ///
    /// ```
    /// use kyanite_scene::{ComponentRegistry, prelude::*};
    /// let mut registry = ComponentRegistry::default();
    /// registry.register::<Transform>();
    /// assert_eq!(registry.name_of::<Transform>(), Some("Transform"));
    /// ```
    pub fn name_of<T: 'static>(&self) -> Option<&str> {
        self.by_type(TypeId::of::<T>()).map(ComponentRegistration::name)
    }

    /// Whether a component is registered under `name`.
    ///
    /// ```
    /// assert!(!kyanite_scene::ComponentRegistry::default().contains("Health"));
    /// ```
    pub fn contains(&self, name: &str) -> bool {
        self.by_name.contains_key(name)
    }

    /// Registered names, in registration order.
    ///
    /// ```
    /// assert_eq!(kyanite_scene::ComponentRegistry::default().names().count(), 0);
    /// ```
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.by_name.keys().map(String::as_str)
    }

    /// Every registration, in registration order.
    ///
    /// ```
    /// assert_eq!(kyanite_scene::ComponentRegistry::default().iter().count(), 0);
    /// ```
    pub fn iter(&self) -> impl Iterator<Item = &ComponentRegistration> {
        self.by_name.values()
    }

    /// Number of registered components.
    ///
    /// ```
    /// assert_eq!(kyanite_scene::ComponentRegistry::default().len(), 0);
    /// ```
    pub fn len(&self) -> usize {
        self.by_name.len()
    }

    /// Whether no component is registered.
    ///
    /// ```
    /// assert!(kyanite_scene::ComponentRegistry::default().is_empty());
    /// ```
    pub fn is_empty(&self) -> bool {
        self.by_name.is_empty()
    }

    /// Registered names, sorted and comma-separated (for error messages).
    pub(crate) fn sorted_names_list(&self) -> String {
        let mut names: Vec<&str> = self.names().collect();
        names.sort_unstable();
        names.join(", ")
    }

    fn by_type(&self, type_id: TypeId) -> Option<&ComponentRegistration> {
        self.by_name.values().find(|registration| registration.type_id() == type_id)
    }
}

/// `my_game::player::Health<f32>` → `Health`.
fn short_type_name(full_name: &str) -> &str {
    let without_generics = full_name.split('<').next().unwrap_or(full_name);
    without_generics.rsplit("::").next().unwrap_or(without_generics)
}

#[cfg(test)]
mod tests {
    use super::short_type_name;

    #[test]
    fn short_names() {
        assert_eq!(short_type_name("a::b::Health"), "Health");
        assert_eq!(short_type_name("a::Wrapper<b::Inner>"), "Wrapper");
        assert_eq!(short_type_name("Plain"), "Plain");
    }
}
