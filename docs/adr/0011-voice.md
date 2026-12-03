# 0011 — Voice chat stack

- Status: Accepted (2026-12-03) — research and measurements: [`docs/research/04`](../research/04-voice-network.md)

## Decision (all pure Rust)
capture `cpal 0.18.2` → downmix/resample `rubato 5.1.0` (devices may run at 16 kHz mono or 48 kHz stereo)
→ noise suppression `sonora 0.3.0` (NS + high-pass + AGC, 33 µs per 10 ms on the dev PC; `nnnoiseless
0.5.2` optional "strong" mode; DeepFilterNet rejected: ~15 % of a Quest core) → push-to-talk (default) or
VAD `earshot 2.0.0` → codec `opus-rs 0.1.42` behind a `VoiceCodec` trait (C `opus 0.4.0` swappable),
20 ms frames, 24–32 kb/s, in-band FEC + DTX → network (ADR 0010) → in-house adaptive jitter buffer
(40–200 ms, FEC then PLC) → playback, spatialized for proximity voice.
- Input device: listed, chosen **by name** (then id), choice persisted (owner's mic: "Voicemeeter Out B1").
- Denoise is sender-side and can be switched off.
## Consequences / risks
opus-rs is young (fuzz the decoder, run official test vectors in CI). Quest costs are estimates until
measured on device. Android mic permission and Meta's echo cancellation untested.
