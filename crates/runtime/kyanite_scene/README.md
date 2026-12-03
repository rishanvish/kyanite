# kyanite_scene

Scenes (group `runtime`): spatial components, the scene-component registry and the strict JSON
scene / prefab format of ADR 0006. Depends on `kyanite_core`, `kyanite_math`, `kyanite_ecs`, `kyanite_app`.
User and agent reference of the file format: [`docs/scene-format.md`](../../../docs/scene-format.md).

- `src/transform/` — `Transform` (local; Euler degrees in JSON), `GlobalTransform` (computed, never saved),
  `TransformPropagationPlugin` (`PostUpdate`, iterative, no per-frame allocation once warm).
- `src/identity/` — `SceneEntityId` (the `"id"` of the file), `SceneEntityNote` (the `"note"`).
- `src/registry/` — `ComponentRegistry` resource, `ComponentRegistration` (name, JSON Schema, JSON codec),
  `SceneAppExt` (`app.register_component::<T>()`, `app.register_component_as::<T>("Name")`).
- `src/format/` — `SceneFile` / `SceneEntity`, parsing with `file:line:column` + JSON path errors,
  structure checks (`KY2005` duplicate id, `KY2006` unknown parent / cycle), registry checks
  (`KY2004` unknown component, `KY2003` bad value), deterministic writer, `export_scene_schema`.
- `src/spawn/` — `spawn_scene` / `spawn_prefab` (all-or-nothing), `capture_scene`.
- `src/plugin.rs` — `ScenePlugin`: propagation + registry with built-ins `Transform` and `Name`.
- `tests/` — round trip, every error code, propagation; sample file `tests/data/small_level.scene.json`.

Hierarchy uses the ECS facade's `ChildOf` / `Children`. A component must derive
`Component, Clone, Serialize, Deserialize, JsonSchema` (with `#[serde(deny_unknown_fields)]`) and be
registered to appear in scene files.
