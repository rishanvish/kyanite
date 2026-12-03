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

/// Gameplay asked for an input action that was never bound.
pub const UNKNOWN_INPUT_ACTION: ErrorInfo = ErrorInfo::new(
    3101,
    "Unknown input action",
    "Bind the action in your plugin with `input_actions.bind(\"name\", Binding::Key(KeyCode::Space))`, or fix the spelling of the name.",
);
/// The gamepad backend could not start; the game runs without gamepads.
pub const GAMEPAD_BACKEND_UNAVAILABLE: ErrorInfo = ErrorInfo::new(
    3102,
    "Gamepad support unavailable",
    "The game keeps running with keyboard and mouse only. Update the OS controller drivers, or remove `GamepadPlugin` if gamepads are not needed.",
);

/// Every entry of this domain.
pub const ALL: &[&ErrorInfo] = &[
    &ENTITY_NOT_FOUND,
    &COMPONENT_MISSING,
    &RESOURCE_MISSING,
    &PLUGIN_ADDED_TWICE,
    &UNKNOWN_INPUT_ACTION,
    &GAMEPAD_BACKEND_UNAVAILABLE,
];
