//! Per-type system sending the queued `AssetEvent<T>` messages.

use kyanite_ecs::prelude::{MessageWriter, ResMut};

use crate::{Asset, AssetEvent, Assets};

/// Runs in `PreUpdate` after the loads are applied; reuses the queue's buffer.
pub(crate) fn send_asset_events<T: Asset>(
    mut assets: ResMut<Assets<T>>,
    mut writer: MessageWriter<AssetEvent<T>>,
) {
    if assets.has_pending_events() {
        for event in assets.drain_events() {
            writer.write(event);
        }
    }
}
