# R3: VR through OpenXR on PC and Meta Quest (Android), rendered with wgpu

Research date: 2026-12-03. Author: research subagent R3.
Labels used in this report:
- **[V]**: verified on this machine, from crates.io/GitHub API output, or by reading the source.
- **[D]**: taken from official documentation, with the page date given.
- **[B]**: believed from secondary sources or memory. Not verified.

Throwaway code is in `E:\kyanite-toolchain\scratch\r3\`:
- `xr_probe`: lists the extensions the SteamVR runtime offers and tries to create an instance.
- `xr_wgpu_check`: type-checks the full OpenXR → wgpu 30 interop path.
- `quest_min`: a minimal NativeActivity APK plus `build-apk.sh`.

---

## 1. Crate landscape (checked on crates.io and GitHub, 2026-12-03) [V]

| Crate | Latest stable | Released | License | Notes |
|---|---|---|---|---|
| `openxr` (Ralith/openxrs) | **0.22.0** | 2026-09-17 | MIT/Apache-2.0 | `openxr-sys` 0.14.0. Repo was pushed 2026-12-03 with 21 open issues, so it is active. Features: `default=["loaded"]`, `loaded` (libloading), `linked`, `static` (= `sys/static` + `linked`, builds the Khronos loader with **CMake**), `mint`. Edition 2024. |
| `wgpu` / `wgpu-hal` | **30.0.2** | 2026-11-12 | MIT/Apache-2.0 | wgpu-hal 30 still uses **ash ^0.38** and raw-window-handle 0.6. |
| `ash` | 0.38.0+1.3.281 | 2024-04-01 | MIT/Apache-2.0 | Must be the same major version as wgpu-hal's (0.38). |
| `android-activity` | **0.6.1** | 2026-03-24 | MIT/Apache-2.0 | Features `native-activity` and `game-activity`. Depends on ndk 0.9, jni 0.22. |
| `bevy_mod_openxr` (bevy_oxr) | 0.6.0 | 2026-06-20 | MIT/Apache-2.0 | Pinned to **wgpu 29**, openxr 0.21.1, `android-activity =0.6.0`, bevy 0.19. The repo was last pushed 2026-06-20, so it trails wgpu 30. |
| `winit` | 0.30.13 stable (0.31.0-beta.4) | 2026-10-24 | Apache-2.0 | Not needed on Quest (see §3). |
| `cargo-apk` | 0.10.0 on crates.io (2023-11-30) | git main active 2026-11 | MIT/Apache-2.0 | Git main has 16 KiB alignment and target SDK 36. The crates.io release is stale. |
| `xbuild` (`x`) | 0.2.0 (2022) | repo describes itself as "(unmaintained)" | | **Rejected.** |
| `cargo-ndk` | 4.1.2 | 2025-08-09 | Apache/MIT | 995 stars, active. Bevy's documented path (with Gradle). |
| `cargo-quad-apk` | 0.1.4 | 2022-07-04 | MIT | Dead. **Rejected.** |

Other XR projects in Rust and what they use [V]:
- **StardustXR/server** uses bevy and bevy_mod_openxr from a git fork, plus a **forked wgpu** (`Schmarni-Dev/wgpu` branch `even_worse_explicit_sync`). Lesson: serious XR on wgpu still sometimes needs wgpu patches.
- **wayvr** (formerly wlx-overlay-s) uses `openxr 0.21.1` with `linked`. I did not check its renderer; I believe it is Vulkano, not wgpu [B].
- **openxrs** ships a raw `ash` Vulkan example (`examples/vulkan.rs`, with a `vulkan-android` cdylib example). It contains no wgpu code.

The reference implementation for wgpu ↔ OpenXR is **bevy_mod_openxr `crates/bevy_openxr/src/openxr/graphics/vulkan.rs`** (854 lines, wgpu 29). I read it and ported the core of it to wgpu 30 (§2).

### Android loader for OpenXR
- `openxr` 0.22 added an explicit `openxr::AndroidPlatformInfo::new(java_vm, activity)` [V, from source]. It is passed to `Entry::load(&platform)` or `Entry::linked(&platform)` (which call `xrInitializeLoaderKHR` / `XR_KHR_loader_init_android`) and to `entry.create_instance(.., &platform)` (which chains `XrInstanceCreateInfoAndroidKHR`). On desktop, pass `&()`.
  - This removes the hidden `ndk-context` global that broke bevy_oxr with android-activity 0.6.1 (bevy_oxr's Cargo.toml comment explains its `=0.6.0` pin).
  - With android-activity, get the pointers from `app.vm_as_ptr()` and `app.activity_as_ptr()` [V, compiled for aarch64-linux-android].
- **Meta supports the standard Khronos Android loader.** No Meta-proprietary loader is needed. Meta's older page states a minimum of loader 1.0.34 and OS v62 [D, secondary].
- The latest Khronos release is **1.1.65** (2026-10-16). It ships the asset `openxr_loader_for_android-1.1.65.aar` [V via GitHub API]. Inside the AAR, the library is at `prefab/modules/openxr_loader/libs/android.arm64-v8a/libopenxr_loader.so`; bevy_oxr's `build.rs` extracts it from that path.
- We must **bundle `libopenxr_loader.so`** in `lib/arm64-v8a/`. Horizon OS does not provide it to apps. The runtime itself is found through the broker.
- Recommendation: vendor the `.so` once into the repo or toolchain cache (Apache-2.0 OR MIT) with a pinned checksum, instead of downloading it in `build.rs` as bevy_oxr does. Downloading in `build.rs` makes the build need the network and adds supply-chain risk.
- The loader's own `AndroidManifest.xml.in` [V, KhronosGroup/OpenXR-SDK-Source] contributes two things. Without Gradle there is no manifest merge, so **we must copy both into our manifest by hand**:
  - permissions `org.khronos.openxr.permission.OPENXR` and `OPENXR_SYSTEM`
  - a `<queries>` block: provider `org.khronos.openxr.runtime_broker;org.khronos.openxr.system_runtime_broker`, plus intents `org.khronos.openxr.OpenXRRuntimeService` and `OpenXRApiLayerService`

### PC loader
- **Verified on this machine:**
  - The active runtime is `HKLM\SOFTWARE\Khronos\OpenXR\1\ActiveRuntime = ...\SteamVR\steamxr_win64.json`.
  - SteamVR has its own copy of `openxr_loader.dll` in `SteamVR\bin\win64\`, not on PATH. A game must ship its own copy.
- **Pitfall:** the `static` feature (used by bevy_oxr on Windows) needs **CMake**, and CMake is *not installed* on this host [V].
- Two options:
  - (a) Use `loaded` and ship `openxr_loader.dll` from the Khronos `openxr_loader_windows-<ver>.zip` next to the exe. Recommended: no C toolchain dependency.
  - (b) Install CMake and use `static`.

---

## 2. wgpu ↔ OpenXR interop

### Route: XR_KHR_vulkan_enable2, with OpenXR creating the Vulkan objects
Compiled against **wgpu 30.0.2 + wgpu-hal 30.0.2 + ash 0.38 + openxr 0.22.0**, for both `x86_64-pc-windows-msvc` and `aarch64-linux-android`. The code is in `scratch/r3/xr_wgpu_check/src/main.rs` [V].

1. `xr_instance.graphics_requirements::<openxr::Vulkan>(system)`. Check the Vulkan version range. bevy targets Vulkan **1.1 on Android and 1.2 on desktop**.
2. Load Vulkan with `ash::Entry::load()`.
3. Get the instance extensions from `<wgpu_hal::api::Vulkan as Api>::Instance::desired_extensions(&entry, api_ver, flags)`.
4. Create the instance with `xr_instance.create_vulkan_instance(system, get_instance_proc_addr, &VkInstanceCreateInfo)`. The runtime injects the extensions it needs.
5. `xr_instance.vulkan_graphics_device(system, vk_instance)` returns the VkPhysicalDevice. **The runtime picks the GPU.** It must be the one attached to the HMD.
6. Wrap the instance: `wgpu_hal::vulkan::Instance::from_raw(entry, ash_instance, api_version, android_sdk_version, None, exts, flags, MemoryBudgetThresholds::default(), has_nv_optimus, None)` (10 arguments in wgpu-hal 30).
7. Expose the adapter: `hal_instance.expose_adapter(phys)`, which returns `ExposedAdapter`.
8. Build the device create info from `adapter.required_device_extensions(features)`, plus `VK_KHR_swapchain` and others, and `adapter.physical_device_features(&exts, features).add_to_device_create(..)`.
9. Create the device with `xr_instance.create_vulkan_device(system, gipa, phys, &VkDeviceCreateInfo)`.
10. Open it in wgpu-hal: `adapter.device_from_raw(ash_device, None, &exts, features, &limits, &MemoryHints::Performance, family_index, queue_index)`.
11. Lift the objects into wgpu:
    - `wgpu::Instance::from_hal::<Vulkan>(hal_inst)`
    - `instance.create_adapter_from_hal(exposed)`
    - `adapter.create_device_from_hal(open_device, &DeviceDescriptor{..})`
12. Create the session with `openxr::vulkan::SessionCreateInfo { instance, physical_device, device, queue_family_index, queue_index }`, passed to `xr_instance.create_session::<Vulkan>(..)`.
13. For each swapchain image, call `device.as_hal::<Vulkan>()` and then `texture_from_raw(vk::Image, &hal_desc, None, TextureMemory::External)`. Then `device.create_texture_from_hal::<Vulkan>(hal_tex, &desc, initial_state)`.
    - **Breaking change in wgpu 30:** the third argument `initial_state: wgt::TextureUses` is new. bevy_oxr (wgpu 29) does not pass it.
    - Use `TextureUses::UNINITIALIZED` when every frame starts with a clear.

Points the engine must handle:
- **Image layout contract.** XR_KHR_vulkan_enable requires a color swapchain image to be back in `COLOR_ATTACHMENT_OPTIMAL` when it is released. wgpu tracks layouts itself. If a frame does a copy or sample from the swapchain texture, wgpu may leave it in another layout.
  - Rule: only ever render to swapchain textures, never copy or sample them. Optionally, end with a no-op render pass. **Risk: medium.**
- **Queue sharing.** wgpu owns the VkQueue, and OpenXR's `xrEndFrame` also submits on that queue on some runtimes. wgpu-hal's queue is internally synchronised, but external submissions are not. In practice bevy_oxr works.
  - StardustXR still needed an explicit-sync patch on Linux/Monado. **Risk: medium.**
- **Thread and ownership.** With `drop_callback: None`, wgpu-hal takes ownership of the VkDevice and VkInstance. The `openxr::Session` must be dropped **before** the wgpu device.

### On Windows / SteamVR: is Vulkan the only route?
Probe run on this host, SteamVR runtime [V, `xr_probe`]:
`khr_vulkan_enable2=true khr_vulkan_enable=true khr_d3d11_enable=true khr_d3d12_enable=true khr_opengl_enable=true fb_display_refresh_rate=true fb_foveation=false khr_composition_layer_depth=true ext_hand_tracking=true fb_passthrough=false khr_visibility_mask=true`.

- **Vulkan via enable2 works on SteamVR.** It is the only path that is identical on PC and Quest, and Quest supports only Vulkan and GLES. wgpu has no D3D11 backend, so D3D11 is out.
- **D3D12** is possible: bevy_oxr has a `d3d12` feature using `XR_KHR_D3D12_enable`. It would be a second code path to maintain.
- I believe SteamVR on Windows composites through D3D11 internally, and Vulkan apps incur a copy or interop [B]. The cost is small for low-poly games.
- **Recommendation: Vulkan only, on both platforms.** Wire D3D12 only if an AMD or NVIDIA driver issue forces it.
- The Meta XR Simulator supports Vulkan, D3D11 and D3D12 on Windows [D, see §3]. Meta Horizon Link also supports Vulkan [B].

No-headset behaviour [V]: with no HMD and SteamVR not running, `xrCreateInstance` fails at once (about 1 s) with **`ERROR_RUNTIME_FAILURE`**. It does *not* get as far as returning `FORM_FACTOR_UNAVAILABLE` from `xrGetSystem`. The fallback logic must treat any error from `Entry::load`, `create_instance` or `system()` as "no XR available".

### Rendering limits and features

| Topic | Status with wgpu 30 | Confidence |
|---|---|---|
| **Multiview (single-pass stereo)** | Supported. `Features::MULTIVIEW`, `RenderPipelineDescriptor::multiview_mask: Option<NonZeroU32>` and `RenderPassDescriptor::multiview_mask` (use `0b11` for 2 eyes) [V docs.rs]. Make the swapchain a 2-layer array (`array_size: 2`), and wrap it with `depth_or_array_layers: 2` and a `D2Array` view. Quest Vulkan supports `VK_KHR_multiview` [B]. Without the feature, fall back to two passes, one per layer. | High |
| **MSAA** | Not the swapchain itself. Render into a wgpu-owned MSAA texture (4× is typical on Quest) and resolve into the swapchain layer. wgpu supports multiview+MSAA resolve [B]. Quest tiled GPUs resolve cheaply on-tile only through `VK_EXT_multisampled_render_to_single_sampled`, which wgpu does not expose [B]. Expect some extra bandwidth; 2× or 4× is still fine for low-poly. | Medium |
| **Fixed foveated rendering** (`XR_FB_foveation`, `XR_FB_foveation_vulkan`) | Not available through wgpu. Vulkan FFR needs a fragment-density-map attachment (`VK_EXT_fragment_density_map`) in the render pass, and wgpu does not expose it. It would need a wgpu fork or raw-Vulkan passes [D Meta FFR page + B]. SteamVR does not expose `fb_foveation` [V]. **Document it as unsupported for v1.** | Medium-high |
| **Refresh rate** (`XR_FB_display_refresh_rate`) | Pure OpenXR: `session.enumerate_display_refresh_rates()` and `request_display_refresh_rate(hz)`. No renderer involvement. SteamVR also exposes it [V]. | High |
| Depth submission (`XR_KHR_composition_layer_depth`) | Available on SteamVR [V]. Needs a depth swapchain wrapped the same way. Helps reprojection. Do it later. | High |
| Visibility mask (`XR_KHR_visibility_mask`) | Available [V]. Cheap win: stencil out unseen pixels. | High |

---

## 3. Frame loop design

The OpenXR loop is driven by the runtime. Each frame:
1. `poll_event` to drive session state: READY → `begin`, STOPPING → `end`, EXITING/LOSS_PENDING → quit.
2. `frame_waiter.wait()`, which blocks to pace the frame and returns `predicted_display_time`.
3. `frame_stream.begin()`.
4. `locate_views(predicted_display_time)`.
5. For each swapchain: `acquire_image`, then `wait_image`.
6. Render.
7. `release_image`.
8. `frame_stream.end(time, blend, &[projection layer])`.

When the session is not in a renderable state, the app must still keep the event loop alive and must *not* call `wait_frame`.

Recommended engine structure:
- Present the platform as one trait or enum: `enum FrameDriver { Window(winit), Xr(XrSession), Headless }`.
- The simulation tick (fixed-step game logic) is independent. Each "present" step asks the driver for `FrameTiming { predicted_display_time, views: [View; N] }`.
- **Desktop window mode:**
  - winit 0.30 `ApplicationHandler`.
  - Ticks in `about_to_wait` / `RedrawRequested`.
  - Present through `wgpu::Surface`, with `PresentMode::Fifo` doing the pacing.
- **PC VR mode:**
  - Keep a winit window open as a *mirror* (a desktop spectator view) plus the input/event pump.
  - XR pacing comes from `wait_frame`, so run winit with `ControlFlow::Poll`. Each iteration does XR `poll_event`, then `wait_frame`, then render to the XR swapchain, then optionally blit one eye into the window surface with `Mailbox`/`Immediate` so it never blocks on vsync.
  - Alternative: run the XR loop on a dedicated render thread, with winit on the main thread.
  - Keep it single-threaded for v1. That is simpler and more reliable.
- **Quest mode:**
  - No winit. The loop is `android_activity::AndroidApp::poll_events(timeout)`.
    - Use timeout 0 while the XR session is running, and block while it is paused.
    - Handle `MainEvent::Resume`/`Pause`/`Destroy`.
  - Each iteration then does the XR steps as above.
  - Pass `vm_as_ptr()` and `activity_as_ptr()` to `AndroidPlatformInfo`.
  - On Quest you do not need an `ANativeWindow` / `wgpu::Surface` at all; the compositor owns the display.
- **Fallback when XR is unavailable:**
  - If loader, instance or system creation fails, fall back to window mode.
  - Use the same views abstraction with a "simulated headset": a mouse/WASD-driven head pose and two eye views offset by IPD (default 63 mm), rendered side by side or mono into the window.
  - This keeps game code that reads head and hand poses testable without hardware.
  - For real runtime testing without a headset, use the **Meta XR Simulator**:
    - A standalone OpenXR runtime for Windows. Version 207.1 is current; 207.x added **AMD GPU support**, which matters for this host's RX 7700 XT.
    - It supports Vulkan, D3D11 and D3D12, but not GL.
    - Activating it deactivates other runtimes (SteamVR, Link).
    - [D developers.meta.com xrsim pages, updated 2026-09]
- Errors must be explicit: e.g. `XrError::RuntimeUnavailable { runtime_json, xr_result }` naming the active runtime path from the registry. This fits the "AI-first, actionable errors" goal.

---

## 4. Meta requirements for native OpenXR apps

Sources:
- [D] https://developers.meta.com/horizon/resources/publish-mobile-manifest/ (last_updated 2026-11-30)
- [D] https://developers.meta.com/horizon/documentation/native/android/mobile-native-manifest/ (2026-11-30)
- [D] https://developers.meta.com/horizon/documentation/native/min-os-versions/ (2026-11-28)

| Item | Requirement |
|---|---|
| minSdkVersion | Recommended **32**, accepted 29–34. 32 "runs on every supported Meta Quest device". |
| targetSdkVersion | **34** for immersive (non-2D) apps. Horizon OS has been Android 14 (API 34) since v76 (Apr 2025); before that it was Android 12 (API 32). Apps created before 2027-01-15 may keep their current target. |
| compileSdkVersion | Recommended 34, and must be ≥ target. We link against `platforms/android-34/android.jar`. |
| `installLocation` | `auto` |
| `uses-feature android.hardware.vr.headtracking` | `required="true" android:version="1"` for VR apps. |
| Launch intent-filter | `android.intent.action.MAIN`, plus category **`com.oculus.intent.category.VR`** (required for OpenXR immersive apps), plus `android.intent.category.LAUNCHER`. Khronos also adds `org.khronos.openxr.intent.category.IMMERSIVE_HMD`, which is harmless and cross-vendor. |
| Activity | `screenOrientation="landscape"`, theme `@android:style/Theme.Black.NoTitleBar.Fullscreen`, `configChanges="density|keyboard|keyboardHidden|navigation|orientation|screenLayout|screenSize|uiMode"`, `launchMode="singleTask"`, `resizeableActivity="false"`, **`excludeFromRecents="true"`** (store), no `noHistory`. |
| `com.oculus.supportedDevices` (in application) | `quest2|questpro|quest3|quest3s` (Meta's list also has `vrglasses`). Unlisted devices run in compatibility mode. Quest 1 is no longer an identifier. |
| Store builds | `android:debuggable` false or unset. **APK signature v2** is needed (the doc ties headtracking to v2 signing). Unique label. |
| ABI | arm64-v8a only. Quest is 64-bit; all current Meta tooling builds arm64 only [B, no explicit statement found]. |
| Optional | `metavr:uses-metavr-sdk` / `horizonos:uses-horizonos-sdk` to declare a minimum Horizon OS SDK. Optional. |
| Min OS | Setting `supportedDevices` raises the minimum OS to that device's first OS (Quest 3 → v56). |
| Voice | `android.permission.RECORD_AUDIO`. It is a runtime ("dangerous") permission, so request it at runtime through JNI `Activity.requestPermissions` (NativeActivity has no helper). aapt2 adds an implied `android.hardware.microphone` feature [V]. |

**Quest 2 / Quest Pro status (Nov 2026 announcement)** [D via UploadVR, RoadToVR, 9to5Google, and Meta developer blog coverage, 2026-11-02..04]:
- Horizon OS **v2.13 / SDK v213 is the last feature release** for Quest 2 and Pro. It reaches all of them by March 2027.
- Security fixes continue through end of 2027.
- **New apps that support Quest 2 or Pro are accepted until December 2027.** Updates to existing apps are allowed with no end date announced.
- New APIs will be Quest 3/3S-only.
- Consequences for Kyanite:
  - Quest 2 and Pro stay supported targets in late 2026.
  - Treat them as a "frozen API surface": do not depend on OpenXR extensions added after v213.

Per-headset limits. Document these rather than drop headsets.

| | Quest 2 | Quest Pro | Quest 3 | Quest 3S |
|---|---|---|---|---|
| SoC / GPU | XR2 Gen 1 / Adreno 650 [B] | XR2+ Gen 1 / Adreno 650 [B] | XR2 Gen 2 / Adreno 740 [B] | XR2 Gen 2 / Adreno 740 [B, UploadVR confirms same chipset as Q3] |
| RAM | 6 GB [B] | 12 GB [B] | 8 GB [B] | 8 GB [B] |
| Refresh rates | 72/80/90/120 [D Meta docs] | 72/80/90 (no 120) [D] | 72/80/90/120, more with newer OpenXR and OS ≥ v2.7 [D] | 72/80/90/120 (panel limited) [D] |
| Eye tracking | no | yes | no | no |
| Feature freeze | v213 | v213 | ongoing | ongoing |

Budget guidance: target **72 Hz (13.9 ms)** on Quest 2 and Pro, and 90 Hz on Quest 3/3S. Low-poly with multiview and modest MSAA fits these budgets.

---

## 5. Android build chain: cargo to signed APK

| Option | Status | Verdict |
|---|---|---|
| `cargo-apk` 0.10.0 | crates.io release from 2023; git main is maintained (16 KiB alignment, SDK 36). Uses `aapt` v1, which is still in build-tools 36.1.0 [V]. | OK for prototyping. A third-party tool whose release lags. |
| `xbuild` 0.2.0 | repo says "unmaintained" | Rejected |
| `cargo-quad-apk` | dead since 2022 | Rejected |
| `cargo-ndk` 4.1.2 + Gradle | Bevy's official path (bevy `examples/mobile`: `cargo ndk -t arm64-v8a -P 26 -o app/src/main/jniLibs`, then `gradlew installDebug`) | Good when we need Java/Kotlin code (GameActivity, Play/Meta platform SDK AARs). Heavy: Gradle, a JDK and network. |
| **Our own pipeline: cargo + NDK clang, then aapt2, zip, zipalign, apksigner** | **Built here successfully** [V] | **Recommended.** No Gradle and no extra crates. Works because NativeActivity + `hasCode="false"` needs no dex/`d8`. Completely deterministic and scriptable from the editor. |

### Verified commands (Git Bash on Windows; full script in `scratch/r3/quest_min/build-apk.sh`)
```bash
SDK=/e/kyanite-toolchain/android-sdk; BT=$SDK/build-tools/36.1.0
TC=$SDK/ndk/29.0.14206865/toolchains/llvm/prebuilt/windows-x86_64/bin
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$TC/aarch64-linux-android32-clang.cmd"
export CC_aarch64_linux_android="$TC/aarch64-linux-android32-clang.cmd" AR_aarch64_linux_android="$TC/llvm-ar.exe"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384"
cargo build --release --target aarch64-linux-android          # crate-type cdylib, [lib] name="main" -> libmain.so
mkdir -p out/stage/lib/arm64-v8a && cp $CARGO_TARGET_DIR/aarch64-linux-android/release/libmain.so out/stage/lib/arm64-v8a/
# + cp libopenxr_loader.so (from the Khronos AAR) into out/stage/lib/arm64-v8a/
$BT/aapt2.exe link --manifest AndroidManifest.xml -I $SDK/platforms/android-34/android.jar -o out/unaligned.apk
(cd out/stage && jar -u0Mf ../unaligned.apk lib/arm64-v8a/*.so)   # JDK 'jar': store uncompressed, no META-INF manifest
$BT/zipalign.exe -f -P 16 4 out/unaligned.apk out/aligned.apk     # -P 16 = 16 KiB page alignment for .so
keytool -genkeypair -keystore debug.keystore -storepass android -keypass android -alias androiddebugkey \
  -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Android Debug,O=Android,C=US"
cmd //c "<BT>\apksigner.bat sign --ks debug.keystore --ks-pass pass:android --ks-key-alias androiddebugkey \
  --v1-signing-enabled false --v2-signing-enabled true --v3-signing-enabled true --out out\app.apk out\aligned.apk"
cmd //c "<BT>\apksigner.bat verify --min-sdk-version 24 -v out\app.apk"   # -> v2: true, v3: true
```

Results [V]:
- **Output:** `scratch/r3/quest_min/out/app.apk`, about 760 KB.
- **Contents:** `AndroidManifest.xml`, `resources.arsc`, `lib/arm64-v8a/libmain.so` (stored).
- **The `.so`:**
  - exports `ANativeActivity_onCreate` and `android_main`
  - LOAD segments are aligned to 0x4000 (16 KiB)
  - NEEDED: libandroid, libdl, liblog, libc
- **Signing:** apksigner verifies v2 and v3.
- **Manifest:** `aapt2 dump badging` reads back min 32 / target 34, the VR feature, the permissions, and the launchable `android.app.NativeActivity`.
- **What the `.so` does:** it calls `openxr::Entry::load(&AndroidPlatformInfo::new(vm, activity))` and runs an empty `poll_events` loop.
- **Untested:** the loader `.so` was not bundled (I did not download the AAR), and nothing was installed on a device (none attached).
- **Build time:** the first cold build took 2m55s, but the shared target dir was contended by other agents. An incremental rebuild of the tiny crate took about 37 s.

### Manifest template (verified to link with aapt2)
`scratch/r3/quest_min/AndroidManifest.xml`. Key parts:
```xml
<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="dev.kyanite.<game>"
    android:versionCode="1" android:versionName="0.1.0" android:installLocation="auto">
  <uses-sdk android:minSdkVersion="32" android:targetSdkVersion="34"/>
  <uses-feature android:name="android.hardware.vr.headtracking" android:required="true" android:version="1"/>
  <uses-permission android:name="android.permission.RECORD_AUDIO"/>
  <uses-permission android:name="org.khronos.openxr.permission.OPENXR"/>
  <uses-permission android:name="org.khronos.openxr.permission.OPENXR_SYSTEM"/>
  <application android:label="<Game>" android:hasCode="false" android:extractNativeLibs="true">
    <meta-data android:name="com.oculus.supportedDevices" android:value="quest2|questpro|quest3|quest3s"/>
    <activity android:name="android.app.NativeActivity" android:exported="true"
        android:theme="@android:style/Theme.Black.NoTitleBar.Fullscreen"
        android:configChanges="density|keyboard|keyboardHidden|navigation|orientation|screenLayout|screenSize|uiMode"
        android:launchMode="singleTask" android:screenOrientation="landscape"
        android:resizeableActivity="false" android:excludeFromRecents="true">
      <meta-data android:name="android.app.lib_name" android:value="main"/>
      <intent-filter>
        <action android:name="android.intent.action.MAIN"/>
        <category android:name="android.intent.category.LAUNCHER"/>
        <category android:name="com.oculus.intent.category.VR"/>
        <category android:name="org.khronos.openxr.intent.category.IMMERSIVE_HMD"/>
      </intent-filter>
    </activity>
  </application>
  <queries>
    <provider android:authorities="org.khronos.openxr.runtime_broker;org.khronos.openxr.system_runtime_broker"/>
    <intent><action android:name="org.khronos.openxr.OpenXRRuntimeService"/></intent>
    <intent><action android:name="org.khronos.openxr.OpenXRApiLayerService"/></intent>
  </queries>
</manifest>
```
Notes on the template:
- Add an icon (`aapt2 compile` the res dir, then `link -R`) for the store.
- `debug.keystore` is a dev-only key. Release keys must be generated by the user and must never be committed.

### Windows-specific pitfalls [V unless noted]
- The NDK linkers are `.cmd` wrappers (`aarch64-linux-android32-clang.cmd`). Point the cargo linker at the `.cmd`. The API level is encoded in the wrapper name.
- `apksigner` and `d8` are `.bat` files. From Git Bash, call them through `cmd //c` with Windows paths (`cygpath -w`).
- There is no `zip` in Git Bash. The JDK `jar -u0Mf` works for adding stored entries. Alternatively the engine CLI can write the zip in Rust with the `zip` crate. Recommended long-term: one portable `kyanite build android` in Rust that calls only aapt2, zipalign and apksigner.
- `rustup target add aarch64-linux-android` and the NDK must be installed. During this run both were still being installed and only appeared mid-session.
- Shared `CARGO_TARGET_DIR` contention between parallel builds slows builds and serialises them on the lock.
- `openxr/static` needs CMake, which is not installed here. Use `loaded` instead.
- Long paths: keep the target dir short (e.g. `E:\kyanite-toolchain\scratch\target`) to avoid MAX_PATH issues in C build scripts [B].
- `extractNativeLibs="true"` is the simplest choice. With `false`, the `.so` must be stored and 16 KiB-aligned (zipalign `-P 16` already does this), and the APK installs smaller.

---

## 6. Recommendation

**Crates:**
- `openxr = { version = "0.22", default-features = false, features = ["loaded"] }`
- `wgpu = "30"` with `vulkan`
- `wgpu-hal = "30"` with `vulkan`
- `ash = "0.38"`, to match wgpu-hal
- `android-activity = { version = "0.6.1", features = ["native-activity"] }` on Android
- winit 0.30 on desktop only

**Do not depend on bevy_mod_openxr** (bevy-coupled, wgpu 29). Port its ~400 lines of Vulkan interop. A wgpu-30 port is already in `scratch/r3/xr_wgpu_check`.

**Interop:**
- XR_KHR_vulkan_enable2, with the runtime creating the VkInstance and VkDevice.
- Wrap them into wgpu with `Instance::from_raw`, `expose_adapter`, `device_from_raw`, then `from_hal`, `create_adapter_from_hal`, `create_device_from_hal`.
- Wrap swapchain images with `texture_from_raw` and `create_texture_from_hal(.., TextureUses::UNINITIALIZED)`.
- Vulkan only, on PC and Quest. Multiview with 2-layer swapchains from day one.
- No foveation in v1.
- Refresh rate is set through `XR_FB_display_refresh_rate`.

**Loop:** a `FrameDriver` abstraction (Window / Xr / simulated-headset). On Quest, android-activity `poll_events` drives the loop with no winit. If anything in XR init fails, the engine falls back to the desktop window with a simulated HMD and a clear error. Use the Meta XR Simulator for CI-like runtime tests on Windows.

**Build chain:** our own Rust-driven pipeline: cargo with NDK clang, then aapt2 link, stored `.so` (main + vendored `libopenxr_loader.so` 1.1.65), then zipalign `-P 16`, then apksigner v2+v3. Keep `cargo-ndk` + Gradle as the documented escape hatch for when we need Java (Meta Platform SDK, GameActivity).

**Manifest:** the template above, with min 32 / target 34.

### Risks
| Risk | Confidence it bites | Mitigation |
|---|---|---|
| wgpu swapchain image layout or queue-submit races with the OpenXR compositor (StardustXR forked wgpu for explicit sync) | Medium | Render-only use of swapchain textures. Test early on Quest and SteamVR. Keep the wgpu version pinned. |
| wgpu-hal `from_raw` APIs change each major release (wgpu 30 added `initial_state`) | High (it will change) | Isolate everything in one `xr_vulkan.rs` module, and bump wgpu deliberately. |
| No FFR or on-tile MSAA in wgpu leaves Quest 2 GPU headroom unused | Medium | Low-poly budget, 72 Hz on Q2/Pro, MSAA 2×. Revisit with a raw-Vulkan pass if needed. |
| Quest 2/Pro feature freeze at v213, and new apps with Q2/Pro support refused after Dec 2027 | Certain (announced) | Use only extensions available at v213. Re-evaluate `supportedDevices` in 2027. |
| SteamVR internal D3D11 compositor adds a copy for Vulkan apps | Low impact | Acceptable. D3D12 path possible later. |
| Untested on a real device: APK launch, loader init, runtime broker queries | Medium | First task when a Quest is available: `adb install out/app.apk`, then `adb logcat -s OpenXR-Loader RustStdoutStderr`. |
| The `RECORD_AUDIO` runtime prompt needs JNI from NativeActivity | High (needed) | Small JNI helper through `jni` 0.22 (already a dependency of android-activity). |
