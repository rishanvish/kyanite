# Example game: `sandbox` (flagship demo)

*[Version française](../fr/examples/sandbox.md)*

Requested by the owner on 2026-12-03: a physics sandbox map with basic functions — running, NPCs,
weapons and props — in the spirit of PC physics-sandbox games. Kyanite's own design, names and
procedural low-poly art; nothing copied from an existing game.

## Gameplay (v1)

| Feature | Controls | Engine features used |
|---|---|---|
| First-person player: walk, **run**, jump, mouse look | WASD, Shift (run), Space, mouse | input actions, kinematic character controller, camera |
| **Spawn props**: crate, barrel, ball, plank, ramp | 1–5 to pick, E to spawn in front | primitives (parts), rigid bodies, colliders |
| **Grab tool**: pick up a prop, hold it in front, throw it | right mouse (hold / release), left mouse while holding = throw | physics raycast, joints or velocity steering, impulses |
| **Remove tool** | X while aiming at a prop | raycast, despawn |
| **Weapon: hitscan blaster** with recoil and impact impulse | left mouse (when not holding), R to reload | raycast, impulses, damage, sound |
| **NPCs**: wander, flee when shot, fall over and stay down at 0 health | — | simple state machine in `FixedUpdate`, character bodies |
| HUD: crosshair, selected tool/prop, ammo | — | minimal in-game UI |
| Reset map | F5 | scene reload |

## Map (`examples/sandbox/assets/sandbox.scene.json`)

Flat ground 100×100 m with a grid color pattern, a few platforms and ramps, a stack of crates, a row of
barrels, a small walled area, spawn point in the middle, directional sun with fog. Built only from parts
(cube, cylinder, sphere, wedge, plane) so it can be edited in Kyanite Studio and written by an AI agent.

## Build order (dependencies)

1. Runtime crates (wave 4: scene, assets, input, window) — in progress.
2. Renderer + low-poly pipeline + primitives (wave 5).
3. Physics with raycasts and impulses, audio playback (wave 6).
4. The `sandbox` example itself (gameplay plugin split into small files: `player/`, `tools/`,
   `weapons/`, `npc/`, `hud/`), plus a headless test that walks the player, spawns props, shoots an NPC
   and checks its state after N deterministic frames, and a headless screenshot.

## Later

Multiplayer sandbox on `kyanite_server`, VR version (hands grab props), Studio "Play" on this map,
more tools (weld, rope, thruster), saving creations as prefabs.
