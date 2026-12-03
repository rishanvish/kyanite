//! # kyanite_ecs
//!
//! The ECS facade. **Every other crate and every game uses the ECS only through this crate.**
//! It re-exports a curated, stable subset of [`bevy_ecs`] (pinned to an exact version):
//! nothing else of `bevy_ecs` is part of Kyanite's API.
//!
//! - `prelude.rs`: the gameplay subset (components, resources, queries, commands, hierarchy, messages).
//! - `engine.rs`: extra items engine crates need (schedules, system sets, world access).
//!
//! The `bevy_ecs` crate itself is re-exported under the name `bevy_ecs` because the
//! `#[derive(Component)]` / `#[derive(Resource)]` macros expand to paths starting with `bevy_ecs::`.
//! The Kyanite prelude brings that name into scope, so `use kyanite::prelude::*;` is enough.
//!
//! ```
//! use kyanite_ecs::prelude::*;
//!
//! #[derive(Component)]
//! struct Health(f32);
//!
//! #[derive(Resource, Default)]
//! struct DamageTaken(f32);
//!
//! fn apply_poison(mut health_query: Query<&mut Health>, mut damage: ResMut<DamageTaken>) {
//!     for mut health in &mut health_query {
//!         health.0 -= 1.0;
//!         damage.0 += 1.0;
//!     }
//! }
//!
//! let mut world = World::new();
//! world.init_resource::<DamageTaken>();
//! world.spawn(Health(10.0));
//! let mut schedule = kyanite_ecs::engine::Schedule::default();
//! schedule.add_systems(apply_poison);
//! schedule.run(&mut world);
//! assert_eq!(world.resource::<DamageTaken>().0, 1.0);
//! ```

pub mod engine;
pub mod prelude;

/// The underlying ECS crate. Needed by derive macros; game code must not use it directly.
#[doc(hidden)]
pub use bevy_ecs;
