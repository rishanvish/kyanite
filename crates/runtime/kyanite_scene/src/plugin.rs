//! `ScenePlugin`: transforms, their propagation, and the component registry with built-ins.

use kyanite_app::{App, Plugin};

use crate::registry::{ComponentRegistration, ComponentRegistry, SceneAppExt};
use crate::transform::{Transform, TransformPropagationPlugin};

/// Adds [`TransformPropagationPlugin`] and the [`ComponentRegistry`] with the built-in scene
/// components `Transform` and `Name` (a plain string in JSON).
///
/// ```
/// use kyanite_app::App;
/// use kyanite_scene::{ComponentRegistry, prelude::*};
///
/// let mut app = App::new();
/// app.add_plugin(ScenePlugin);
/// let registry = app.world().resource::<ComponentRegistry>();
/// assert!(registry.contains("Transform") && registry.contains("Name"));
/// ```
pub struct ScenePlugin;

impl Plugin for ScenePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugin(TransformPropagationPlugin);
        app.register_component::<Transform>();
        app.world_mut().get_resource_or_init::<ComponentRegistry>().add(ComponentRegistration::entity_name());
    }
}
