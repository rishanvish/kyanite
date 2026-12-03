# R4: Voice (VoIP) stack and networking

Date: 2026-12-03. Author: research subagent R4.
Scratch benchmarks are in `E:\kyanite-toolchain\scratch\r4\` (`vbench`, `dfbench`, `cpalenum`, `andcheck`).
Host used for measurements: AMD Ryzen 7 5700X3D (Zen 3, about 4.1 GHz boost), Windows 10, rustc 1.99.1, `--release`.

Legend: **[V]** verified here (how is stated), **[B]** believed (source given), **[?]** unknown.

---

## TL;DR recommendation

| Layer | Pick (exact version) | Pure Rust | Why |
|---|---|---|---|
| Audio I/O | `cpal = "0.18.2"` | yes | WASAPI/CoreAudio/ALSA/PipeWire/AAudio in one crate. Selecting an input by name works on this machine [V]. It cross-compiles to aarch64-android [V]. |
| Codec | `opus-rs = "0.1.42"` (pure-Rust libopus port), hidden behind a `VoiceCodec` trait | yes | Fast: decode about 18 µs per 20 ms frame [V]. It decodes libopus packets and libopus decodes its packets [V]. No cmake/NDK C build. It is a young crate, so the trait lets us fall back to `opus = "0.4.0"` (C). |
| Noise suppression + AGC (+ optional AEC) | `sonora = "0.3.0"` (pure-Rust WebRTC APM port) | yes | Fastest suppressor measured (33 µs per 10 ms) [V]. Adds no lookahead. Has NEON and Android CI [B]. Includes AGC2 and AEC3. |
| Alternative / "strong" denoise | `nnnoiseless = "0.5.2"` (RNNoise) | yes | 48 µs per 10 ms [V]. Its VAD probability comes for free. Use it as an optional "voice isolation" toggle. |
| Do **not** ship | DeepFilterNet (`deep_filter` git) | yes (tract) | 380 µs per 10 ms on desktop [V], so about 15 % of a Quest core. Adds about 20 ms of lookahead. The repo has bit-rotted and only builds with tract pinned to `=0.21.4` [V]. Binary is 24 MB. |
| VAD | Push-to-talk by default. Voice-activation mode uses `earshot = "2.0.0"` | yes | 1 µs per 16 ms frame [V]. Zero dependencies. Accuracy is close to Silero [B: README]. |
| Resampling | `rubato = "5.1.0"` (`Fft`, `FixedSync::Input`) | yes | 44.1→48 kHz costs 3–5 µs per 10 ms [V]. Only needed when the device is not at 48 kHz (for example a 16 kHz headset mic [V]). |
| Jitter buffer | Hand-written (about 300 LOC). Design is below. Keep `neteq = "1.0.4"` as the reference / fallback. | yes | Small and tied to the Opus PLC/FEC path. |
| Transport | `renet = "2.0.1"` + `renet_netcode = "2.0.1"` (UDP, netcode protocol, ChaCha20-Poly1305) | yes | Minimal deps. Unreliable + reliable-ordered + reliable-unordered channels. Built for authoritative servers with connect tokens. Builds for Android [V]. |
| Serialization | `postcard = "1.2.0"` (serde) for gameplay/control messages. Voice frames use a fixed hand-packed header plus the raw Opus payload. | yes | postcard's wire format is stable and documented (1.0 spec). Optionally `bitcode = "0.6.9"` for bulk snapshot deltas later. **Not bincode**: `bincode 3.0.0` is a tombstone whose lib.rs is a `compile_error!` [V]. |

**Quest budget estimate (one big core, scaling ×4, see §3.4):**
- Capture pipeline (sonora NS+AGC, opus-rs encode at complexity 5, 20 ms frames): about 4–5 % of one core.
- Each remote speaker decoded: about 0.4 %. 16 simultaneous speakers is about 6–7 %.

This fits a standalone headset when it runs on a non-render thread.

---

## 1. Audio I/O: cpal

| Item | Value |
|---|---|
| Latest | `cpal 0.18.2`, released 2026-08-16. Apache-2.0. 4.0k stars, 120 open issues, last push 2026-11-28 [V: crates.io/GitHub API]. |
| Backends | WASAPI (+ optional ASIO), CoreAudio, ALSA, PipeWire, PulseAudio, JACK, AAudio (Android), WebAudio/AudioWorklet. |
| Android | Uses AAudio natively through `ndk 0.9` (the Oboe C++ dependency is gone). The 0.17/0.18 changelogs list many AAudio fixes: xrun reporting, `PERFORMANCE_MODE_LOW_LATENCY` with the `realtime` feature, device names with type suffix, and errors forwarded to the error callback [V: CHANGELOG]. `oboe` 0.6.1 (last release 2024-03) is stale and not needed. |
| Android build | [V] A `cdylib` that depends on cpal 0.18.2 (plus the rest of the recommended stack) builds and links for `aarch64-linux-android` (NDK 29, API 29 clang). Not run on a device (none attached). |
| API notes | `DeviceTrait::name()` was removed in 0.18. Use `device.description()?.name()` and `device.id()` (a stable `DeviceId`, for example `wasapi:{0.0.1.00000000}.{GUID}`). `build_input_stream(config: StreamConfig, ...)` takes the config by value. The current git master renames `play`→`start` and merges the callback-info types. Expect a breaking 0.19 [V: CHANGELOG "Unreleased"]. |

### Verified on this machine (`cpalenum`)

Host is WASAPI. 11 inputs were enumerated. Substring matching on `"Voicemeeter Out B1"` selected `Voicemeeter Out B1 (VB-Audio Voicemeeter VAIO)`.

| Property | Value |
|---|---|
| Supported config | Exactly 2 ch, 48000 Hz, buffer 480 frames (10 ms) |
| Formats | U8/I16/I24/I32/F32/F64 |
| Capture test | 95,040 samples in 1 s (stereo F32) |
| Other inputs seen | Lenovo headset mic default = **1 ch, 16 kHz**. Vocaster = **10 ch**, 48 kHz. |

Engine design consequences:
- **Persist the `DeviceId` and the display name.** Match by id first, then by case-insensitive name substring. Fall back to the default device and report an actionable error that lists the available names.
- Always downmix to mono (take channel 0, or average channels, as configured). Resample to 48 kHz with rubato when the rate differs. Never assume 48 kHz or a channel count.
- The cpal callback does no DSP. It pushes into a lock-free SPSC ring (`rtrb`), and a voice thread does the 10 ms processing.

Alternatives considered:
- `oboe` crate: stale, and adds a C++ build.
- Raw `ndk::audio` (AAudio): fine, but this is what cpal already wraps.
- Conclusion: cpal is adequate. **Risk:** cpal has frequent breaking releases. Pin it and wrap it in a small `audio_io` module.

On Quest, the RECORD_AUDIO runtime permission must be requested through JNI before the stream opens. cpal does not do this [B: Android docs].

---

## 2. Codec: Opus

| Crate | Ver / date | Kind | Build cost | Status |
|---|---|---|---|---|
| **`opus-rs`** (restsend) | 0.1.42 / 2026-11-10 | Pure-Rust port of libopus main (after 1.6.1). Encoder+decoder, FEC, DTX, DRED, multistream. BSD-3. | Plain cargo (deps: `libm`, `portable-atomic`, both optional) | 59 stars, active (commits 2026-11-19), 198k recent downloads, 15 reverse deps (including `bevy_voice_chat`). README carries a **"WARN: LLM GENERATED"** badge. It claims bit-exact differential fuzzing against libopus. |
| `opus` (SpaceManiac) | 0.4.0 / 2026-08-23 | Safe bindings over `opusic-sys 0.7.9` (C libopus) | **cmake + bindgen (libclang)** per target | Mature API, 122 stars |
| `audiopus` / `audiopus_sys` | 0.2.0 / 2021-04 | C bindings | cmake / pkg-config | **Stale (2021)**. Avoid. |
| `opus-head-sys` | 0.3.3 / 2026-08 | Vendored libopus, cmake, prebuilt bindings | cmake | 2 stars. See the build bug below. |
| `ropus` | 0.12.18 / 2026-05 | Rust port, fixed-point, bit-exact claim | cargo | 9 stars |
| `mousiki` | 0.2.1 / 2026-03 | Pure-Rust Opus | cargo | tiny usage |
| `unsafe-libopus` | 0.2.0 / 2024-11 | c2rust transpile | cargo | stale |
| `opus-decoder` | 0.1.1 / 2026-03 | decoder only | cargo | decoder only, so unusable for voice |
| `symphonia` | n/a | decode only (and no Opus decoder of its own) | | not applicable |

There is no crate named `opus-native` on crates.io [V].

### Measurements (`vbench`, 48 kHz mono, 20 ms frames, VOIP, 24 kb/s, in-band FEC on, 10 % expected loss; synthetic speech-like signal, 30 s)

| Operation | opus-rs 0.1.42 | libopus via opus-head-sys (see caveat) |
|---|---|---|
| Encode, complexity 10 | 287–335 µs per frame (1.4–1.7 % of a core) | 750–950 µs |
| Encode, complexity 5 | 150–190 µs per frame (0.75–0.95 %) | 390–545 µs |
| Decode | 17–25 µs per frame (about 0.1 %) | 100–180 µs |
| PLC (lost frame) | 19–30 µs per frame | not measured |
| Average packet | 55–56 B | 52–54 B |
| Encoder lookahead | 312 samples (6.5 ms) | n/a |

**Caveat on the C numbers:** `opus-head-sys` built through cmake-rs on MSVC produced `CMAKE_C_FLAGS_RELEASE = "/guard:cf -nologo -MD -Brepro -W0"`, which has **no `/O2`**. So libopus here is effectively unoptimized, and the C column is **not** a fair speed comparison. I could not inject `/O2` with `CFLAGS` in the time available. This is itself evidence of the C-dependency friction the project wants to avoid: every sys crate has its own cmake quirks on MSVC, NDK, and macOS.

The opus-rs README claims parity with SIMD libopus [B]. My numbers are consistent with libopus-class speed: published libopus VOIP figures are tens to a few hundred µs per frame.

**Interoperability [V]:**
- opus-rs encoder → libopus decoder and → opus-rs decoder produce outputs that differ by at most **6e-8**. The decoders are effectively bit-identical.
- libopus encoder → opus-rs decoder also works. Waveform SNR (3.3 dB) is the same for all paths. Low waveform SNR is normal for a perceptual codec at 32 kb/s and is not a quality metric.

**Truthfulness issue [V]:** the README says the crate is `#![forbid(unsafe_code)]`, but 0.1.42 contains `unsafe` in at least 10 source files (`pvq.rs` alone has 71 occurrences, for example `MaybeUninit::assume_init` in `OpusDecoder::new`). Treat the docs with suspicion.

### Decision

Use **opus-rs 0.1.42** behind:

```rust
trait VoiceCodec {
    fn encode(&mut self, pcm: &[f32], out: &mut [u8]) -> Result<usize>;
    fn decode(&mut self, pkt: Option<&[u8]>, fec: bool, out: &mut [f32]) -> Result<usize>;
}
```

- Add a CI test that decodes official RFC 6716 / RFC 8251 test vectors and fuzzes the decoder. The decoder sees untrusted network input, so this is the main safety surface.
- Keep `opus 0.4.0` (C) as a feature-gated fallback. Cross-compile cost of the C path: cmake on every host, libclang for bindgen, and NDK toolchain files for Android.
- Settings: 48 kHz mono, 20 ms frames, `Application::Voip`, 24–32 kb/s VBR, `inband_fec = 1`, `packet_loss_perc` driven by measured loss, DTX on (saves bandwidth during silence), complexity 5 on Quest and 8–10 on desktop.

---

## 3. Noise suppression

### 3.1 Candidates

| Crate | Ver / date | Tech | Deps | Notes |
|---|---|---|---|---|
| **`sonora`** | 0.3.0 / 2026-11-07 (push 2026-12-03) | Pure-Rust port of WebRTC APM M145: NS (Wiener), AGC2 (with RNN VAD), AEC3, HPF | sonora-* crates, `tracing` | BSD-3. 103 stars, 1.6M recent downloads. CI on Android aarch64/armv7 (via cross) and macOS ARM. Hand-written SSE2/AVX2/NEON [B: README]. Validated against the C++ test suite through FFI [B]. |
| **`nnnoiseless`** | 0.5.2 / 2025-12-18 | RNNoise port (GRU) | `easyfft`, `once_cell` | BSD-3. 377 stars. Slow but alive. Needs input scaled to i16 range (f32 × 32767). Fixed 480-sample frames. Returns a VAD probability. |
| `deep_filter` (DeepFilterNet3) | crates.io 0.2.5 (2022, no tract model). Git master 0.5.7-pre. | DNN via `tract` | tract-onnx/core/pulse/hir, ndarray, flate2/tar | Code effectively unmaintained since 2024-10. Git master **fails to compile** with current tract 0.21.x/ndarray 0.16 unless tract is pinned to `=0.21.4` [V]. Model tarball about 8 MB. Test binary 24 MB. |
| `webrtc-audio-processing` | 2.1.0 / 2026-05 | C++ WebRTC APM bindings | C++ build (meson/autotools) | Superseded by sonora for us. |
| Krisp | excluded by brief | | | |

### 3.2 Measurements (`vbench` / `dfbench`, 48 kHz mono, after warm-up)

| Processor | Time per frame | Frame | % of one desktop core | Algorithmic latency |
|---|---|---|---|---|
| sonora NS (Moderate) | **33 µs** | 10 ms | 0.33 % | No lookahead beyond the 10 ms frame [B: WebRTC APM design]. Uses a QMF band split, which adds a few samples. |
| sonora HPF + NS(High) + AGC2 | 32 µs | 10 ms | 0.32 % | same |
| sonora AEC3 + NS (render + capture) | 80 µs | 10 ms | 0.80 % | same, plus delay estimation |
| nnnoiseless 0.5.2 | **48 µs** | 10 ms | 0.48 % | 10 ms frame plus 10 ms overlap-add window, so about 10 ms extra [B: RNNoise design] |
| DeepFilterNet3 (tract 0.21.4) | **380 µs** | 10 ms | 3.8 % | FFT 960, hop 480, lookahead 2 frames, so about 40 ms total (20 ms window + 20 ms lookahead) [V: model params printed]. Init takes 387 ms. |

(Run-to-run variance on this machine is ±15 %.)

### 3.3 Quality

Not measured: the synthetic signal is not suitable for a listening test.
- [B: literature and project READMEs] DeepFilterNet3 > RNNoise > WebRTC NS on non-stationary noise (keyboard, fans, crowds).
- WebRTC NS is a stationary-noise suppressor. It does little against keyboard clicks, but it never "eats" speech and it never adds musical artifacts at Moderate.
- RNNoise handles transient noise better but can gate quiet speech.

**Recommendation:**
- Default: **sonora NS(Moderate) + HPF + AGC2**. It is cheapest, adds no lookahead, and includes AGC, which VR users need badly (mic levels vary wildly).
- Optional user toggle: "Strong noise removal" = nnnoiseless after sonora's HPF.
- AEC3 only matters for speaker playback. Quest has a built-in platform AEC on its mic path [B: Meta docs, unverified], and desktop VR users wear headsets. Ship AEC3 as off by default; it is available for desktop-speaker users.

### 3.4 Quest-class cost estimate (scaling assumption)

Quest 3 (XR2 Gen 2) app cores are Cortex-A78C-class at up to 2.36 GHz (Meta spec). Quest 2 has Cortex-A77-class cores, and the XR2 Gen 2 CPU is about 33 % faster than Quest 2 (UploadVR). Developers reportedly get about 3 cores [B: forum, unofficial].

**Assumption:** one Quest 3 big core is **about 4× slower** than one 5700X3D core for this DSP. Reasons: about 1.75× clock ratio, lower IPC, and 128-bit NEON versus 256-bit AVX2. Use **about 5×** for Quest 2. This is not measured on device (none attached).

Estimated Quest 3 cost, ×4:

| Stage | Desktop | Quest 3 (est.) | % of one Quest core |
|---|---|---|---|
| sonora NS + AGC2 | 32 µs / 10 ms | ~130 µs | ~1.3 % |
| nnnoiseless | 48 µs / 10 ms | ~190 µs | ~1.9 % |
| DeepFilterNet3 | 380 µs / 10 ms | ~1.5 ms | **~15 %**, rejected for Quest |
| opus-rs encode c5 | 160 µs / 20 ms | ~640 µs | ~3.2 % |
| opus-rs decode, per speaker | 20 µs / 20 ms | ~80 µs | ~0.4 % |
| earshot VAD | 1 µs / 16 ms | ~4 µs | ~0.03 % |

Total for "talking + hearing 16 people" is about 11 % of one core. Spatialization (HRTF or simple panning) is a separate budget; owned by another report.

---

## 4. VAD / push-to-talk

| Option | Ver | Cost [V] | Notes |
|---|---|---|---|
| **`earshot`** | 2.0.0 / 2026-11-28 | 1.03 µs per 16 ms frame | Pure Rust, zero deps, MIT/Apache. 16 kHz, 256-sample frames: we must decimate 48→16 kHz, which is cheap. Claims AUROC 0.93–0.94 versus Silero 0.94–0.95 [B: README]. Flagged 1498/1875 frames as voice on the synthetic signal. |
| nnnoiseless VAD probability | 0.5.2 | free when RNNoise is on | Only if RNNoise is already running. |
| sonora AGC2 internal RNN VAD | 0.3.0 | inside AGC2 | Not exposed as a clean public gate [?]. |
| `webrtc-vad` | 0.4.0 / **2019** | C | Stale, inaccurate. Reject. |
| `voice_activity_detector` | 0.2.1 / 2025-08 | heavy | Silero via `ort =2.0.0-rc.10` (ONNX Runtime native lib, which is a pain on Android). Reject. |
| Energy gate | hand-written | ~0 | Use only as a fallback or pre-gate. |

**Design:**
- Modes: `PushToTalk` (default; VR controller button), `VoiceActivation { threshold }`, `AlwaysOn`. Keep this an explicit enum in the API.
- VoiceActivation adds about 200 ms hangover and about 1-frame pre-roll (keep the last 20 ms encoded frame to avoid clipped onsets).
- When not transmitting, send nothing. Opus DTX also covers short gaps.

---

## 5. Jitter buffer

Existing crates:
- `neteq 1.0.4` (2026-11-30, from videocall-rs): a Rust port of WebRTC NetEq with adaptive delay plus time-stretch (accelerate/expand). 107k recent downloads. Its own deps are light (log, serde, thiserror, web-time). Opus is wired in only through an optional `ropus` feature. It is the best "buy" option if the hand-written one proves insufficient.
- Others found (`embedded-rtp`, `vector-calls`, `mumcord-codec`) are tiny or young.

**Recommendation:** a hand-written per-speaker buffer (about 300 LOC, unit-testable with simulated loss and jitter traces):

1. Packet: `u16 seq` (wraps), `u32 sample_ts` or implied 20 ms steps, plus the Opus payload. The speaker id comes from the channel or envelope.
2. Ring of 16–32 slots indexed by `seq`. Drop duplicates and packets that are too late.
3. **Adaptive target delay:** keep an EWMA of inter-arrival jitter (RFC 3550 style), or better, a 95th-percentile of arrival-delay deviations over the last about 2 s.
   - `target = clamp(p95 + 1 frame, 40 ms, 200 ms)`.
   - Start at 60 ms.
4. Playout runs once every 20 ms on the mixer clock:
   - If the packet for `next_seq` is present, decode it.
   - Else, if packet `next_seq+1` is present and has LBRR (`packet::has_lbrr`), decode it with `decode_fec` to recover the lost frame (**Opus in-band FEC**).
   - Else, call decode with no packet, which is **Opus PLC**.
   - After 5 consecutive PLC frames (100 ms), fade to silence and mark the speaker "not talking".
5. **Drift / adaptation without time-stretch:** when the buffer stays more than 1 frame above target for about 1 s, drop one frame, but only at a silence/DTX boundary. When it underruns, the PLC frame naturally adds delay. Optional later: ±2 % resampling via `rubato::Async` for smooth adaptation.
6. Reset on speaker restart (seq jump > 1000 or a talk-spurt flag).
7. Metrics per speaker go to the debug overlay: loss %, late %, current target ms, FEC recoveries. These are also fed back to the sender's `packet_loss_perc` through a periodic reliable report.

Expected mouth-to-ear latency:

| Component | Latency |
|---|---|
| Capture buffer | 10 ms |
| NS (sonora) | ~0 ms |
| Opus frame + lookahead | 20 + 6.5 ms |
| Network | RTT/2 |
| Jitter buffer | 40–60 ms |
| Output buffer | 10–20 ms |
| **Total** | **about 90–120 ms + RTT/2**, which is good for VoIP |

---

## 6. Resampling: rubato

| Item | Value |
|---|---|
| Latest | `rubato 5.1.0` (2026-11-12). MIT/Apache. 378 stars. Active. |
| API | Version 5 uses `audioadapter` buffers (`audioadapter_buffers::direct::InterleavedSlice`) and `process_into_buffer` (real-time safe, no allocation). `Fft::new` no longer takes `sub_chunks`. |
| Synchronous resampler | `Fft::<f32>::new(rate_in, rate_out, chunk, ch, FixedSync::Input)`, for fixed device-rate → 48 k. |
| Asynchronous resampler | `Async::new_poly` / `new_sinc`, for drift correction. |
| Measured [V] | `Fft` 44.1→48 kHz mono, 441-frame chunks: **2.7–4.9 µs per 10 ms**. `output_delay()` = 240 frames (5 ms). |
| Use | Device rate ≠ 48 kHz (for example the 16 kHz headset mic seen here), 48→16 kHz for earshot (a simple /3 decimator after a low-pass is also fine), and optional jitter-buffer drift. |

---

## 7. Networking

### 7.1 Comparison

| Crate | Ver / date | Android | Unreliable + reliable-ordered | Deps weight | Maintenance | Authoritative / scale | Encryption | NAT / web |
|---|---|---|---|---|---|---|---|---|
| **`renet` + `renet_netcode`** | 2.0.1 / 2026-10-30 | builds [V] | Yes: `ReliableOrdered`, `ReliableUnordered`, `Unreliable` channels, fragmentation, per-channel memory caps | **Tiny**: `bytes`, `log`, `octets`; netcode adds `chacha20poly1305` | 967 stars. Steady releases. 2.0 removed the bevy dependency entirely. | Designed for client/server. Netcode **connect tokens** (issued by a separate auth/matchmaker service) fit dedicated servers. Single-threaded, sans-IO core: you drive `update` + `send_packets`. | ChaCha20-Poly1305 per packet (netcode 1.02) | Client→server UDP, so no punch-through needed for dedicated servers. `renet_steam` 4.0 provides Steam relay later. |
| `renet2` / `renetcode2` | 1.0.1 / 2026-11-15 | likely | same channels | light core. Setup crate pulls quinn/wtransport/tokio optionally. | 64 stars, single maintainer, 7.5k downloads | same model | optional | Adds WebTransport/WebSocket (browser clients) and multiple transports per server. |
| `quinn` (QUIC) | 0.11.12 / 2026-09-14 (proto 0.11.19) | yes, via quinn-udp [B]. Builds [V] with `rustls-ring`. | Reliable streams plus RFC 9221 unreliable datagrams (`send_datagram`) | **Heavy**: tokio, rustls, ring/aws-lc-rs (C/asm), tracing | Very active (5.4k stars, 176M downloads) | Per-connection TLS 1.3 and congestion control. Stream head-of-line blocking is per stream only. Higher per-client CPU and memory. Datagrams are subject to congestion control and can be dropped or delayed when the window is full. Async-only API. | TLS 1.3 (needs certs/pinning) | Connection migration. No P2P. |
| `naia` | 0.25.0 / 2026-05-12 | probably | Yes, plus entity replication and rooms | medium | 1.2k stars, low downloads (1.3k recent) | Server-authoritative replication (Tribes model). A full framework that imposes its own `Protocol`/replication model. | (DTLS via WebRTC on web) | WebRTC for browsers |
| `lightyear` | 0.31.0 / 2026-10-21 | ? | Yes | **Hard-depends on `bevy_app`/`bevy_ecs` 0.20** [V: crates.io deps] | active | Good features (prediction/interpolation), but Bevy-tied | | Excluded: we are not Bevy. |
| `laminar` | 0.5.0 / **2021-05-06** | | yes | light | **Dead** (last push 2023) | | none | Reject. |
| `matchbox_socket` | 0.15.0 / 2026-10-29 | via `webrtc 0.21` | WebRTC data channels (reliable/unreliable) | **Very heavy** (webrtc-rs, tungstenite, signaling server) | active | P2P mesh. Wrong model for an authoritative server. | DTLS | ICE/STUN/TURN. Only useful for browser P2P. |
| Raw UDP + own reliability | n/a | yes | we write it | none | us | full control | we write it | |

### 7.2 Recommendation: `renet 2.0.1` + `renet_netcode 2.0.1` over UDP

Why:
- Dependency weight matches priority 1 (compile time).
- Sans-IO core matches priority 2 (deterministic, testable with an in-memory transport).
- Channel types map cleanly onto our needs.
- Netcode's token model is exactly what a dedicated roleplay server with an auth backend needs.
- It builds for Android with no C code.

Channel layout (explicit, single-way, defined in one `NetChannels` table):

| Id | Kind | Use |
|---|---|---|
| 0 | ReliableOrdered | Gameplay commands, RPC, chat, join/leave, entity spawn/despawn |
| 1 | Unreliable | State snapshots / deltas (sequence-numbered, newest wins) |
| 2 | Unreliable | **Voice** (small packets, 50 pps per speaker) |
| 3 | ReliableUnordered | Bulk / asset chunks (or move assets to HTTP(S) later) |

Voice-specific notes:
- renet batches messages until `send_packets()`, so **voice latency is bounded by the send cadence**. Call `send_packets` at least every 20 ms on clients, ideally right after each encoded frame.
- The server **filters voice by proximity** (server-authoritative positions) and forwards Opus payloads without decoding them (an SFU-style relay). Decoding happens on clients only, so server CPU stays O(packets).
- Bandwidth per listener is about N_audible × (56 B Opus + about 30–40 B headers) × 50 pps, so roughly 38 kb/s per audible speaker. Cap audible speakers (for example the 8–16 nearest) server-side.
- Scaling path:
  - One renet server per shard/instance.
  - The renet server is single-threaded. Shard by world region or instance, or move voice relay to a separate process (also renet) later.
  - Steam Datagram Relay via `renet_steam` for DDoS protection and NAT-less hosting when publishing on Steam.

When to reconsider:
- If browser clients become a goal, move to `renet2` (same API family, adds WebTransport/WebSocket).
- If we need large reliable streams, multiplexing, and TLS identity (for example an asset CDN-like download), add `quinn` for that side channel only. Do not use it for the realtime path.

### 7.3 Serialization

| Crate | Ver / date | Verdict |
|---|---|---|
| **`postcard`** | 1.2.0 / 2026-11-29 | **Pick** for control and gameplay messages. serde, varint, compact. **Stable documented wire format** (postcard 1.0 spec), which suits protocol versioning and AI-readable schemas. no_std capable, light deps (`cobs`, `serde`). |
| `bitcode` | 0.6.9 / 2025-12-18 | Smallest output and very fast (bit-packing). Its own derive or serde. Format not guaranteed stable across versions. Last commit 2026-06. Candidate later for bulk snapshot deltas only, behind the same `Codec` trait. |
| `bincode` | **3.0.0 is a tombstone** | Its `lib.rs` is `compile_error!("https://xkcd.com/2347/")`. The repo is archived and the project is unmaintained after a harassment incident [V: compiled it, read the README]. 2.0.1 (2025-03) still works but is a dead end. **Do not use.** The README suggests `wincode` (0.6.3, Anza) as a drop-in. |
| `rkyv` | 0.8.18 | Zero-copy. Overkill for small messages, with an unsafe-heavy validation story. Not needed. |

**Voice packet wire format** (no serde, fixed layout):

```
[u8 kind=VOICE][u16 seq][u8 flags: talk_start|fec|dtx][u8 frame_ms/4][payload]
```

The server rewrites the client header into `[speaker_id: u16]` before forwarding.

---

## 8. Proposed crate set (Cargo.toml excerpt)

```toml
cpal = "0.18.2"
rtrb = "0.3"            # SPSC ring between audio callback and voice thread (version not re-verified)
sonora = "0.3.0"
nnnoiseless = { version = "0.5.2", default-features = false }
earshot = "2.0.0"
opus-rs = "0.1.42"
rubato = "5.1.0"
renet = "2.0.1"
renet_netcode = "2.0.1"
postcard = { version = "1.2.0", features = ["use-std"] }
serde = { version = "1", features = ["derive"] }
```

The whole set (plus quinn, bitcode, bincode 2.0.1) built and linked as an aarch64-android cdylib with NDK 29 [V]. The resulting `.so` is 1.1 MB (unused code stripped). Everything is pure Rust except `ring`, which only comes in if quinn is added.

---

## 9. Risks and open questions

1. **opus-rs maturity (main risk).** It is about 9 months old, LLM-generated, and its README overstates "no unsafe". Mitigations:
   - Trait boundary.
   - Fuzz the decoder (untrusted input).
   - Run conformance vectors in CI.
   - Keep the C `opus` fallback feature.
   - Pin the exact version (`=0.1.42`) and review diffs on upgrade.
2. **Not measured on Quest.** All ARM numbers are the ×4 / ×5 estimate. First on-device task: run `vbench` as an Android binary via adb (the binary already cross-compiles) to replace the estimates.
3. **sonora** is young (0.3, created 2026). It is well-validated against C++ [B], but its API may churn. Keep it behind an `AudioProcessor` trait.
4. **cpal breaking changes** are frequent (0.19 pending: `play`→`start`, callback-info types merged). AAudio input on Quest specifically is untested here [?]. Quest mic permission and the Meta platform AEC behaviour need on-device checks [?].
5. **renet single-thread scaling**: fine for tens to low hundreds of players per process. Large RP servers need sharding or a separate voice relay. Netcode connect tokens require us to build a small auth/token service.
6. **libopus C build on MSVC via cmake-rs produced an unoptimized library** (no `/O2` in the flags). If the C fallback is ever used, add an explicit `CMAKE_C_FLAGS_RELEASE` override and verify it.
7. DeepFilterNet is excluded for now (CPU, latency, bit-rot). Revisit only for a desktop-only "studio" toggle, and only if upstream revives.

## Sources

- crates.io API (versions, dependencies, dates) and the GitHub API (stars, pushes) for every crate listed, queried 2026-12-03.
- cpal CHANGELOG: https://github.com/RustAudio/cpal/blob/master/CHANGELOG.md
- opus-rs: https://github.com/restsend/opus-rs
- sonora: https://github.com/dignifiedquire/sonora
- earshot: https://github.com/pykeio/earshot
- DeepFilterNet: https://github.com/Rikorose/DeepFilterNet
- renet: https://github.com/lucaspoffo/renet
- renet2: https://github.com/UkoeHB/renet2
- naia: https://github.com/naia-lib/naia
- bincode tombstone: crates.io `bincode 3.0.0` README; repo archived https://github.com/bincode-org/bincode
- XR2 Gen 2 CPU:
  - https://www.cpu-monkey.com/en/cpu-qualcomm_snapdragon_xr2_gen_2
  - https://uploadvr.com/snapdragon-xr2-gen-2
  - https://mixed-news.com/en/snapdragon-xr2-gen-2-specs/
