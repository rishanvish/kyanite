# kyanite_math

Math types for the whole engine (group `foundation`). No internal dependency.

- Re-exports [`glam`](https://docs.rs/glam) (`Vec3`, `Quat`, `Mat4`, ...).
- `src/units/` — `Degrees`, `Radians` (explicit angle units).
- `src/color.rs` — `Color` (linear RGBA, sRGB/hex constructors).
- `src/shapes/` — `Aabb`.

Conventions: right-handed, Y up, -Z forward, meters, seconds.
