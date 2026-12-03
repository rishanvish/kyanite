//! Gameplay subset of the ECS. Re-exported by `kyanite::prelude`.
//!
//! | Need | Item |
//! |------|------|
//! | Data attached to an entity | `#[derive(Component)]` |
//! | Global data | `#[derive(Resource)]`, read with [`Res`], write with [`ResMut`] |
//! | Iterate entities | [`Query`], filters [`With`], [`Without`], [`Changed`], [`Added`], [`Has`] |
//! | Exactly one matching entity | [`Single`] |
//! | Spawn / despawn / insert | [`Commands`], [`EntityCommands`] |
//! | Parent / children | [`ChildOf`], [`Children`] |
//! | Send data between systems | `#[derive(Message)]`, [`MessageWriter`], [`MessageReader`] |
//! | System-private state | [`Local`] |
//! | Order systems | `.chain()`, `.before(..)`, `.after(..)` from [`IntoScheduleConfigs`] |

pub use bevy_ecs::prelude::{
    Added, Bundle, ChildOf, Children, Commands, Component, Entity, EntityCommands, Has, IntoScheduleConfigs,
    Local, Message, MessageReader, MessageWriter, Mut, Name, Query, Ref, Res, ResMut, Resource, Single, With,
    Without, World,
};

/// Brings the name `bevy_ecs` into scope so that `#[derive(Component)]` works in game crates
/// that only depend on Kyanite.
#[doc(hidden)]
pub use bevy_ecs;
