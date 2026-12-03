# kyanite_assets

Asset loading (group `runtime`). Depends on `kyanite_core`, `kyanite_ecs`, `kyanite_app`, `notify` (hot reload).

- `src/asset.rs` — `Asset` marker trait.
- `src/path/` — `AssetPath` (relative to `assets/`, forward slashes, case-sensitive, no `..` → `KY2100`); missing-file error `KY2001` with "did you mean".
- `src/handle/` — `Handle<T>` (Arc: path + lazily resolved id; serialized as the path string, JSON Schema `string`), `AssetId<T>`.
- `src/storage/` — `Assets<T>` resource (`add`, `get`, `get_mut`, `remove`), `AssetEvent<T>` message (`Added`, `Modified`, `Removed`).
- `src/loader/` — `AssetLoader` trait, `LoadContext`, loader registry (`KY2002` unknown extension, `KY2101` wrong type), built-in `TextAsset` (`.txt`).
- `src/server/` — `AssetServer` (`load`, `load_blocking`, `resolve`, `load_state`), worker threads, `PreUpdate` apply system, file watcher.
- `src/plugin/` — `AssetsPlugin { root, watch_for_changes }`, `AssetsAppExt` (`init_asset`, `register_asset_loader`).

## Frame flow

`load` returns a handle at once and queues the file on a worker thread (std threads + channels).
In `PreUpdate`, finished loads are moved into `Assets<T>`, then `AssetEvent<T>` messages are sent,
so gameplay systems see the asset the same frame. Hot reload (default: debug builds) watches the
root folder, waits 50 ms for writes to settle, reloads and replaces the asset in place (same id).

## Handles in scene files

A handle is written as its path: `"mesh": "models/ship.glb"`. Deserializing gives a *pending*
handle (path known, id not yet). The scene loader calls `AssetServer::resolve(&handle)` when it
inserts the component; `load_state` also resolves, and `Assets::get` finds a pending handle's
asset by path once loaded.

Error codes: `KY2001`, `KY2002`, `KY2100`–`KY2102` (see `kyanite_core::codes::assets`).
