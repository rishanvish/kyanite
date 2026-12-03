//! `KY3xxx` — ECS, app loop, plugins and gameplay API.

use crate::ErrorInfo;

/// An entity handle refers to an entity that was despawned.
pub const ENTITY_NOT_FOUND: ErrorInfo = ErrorInfo::new(
    3001,
    "Entity does not exist",
    "The entity was despawned or never spawned; check `world.entity_exists(entity)` before using a stored handle.",
);
/// A component was requested on an entity that does not have it.
pub const COMPONENT_MISSING: ErrorInfo = ErrorInfo::new(
    3002,
    "Entity does not have this component",
    "Insert the component when spawning the entity, or use the `try_` accessor and handle `None`.",
);
/// A resource was requested but never inserted.
pub const RESOURCE_MISSING: ErrorInfo = ErrorInfo::new(
    3003,
    "Resource not found",
    "Insert the resource with `app.insert_resource(...)` before running systems that read it, or add the plugin that provides it.",
);
/// The same plugin was added twice.
pub const PLUGIN_ADDED_TWICE: ErrorInfo = ErrorInfo::new(
    3004,
    "Plugin added twice",
    "Remove the duplicate `app.add_plugin(...)` call; `DefaultPlugins` already includes the core plugins.",
);

/// Every entry of this domain.
pub const ALL: &[&ErrorInfo] =
    &[&ENTITY_NOT_FOUND, &COMPONENT_MISSING, &RESOURCE_MISSING, &PLUGIN_ADDED_TWICE];
