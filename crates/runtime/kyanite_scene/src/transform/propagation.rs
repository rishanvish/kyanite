//! Computes every `GlobalTransform` from the `Transform` hierarchy, once per frame in `PostUpdate`.

use kyanite_app::{App, Plugin, PostUpdate};
use kyanite_ecs::bevy_ecs::change_detection::DetectChangesMut;
use kyanite_ecs::prelude::{ChildOf, Children, Entity, Local, Query, With, Without};

use super::{GlobalTransform, Transform};

/// Adds [`propagate_transforms`] to `PostUpdate`. Included in [`crate::ScenePlugin`].
///
/// ```
/// use kyanite_app::App;
/// use kyanite_math::Vec3;
/// use kyanite_scene::{TransformPropagationPlugin, prelude::*};
///
/// let mut app = App::new();
/// app.add_plugin(TransformPropagationPlugin);
/// let entity = app.world_mut().spawn(Transform::from_position(Vec3::X)).id();
/// app.update();
/// assert_eq!(app.world().get::<GlobalTransform>(entity).unwrap().position(), Vec3::X);
/// ```
pub struct TransformPropagationPlugin;

impl Plugin for TransformPropagationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, propagate_transforms);
    }
}

/// Entities whose `GlobalTransform` must be computed from a parent's, with that parent's value.
/// Kept between frames (system-local state of [`propagate_transforms`]) so the traversal does not
/// allocate once it has grown. Games never use it directly.
///
/// ```
/// let _empty = kyanite_scene::PropagationStack::default();
/// ```
#[derive(Default)]
pub struct PropagationStack(Vec<(Entity, GlobalTransform)>);

type RootQuery<'w, 's> = Query<
    'w,
    's,
    (&'static Transform, &'static mut GlobalTransform, Option<&'static Children>),
    Without<ChildOf>,
>;
type ChildQuery<'w, 's> = Query<
    'w,
    's,
    (&'static Transform, &'static mut GlobalTransform, Option<&'static Children>),
    With<ChildOf>,
>;

/// The propagation system. Roots (no `ChildOf`) take their `Transform` as is; every child combines
/// its parent's `GlobalTransform` with its own `Transform`. A child whose parent has no `Transform`
/// is treated as a root. Iterative (no recursion), so arbitrarily deep hierarchies are safe.
///
/// ```
/// use kyanite_ecs::prelude::*;
/// use kyanite_math::Vec3;
/// use kyanite_scene::{prelude::*, propagate_transforms};
///
/// let mut world = World::new();
/// let parent = world.spawn(Transform::from_position(Vec3::X)).id();
/// let child = world.spawn((Transform::from_position(Vec3::Y), ChildOf(parent))).id();
/// let mut schedule = kyanite_ecs::engine::Schedule::default();
/// schedule.add_systems(propagate_transforms);
/// schedule.run(&mut world);
/// assert_eq!(world.get::<GlobalTransform>(child).unwrap().position(), Vec3::new(1.0, 1.0, 0.0));
/// ```
pub fn propagate_transforms(
    mut roots: RootQuery,
    mut children: ChildQuery,
    orphans: Query<(Entity, &ChildOf), With<Transform>>,
    has_transform: Query<(), With<Transform>>,
    mut stack: Local<PropagationStack>,
) {
    let stack = &mut stack.0;
    for (transform, mut global, child_list) in &mut roots {
        let computed = GlobalTransform::from(*transform);
        global.set_if_neq(computed);
        push_children(stack, child_list, computed);
    }
    for (entity, child_of) in &orphans {
        if !has_transform.contains(child_of.parent()) {
            stack.push((entity, GlobalTransform::IDENTITY));
        }
    }
    while let Some((entity, parent_global)) = stack.pop() {
        let Ok((transform, mut global, child_list)) = children.get_mut(entity) else { continue };
        let computed = parent_global.mul_transform(transform);
        global.set_if_neq(computed);
        push_children(stack, child_list, computed);
    }
}

fn push_children(
    stack: &mut Vec<(Entity, GlobalTransform)>,
    child_list: Option<&Children>,
    parent_global: GlobalTransform,
) {
    if let Some(child_list) = child_list {
        stack.extend(child_list.iter().map(|child| (*child, parent_global)));
    }
}
