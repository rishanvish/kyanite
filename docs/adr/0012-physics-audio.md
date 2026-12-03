# 0012 — Physics and audio playback

- Status: Accepted (2026-12-03) — research: [`docs/research/02`](../research/02-ecs-reflect-physics-audio.md)

## Decision
- Physics: `rapier3d =0.36.1` (`dim3`, `f32`, `std`), stepped in `FixedUpdate`; avian3d rejected (needs
  Bevy's app). Workspace uses **glam 0.33** to match rapier.
- Audio playback: `kira =0.12.6` (cpal backend, ogg/wav/mp3/flac, spatial tracks) on cpal 0.18.2, shared
  with voice. No doppler/HRTF in v1 (roadmap for VR).
Both sit behind Kyanite components (`RigidBody`, `Collider`, `AudioSource`...) so they can be upgraded or
swapped without touching games.
