# Scene and prefab file format

Reference for humans and AI agents writing Kyanite scenes. Decision record: [ADR 0006](adr/0006-scene-format.md).
Implementation: `crates/runtime/kyanite_scene`.

## Files

| File | Content |
|---|---|
| `*.scene.json` | A level or a menu: every entity it starts with. |
| `*.prefab.json` | A reusable group of entities (a coin, an enemy), same format, spawned many times. |
| `scene.schema.json` | The JSON Schema of the two above for *your* game (generated, see below). |

Scene files are **strict JSON**: no comments, no trailing commas, and unknown keys are errors.

## Structure

```json
{
  "$schema": "./scene.schema.json",
  "format_version": 1,
  "entities": [
    {
      "id": "world_root",
      "name": "World",
      "note": "Every level entity hangs under this root",
      "components": {
        "Transform": {}
      }
    },
    {
      "id": "player",
      "name": "Player",
      "parent": "world_root",
      "components": {
        "Health": { "current": 75.0, "max": 100.0 },
        "Transform": {
          "position": [0.0, 1.0, 2.5],
          "rotation_degrees": [0.0, 45.0, 0.0],
          "scale": [1.0, 1.0, 1.0]
        }
      }
    }
  ]
}
```

Top level:

| Key | Required | Meaning |
|---|---|---|
| `$schema` | no | Path or URL of the JSON Schema; lets editors validate while you type. |
| `format_version` | yes | Always `1`. |
| `entities` | no (default `[]`) | The entities, in order. Parents usually come before their children. |

Entity:

| Key | Required | Meaning |
|---|---|---|
| `id` | yes | Unique in the file, non-empty, chosen freely: `"player"`, `"coin_1"`, `"door_left"`. |
| `name` | no | Human-readable name (the `Name` component). Does not need to be unique. |
| `parent` | no | The `id` of the parent entity. Omit for a root. The child's `Transform` is relative to the parent. |
| `note` | no | Free text explaining the entity (there are no comments in JSON). Kept when the scene is saved. |
| `components` | no (default `{}`) | Components keyed by registered component name. |

## Built-in components

`ScenePlugin` registers:

| Name | JSON | Notes |
|---|---|---|
| `Transform` | `{"position": [x, y, z], "rotation_degrees": [x, y, z], "scale": [x, y, z]}` | Every key optional (defaults `[0,0,0]`, `[0,0,0]`, `[1,1,1]`). Meters, Y up, -Z forward. Rotation: Euler angles in degrees applied in X, Y, Z order. Relative to `parent`. |
| `Name` | `"Some text"` | Prefer the entity's `name` key; using both on one entity is an error. |

`GlobalTransform` (the computed world transform) is never written in files. Other engine crates
(render, physics, audio) and your game register more components; the generated schema lists them all.

## Game components

A component appears in scene files once it is registered:

```rust
use kyanite::prelude::*;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Hit points of a character.
#[derive(Component, Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Health {
    pub current: f32,
    pub max: f32,
}

// In your game plugin:
app.register_component::<Health>();                  // JSON name "Health" (the type's short name)
app.register_component_as::<Health>("PlayerHealth");  // or an explicit name, if two types clash
```

## Loading, spawning, saving (Rust API)

```rust
use kyanite_scene::{capture_scene, spawn_prefab, spawn_scene, prelude::*};

let scene = SceneFile::load("assets/levels/level_1.scene.json")?;   // parse + structure checks
let spawned = spawn_scene(world, &scene)?;                            // all-or-nothing
let player = spawned.entity("player").unwrap();

let coin = SceneFile::load("assets/prefabs/coin.prefab.json")?;
spawn_prefab(world, &coin, Some(player), "coin_7/")?;                 // ids become "coin_7/<id>"

let saved = capture_scene(world);                                     // every entity with a SceneEntityId
saved.save("assets/levels/level_1.scene.json")?;
```

- `spawn_scene` checks **everything first** (ids, parents, component names and values) and spawns
  nothing if anything is wrong. Each entity gets a `SceneEntityId` (its `id`), `Name`, `ChildOf`.
- `spawn_prefab` prefixes every id with `id_prefix` and makes the prefab's roots children of `parent`.
  Spawning an id that already exists in the world is `KY2005`.
- `capture_scene` saves entities that have a `SceneEntityId`, with their **registered** components
  only, components sorted by name, parents before children.
- The writer is deterministic: 2-space indent, fixed key order, numeric arrays on one line, shortest
  float form (`0.1`, never `0.10000000149011612`). Saving an unchanged scene gives an identical file.

## JSON Schema

`export_scene_schema(&registry)` returns the JSON Schema (draft 2020-12) of scene files for the
components registered in your app: `entities[].components` accepts exactly the registered names,
each validated by its own schema. Write it to `scene.schema.json` and point `"$schema"` at it.

## Errors

Every message gives the file, the position when known (`level.scene.json:12:9`) and the JSON path
(`entities[2] (id "coin_1").components.Transform.position`), plus a fix.

| Code | When |
|---|---|
| `KY0002` | Not valid JSON (syntax, trailing comma, comment, text after the closing brace). |
| `KY2001` | The scene file does not exist. |
| `KY2003` | A key or value does not match the schema: unknown key, wrong type, missing `id`, empty `id`, `format_version` other than 1, bad component value, both `name` and `components.Name`. |
| `KY2004` | A component name is not registered. The fix lists registered names and the closest match. |
| `KY2005` | Two entities share an `id`, or the id already exists in the world when spawning. |
| `KY2006` | `parent` names no entity of the file, parents form a cycle, or a prefab's parent entity is dead. |

Errors in component values (`KY2003`, `KY2004`) are reported when the scene is validated or spawned
(they need the registry): call `scene.validate(&registry)` to check a file without spawning it.
Their messages carry the JSON path but not a line number.

## Rules for AI agents

1. Start every file with `"$schema"` and `"format_version": 1`. Keep the schema file up to date by
   regenerating it after registering new components.
2. Give every entity a short, descriptive, unique `id` (`snake_case`, numbered copies: `coin_1`, `coin_2`).
   Never reference entities by array index: use `parent` with an `id`.
3. Only use component names the schema (or the `KY2004` message) lists. Do not invent keys: unknown
   keys are rejected everywhere.
4. Write vectors as arrays of 3 numbers, angles in degrees, distances in meters, Y up, -Z forward.
5. Explain intent in `note`, not in comments (JSON has none).
6. Put reusable groups in a `*.prefab.json` and spawn them with `spawn_prefab` and a unique `id_prefix`.
7. After an error, read the code and the fix, change only the reported path, and load again.
