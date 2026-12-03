# 0010 — Network stack

- Status: Accepted (2026-12-03) — research: [`docs/research/04`](../research/04-voice-network.md)

## Decision
- `renet 2.0.1` + `renet_netcode 2.0.1` over UDP (encrypted, connect tokens), channels: reliable ordered
  (gameplay messages), unreliable (snapshots), unreliable voice. Server-authoritative model.
- Messages: `postcard 1.2.0` (serde); voice packets use a fixed hand-packed header. (`bincode` is archived.)
- `kyanite_server`: headless dedicated server = `App` + `HeadlessRunner::paced_hz` + network plugin.
- Roadmap for roleplay servers: interest zones, persistence, horizontal split across processes (renet's
  server is single-threaded).
Alternatives rejected: quinn (heavier, stream-oriented), laminar/naia (stale), lightyear (Bevy-bound).
