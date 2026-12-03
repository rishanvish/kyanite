# Third-party code notices

Kyanite may port code from other open-source projects **only if their license is compatible with
Kyanite's MIT OR Apache-2.0 license** (permissive licenses: MIT, Apache-2.0, BSD-2/3, zlib, ISC,
Unlicense/CC0). Copyleft (GPL, LGPL, AGPL, MPL for copied files) and proprietary or source-available code
(Unreal Engine, Unity, Source/Source 2 SDKs, ...) is never ported.

Every ported or adapted piece of code is listed here **and** carries a header comment in the Rust file:
`// Adapted from <project> (<url>, <license>), <path or commit>.`

| Kyanite file(s) | Origin | License | Notes |
|---|---|---|---|
| `crates/xr/kyanite_xr/src/vulkan/*` (when created) | [bevy_mod_openxr](https://github.com/awtterpip/bevy_oxr) Vulkan setup | MIT OR Apache-2.0 | Ported to wgpu 30 during spike S1; keep this attribution when moving the code into the crate. |
