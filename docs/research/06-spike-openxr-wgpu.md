# S1 spike: a real OpenXR stereo session rendered by wgpu 30

Date: 2026-12-03. Author: spike subagent S1 (#6). Host: Windows 10, AMD RX 7700 XT, SteamVR 2.19.6, no headset.

Labels:
- **[V]** verified on this machine by running code; logs are quoted below.
- **[S]** read in crate source (`~/.cargo/registry`, exact versions).
- **[B]** believed, not verified.

Prototype: `E:\kyanite-toolchain\scratch\s1\xr_spike\` (808 lines in 3 files).
- `xr_vulkan.rs`: OpenXR ↔ Vulkan ↔ wgpu interop.
- `scene.rs`: the renderer side; it knows nothing about OpenXR.
- `main.rs`: detection with a deadline, session, frame loop, readback, teardown, stats.

Run outputs are in `scratch\s1\run_mv\`, `run_sp\` and `run_rel\`: per-frame `frames.csv` files and `eye0.png` / `eye1.png` readbacks.

Pinned crates:
- `openxr =0.22.0` with feature `loaded`
- `wgpu =30.0.2` with `vulkan`, `wgsl`, `std`
- `wgpu-hal =30.0.2` with `vulkan`
- `ash 0.38`
- `glam =0.34.3`

The crate also passes `cargo check --target aarch64-linux-android` [V].

---

## 1. Result summary

| Item | Result |
|---|---|
| Runtime session without a headset | **Works with SteamVR's null driver** [V]. The session reaches `FOCUSED` and renders 300 to 600 frames in a row with no errors. Meta XR Simulator and Monado were not needed, so they were not tried. |
| Runtime creates the Vulkan instance and device (`XR_KHR_vulkan_enable2`), then wgpu wraps them through hal | Works [V]. The runtime picked "AMD Radeon RX 7700 XT" (device API 1.4); the app requested Vulkan 1.2. |
| Swapchain | One **2-layer array swapchain**: `R8G8B8A8_SRGB` (VkFormat 43), 1852×2056×2, 3 images, all wrapped with `create_texture_from_hal` [V]. |
| Single-pass multiview | **Yes** [V]. `Features::MULTIVIEW`, `multiview_mask = 0b11`, and `@builtin(view_index)` in WGSL. |
| Fallback without multiview | **Yes** [V] (`--no-multiview`). Same array swapchain, one render pass per layer, using a D2 view with `base_array_layer = i`. One swapchain per eye is not needed. |
| Head tracking | `locate_views` on a STAGE space returns 2 views. Eye positions are x = ±0.0315 m (IPD 63 mm), fov ±0.785 rad, `ViewStateFlags(15)` meaning all valid and tracked [V]. View and projection matrices are built from them. The readback shows correct stereo disparity between the two layers. |
| Rendered content | Clear color, a rotating colored cube with a depth buffer (2-layer `Depth32Float` owned by wgpu), and a floor quad. Readback PNGs of both eyes at frame 30 look correct [V]. |
| Frame loop | `poll_event` state machine, then `wait` / `begin` / `locate_views` / `acquire` / `wait_image` / submit / `release` / `end`. Then `request_exit` → STOPPING → `session.end()` → EXITING → clean teardown in **20 ms** [V]. |
| CPU per frame (release, 600 frames, multiview) | `begin..end` mean **0.83 ms**, p50 0.64, p99 0.98. Max 102 ms on the first frame only, which is pipeline and shared-texture creation in SteamVR [V]. SteamVR's monitor showed the app's GPU time at "0.9 of 11.1 ms (90 Hz)". |
| Pacing | Predicted period 11.11 ms (90 Hz), but the frame interval is **about 30.8 ms (about 32 fps)**. The compositor log shows every present "dropped" or "reprojected": the null driver runs the compositor in debug mode with no real display. This is a **null-driver artifact, not app cost**: xrWaitFrame blocks 29.9 ms of each frame. Real-HMD pacing is unverified. |
| Fallback detection (target < 2 s) | **Met in every case** [V]. 0 ms (missing loader), 2 ms (bad runtime JSON), 79 to 83 ms (SteamVR not running, real settings), 112 ms (SteamVR running, no HMD). Detection also runs behind a 2 s deadline thread. |
| SteamVR settings | Changed temporarily, then **restored byte-for-byte**. See §7. |

### Key log, multiview, debug build (`run_mv`)
```
[xr] runtime SteamVR/OpenXR 2.19.6 | system 'SteamVR/OpenXR : null' vendor 10462 | init 58 ms
[xr] vulkan requirements: min 1.0.0 max 1.2.0
[xr] runtime chose GPU: AMD Radeon RX 7700 XT (device api 1.4)
[gpu] wgpu device from runtime-created Vulkan objects in 146 ms | adapter 'AMD Radeon RX 7700 XT' | multiview=true
[xr] session created in 1065 ms            (47 ms when the compositor was already warm)
[xr] space STAGE | blend OPAQUE | 2 views, recommended 1852x2056 (max 8192x8192) | swapchain fmt vk 43 -> Rgba8UnormSrgb
[xr] swapchain: 3 images wrapped as wgpu textures (1852x2056x2)
[xr] state IDLE -> READY ; frame 0 ; SYNCHRONIZED -> VISIBLE -> FOCUSED (t=109 ms)
[readback] layer 0: center pixel [124, 255, 255, 255]   (cube face)
[xr] 300 frames rendered -> request_exit
[xr] state VISIBLE -> SYNCHRONIZED -> STOPPING -> IDLE -> EXITING
[xr] clean teardown in 22 ms
[summary] multiview=true frames=300 wall=9.85 s => 30.4 fps
[summary] cpu(begin..end) mean 1.09 p50 0.68 p99 1.16 ms | xrWaitFrame mean 29.49 ms
```

The `--no-multiview` run gave the same numbers: CPU mean 1.10 ms, p50 0.72 ms.

### Fallback log [V]

| Scenario | Time to error | Error |
|---|---|---|
| Loader DLL path missing | 0 ms | `LoaderMissing{path,..}` |
| `XR_RUNTIME_JSON` points to a missing file | 2 ms | `ERROR_RUNTIME_UNAVAILABLE` from `enumerate_extensions` |
| Real SteamVR settings, SteamVR not running, no HMD | 79–83 ms | `ERROR_RUNTIME_FAILURE` from `xrCreateInstance` |
| Real settings, SteamVR running (vrmonitor up), no HMD | 112 ms | `ERROR_RUNTIME_FAILURE` from `xrCreateInstance` |
| Null driver | 58–62 ms | success |

SteamVR never reaches `xrGetSystem` → `FORM_FACTOR_UNAVAILABLE` here; it fails earlier, in `xrCreateInstance`. The engine must treat **any** error from loader, instance or system creation as "no XR".

R3 reported about 1 s for the not-running case. It is now about 80 ms, possibly because Steam was already running.

---

## 2. Exact API sequence (what the prototype does)

### Detection (worker thread, 2 s deadline via `mpsc::recv_timeout`)
1. `openxr::Entry::load_from(path, &())`.
   - The engine ships its own Khronos `openxr_loader.dll`. The spike borrowed SteamVR's copy.
   - On Android, pass `&AndroidPlatformInfo` instead of `&()`.
2. `entry.enumerate_extensions()`, then check `khr_vulkan_enable2`.
3. `entry.create_instance(&ApplicationInfo{..}, &ExtensionSet{khr_vulkan_enable2}, &[], &())`.
4. `instance.system(FormFactor::HEAD_MOUNTED_DISPLAY)`.

### GPU (`xr_vulkan::create`)
5. `xr.graphics_requirements::<openxr::Vulkan>(system)`.
   - SteamVR reports min 1.0, max 1.2.
   - Request 1.2 on desktop; check `target >= min`. Max is only "tested up to", not a hard limit.
6. `ash::Entry::load()`.
7. `<wgpu_hal::api::Vulkan as Api>::Instance::desired_extensions(&entry, api_version, flags)`.
8. `xr.create_vulkan_instance(system, get_instance_proc_addr, &VkInstanceCreateInfo)`.
   - Returns `Result<Result<VkInstance, VkResult>>`.
   - Then `ash::Instance::load(entry.static_fn(), ..)`.
9. `xr.vulkan_graphics_device(system, vk_instance)`. This is `xrGetVulkanGraphicsDevice2KHR`, and **the runtime picks the GPU**.
10. Pick the queue family whose flags contain `GRAPHICS | COMPUTE`. Do not hard-code 0.
11. `wgpu_hal::vulkan::Instance::from_raw(..)` (10 arguments, see §3), then `hal_instance.expose_adapter(phys)`.
12. Features and limits:
    - `features = MULTIVIEW` if `exposed.features` contains it.
    - `limits.max_multiview_view_count = 2`.
13. Device create info:
    - `adapter.required_device_extensions(features)`. Add `VK_KHR_swapchain` only if it is missing; it is already included, so do not duplicate it.
    - `adapter.physical_device_features(&exts, features).add_to_device_create(DeviceCreateInfo{queue_create_infos})`.
14. `xr.create_vulkan_device(system, gipa, phys, &VkDeviceCreateInfo)`, then `ash::Device::load(..)`.
15. `adapter.device_from_raw(ash_device, None, &exts, features, &limits, &MemoryHints::Performance, family, 0)`.
16. Lift into wgpu:
    - `wgpu::Instance::from_hal::<Vulkan>(hal_inst)`
    - `.create_adapter_from_hal(exposed)`
    - `.create_device_from_hal(open, &DeviceDescriptor{same features and limits})`

### Session and frame loop
17. `xr.create_session::<Vulkan>(system, &vulkan::SessionCreateInfo{instance, physical_device, device, queue_family_index, queue_index:0})`.
    - Returns `(Session, FrameWaiter, FrameStream)`.
18. Spaces, views and formats:
    - `enumerate_reference_spaces`: use STAGE if present, else LOCAL. Then `create_reference_space(.., Posef::IDENTITY)`.
    - `enumerate_environment_blend_modes(..)[0]`.
    - `enumerate_view_configuration_views(PRIMARY_STEREO)` gives the recommended size.
    - `enumerate_swapchain_formats` (VkFormat as u32), then pick sRGB.
19. Swapchain and wrapping:
    - `create_swapchain{usage: COLOR_ATTACHMENT (+TRANSFER_SRC only for debug readback), array_size: 2, sample_count 1, face 1, mip 1}`.
    - `enumerate_images()` returns `Vec<u64>` (VkImage).
    - Wrap each image once (§3) and keep the wrappers for the swapchain's lifetime.
20. Each loop iteration:
    1. Drain `xr.poll_event`:
       - READY → `session.begin(PRIMARY_STEREO)`
       - STOPPING → `session.end()`
       - EXITING / LOSS_PENDING / `InstanceLossPending` → leave the loop
    2. If not running, sleep 10 ms and do **not** call `wait`.
    3. `waiter.wait()` returns `FrameState{predicted_display_time, predicted_display_period, should_render}`.
    4. `stream.begin()`.
    5. If `!should_render`: `stream.end(t, blend, &[])` and continue. This happens while SYNCHRONIZED.
    6. `session.locate_views(PRIMARY_STEREO, t, &space)` returns `(ViewStateFlags, [View{pose, fov}; 2])`.
    7. `swapchain.acquire_image()`, then `swapchain.wait_image(xr::Duration::INFINITE)`.
    8. Encode the frame, then `queue.submit`.
    9. `swapchain.release_image()`.
    10. `stream.end(t, blend, &[&CompositionLayerProjection::new().space(&space).views(&[view i: pose, fov, SwapchainSubImage{swapchain, image_array_index: i, rect}])])`.
21. Exit:
    - `session.request_exit()`, then keep pumping events through STOPPING (`end`) until EXITING.
    - Teardown order (§5).

### Math (wgpu clip space: right-handed, −Z forward, Y up, depth 0..1)
- `view = Mat4::from_rotation_translation(q, p).inverse()`
- `proj` comes from the asymmetric `tan(angle_*)` values (`scene::projection_from_fov`): `col2 = ((r+l)/(r-l), (u+d)/(u-d), -f/(f-n), -1)`, `col3.z = -fn/(f-n)`.
- wgpu flips Vulkan's Y for you, so **no extra Y flip is needed** [V: the image is upright].

---

## 3. wgpu-hal / wgpu 30.0.2 signatures used [S]

```rust
// wgpu-hal 30.0.2, src/vulkan/instance.rs
pub fn desired_extensions(entry: &ash::Entry, _instance_api_version: u32, flags: wgt::InstanceFlags)
    -> Result<Vec<&'static CStr>, InstanceError>;
pub unsafe fn from_raw(entry: ash::Entry, raw_instance: ash::Instance, instance_api_version: u32,
    android_sdk_version: u32, debug_utils_create_info: Option<DebugUtilsCreateInfo>,
    extensions: Vec<&'static CStr>, flags: wgt::InstanceFlags,
    memory_budget_thresholds: wgt::MemoryBudgetThresholds, has_nv_optimus: bool,
    drop_callback: Option<DropCallback>) -> Result<Self, InstanceError>;
pub fn expose_adapter(&self, phd: vk::PhysicalDevice) -> Option<ExposedAdapter<Api>>;
// src/vulkan/adapter.rs
pub fn required_device_extensions(&self, features: wgt::Features) -> Vec<&'static CStr>;
pub fn physical_device_features(&self, enabled_extensions: &[&'static CStr], features: wgt::Features) -> PhysicalDeviceFeatures;
impl PhysicalDeviceFeatures { pub fn add_to_device_create<'a>(&'a mut self, info: vk::DeviceCreateInfo<'a>) -> vk::DeviceCreateInfo<'a>; }
pub unsafe fn device_from_raw(&self, raw_device: ash::Device, drop_callback: Option<DropCallback>,
    enabled_extensions: &[&'static CStr], features: wgt::Features, limits: &wgt::Limits,
    memory_hints: &wgt::MemoryHints, family_index: u32, queue_index: u32) -> Result<OpenDevice<Api>, DeviceError>;
// src/vulkan/device.rs
pub unsafe fn texture_from_raw(&self, vk_image: vk::Image, desc: &TextureDescriptor,
    drop_callback: Option<DropCallback>, memory: TextureMemory /* ::External */) -> Texture;
pub type DropCallback = Box<dyn FnOnce() + Send + Sync + 'static>;   // src/lib.rs
// wgpu 30.0.2
pub unsafe fn Instance::from_hal<A: hal::Api>(hal_instance: A::Instance) -> Self;
pub unsafe fn Instance::create_adapter_from_hal<A>(&self, hal_adapter: hal::ExposedAdapter<A>) -> Adapter;
pub unsafe fn Adapter::create_device_from_hal<A>(&self, hal_device: hal::OpenDevice<A>, desc: &DeviceDescriptor) -> Result<(Device, Queue), RequestDeviceError>;
pub unsafe fn Device::as_hal<A>(&self) -> Option<impl Deref<Target = A::Device>>;
pub unsafe fn Device::create_texture_from_hal<A>(&self, hal_texture: A::Texture, desc: &TextureDescriptor, initial_state: wgt::TextureUses) -> Texture;
```

Swapchain image wrapping as used:
- hal descriptor: `size {w, h, depth_or_array_layers: 2}`, `usage: TextureUses::COLOR_TARGET (| COPY_SRC)`, `memory_flags: empty`.
- `drop_callback: Some(Box::new(|| {}))` and `TextureMemory::External`.
- wgpu descriptor: `usage: RENDER_ATTACHMENT`.
- `initial_state: TextureUses::UNINITIALIZED`.

Other wgpu 30 API changes that bit this spike:
- `VertexState::buffers` is now `&[Option<VertexBufferLayout>]`.
- `DepthStencilState::{depth_write_enabled, depth_compare}` are `Option`s.
- `RenderPassDescriptor` and `RenderPipelineDescriptor` take `multiview_mask: Option<NonZeroU32>`.
- `PipelineLayoutDescriptor` takes `bind_group_layouts: &[Option<&BGL>]` and `immediate_size`.

---

## 4. Pitfalls found (image layout, synchronization, ownership)

1. **Bug in R3's sketch, fixed here: `texture_from_raw(.., drop_callback: None, ..)` makes wgpu-hal call `vkDestroyImage` on the runtime's swapchain image** when the wgpu texture drops [S, `device.rs:1232`: `if texture.drop_guard.is_none() { destroy_image }`]. Pass a no-op `DropCallback`.
   - `TextureMemory::External` alone only prevents the memory free, not the image destroy.
   - This is a must-have in `kyanite_xr`. A double destroy would corrupt the runtime or crash at teardown.
2. **Layout at release.** OpenXR requires the image to be in `COLOR_ATTACHMENT_OPTIMAL` at `xrReleaseSwapchainImage`.
   - After a render pass, wgpu leaves it in COLOR_TARGET state, which is correct.
   - Any `copy_texture_to_buffer` or sampling leaves it in another layout.
   - The spike's debug readback copies, then runs an **empty Load/Store render pass** to force wgpu back to COLOR_ATTACHMENT. With that, SteamVR showed no errors [V].
   - Rule for the engine: never sample or copy swapchain textures. Mirror windows blit from a wgpu-owned intermediate, not from the swapchain.
3. **`initial_state = UNINITIALIZED` is fine because every frame starts with `LoadOp::Clear`.**
   - wgpu's own state tracking per wrapped texture persists across acquires. The runtime returns the image in COLOR_ATTACHMENT, which matches what wgpu believes after frame 1.
   - Never use `LoadOp::Load` as the first op on a swapchain image.
4. **Synchronization.**
   - `queue.submit` calls `vkQueueSubmit` synchronously before `release_image`. The runtime waits on the session's queue, as the spec requires.
   - No explicit semaphores were needed with SteamVR [V], and there were no visible tears in the readback.
   - Everything stays single-threaded; wgpu and `xrEndFrame` share the queue from one thread.
   - Do not call `queue.submit` from another thread concurrently with `xrEndFrame` [B: per the Vulkan external-sync rules].
5. **naga validates every entry point in a module.** A shader module containing a `@builtin(view_index)` entry point fails `create_shader_module` when `Features::MULTIVIEW` is off, even if that entry point is unused [V: panic "Entry point vs_multiview ... Argument 0 varying error"]. The renderer must compile multiview variants as separate modules, or with conditional source.
6. **Depth attachment** must be a 2-layer array with the same `multiview_mask`. Depth is wgpu-owned with `StoreOp::Discard`. Depth submission (`XR_KHR_composition_layer_depth`) is not done.
7. **Queue family:** do not assume 0. Pick GRAPHICS|COMPUTE and pass the same index to the device create info, `device_from_raw` and `SessionCreateInfo`.
8. **Ownership.** With `drop_callback: None` on instance and device, wgpu-hal destroys the VkDevice and VkInstance. The spec makes the app responsible for them, so this is correct as long as the order holds (§5).
9. **First frame costs about 100 ms** (SteamVR creates its shared textures and loads shaders). Do not count frame 0 in budgets. Warm up during a loading screen.
10. **SteamVR session states with the null driver:** the session stayed at SYNCHRONIZED (`should_render=false` every frame) until standby was disabled (§7). On a real HMD the same happens when the headset is off-head. The loop must keep calling wait/begin/end with no layers, and the game sim must not assume VISIBLE.
11. **The first null-driver run failed** with `xrGetVulkanGraphicsDevice2KHR: ERROR_RUNTIME_FAILURE`. The SteamVR log said "failed to find VkPhysicalDevice matching adapter UUID" because only vrserver was running, not the compositor. After `vrstartup.exe` brought the full SteamVR stack up, it worked. Engine message for this error: "SteamVR is not fully started".
12. **Validation layers are not installed** on this host (no Vulkan SDK), so layout or sync bugs that do not show visually were not checked by VVL. **Unverified.**

---

## 5. Teardown order (verified to exit cleanly in 20 ms)
1. Drop the wgpu wrappers of swapchain images (the no-op drop callback leaves the VkImage alone).
2. `device.poll(PollType::wait_indefinitely())`.
3. Drop the `Swapchain`, then the `Space`s.
4. Drop `(Session, FrameWaiter, FrameStream)`, which calls `xrDestroySession`.
5. Drop renderer resources, then the wgpu `Device`/`Queue`/`Adapter`/`Instance`. This destroys the VkDevice, then the VkInstance.
6. Drop the `openxr::Instance`, then the `Entry`.

---

## 6. Recommended module layout: crate `kyanite_xr`

| File | Responsibility |
|---|---|
| `lib.rs` | Public API: `XrSystem::detect(opts) -> Result<XrSystem, XrUnavailable>`, `XrSystem::start(&RendererCaps) -> XrSession`, plus the `XrFrame` types. No wgpu-hal types in the public API. |
| `detect.rs` | Loader path resolution: the shipped `openxr_loader.dll`, or the bundled `.so` on Android. Runs entry/instance/system on a worker thread with a **2 s deadline**. Maps errors into the `XrUnavailable` enum (`LoaderMissing{path}`, `RuntimeUnavailable{runtime_json, result}`, `NoHeadset`, `MissingExtension`, `Timeout`), each with a one-line fix hint. Reads the active runtime path from `HKLM\SOFTWARE\Khronos\OpenXR\1\ActiveRuntime` for messages. |
| `vulkan.rs` | **The only file touching ash and wgpu-hal**: the §2 GPU steps 5–16 and `wrap_swapchain_image`. Upgrade wgpu here, deliberately. Produces `XrGpu { wgpu::Instance, Adapter, Device, Queue, multiview: bool }`. The renderer must be created **on this device**: in XR mode the engine never calls `request_adapter`. |
| `session.rs` | Session state machine (IDLE/READY/SYNCHRONIZED/VISIBLE/FOCUSED/STOPPING/EXITING/LOSS_PENDING), `request_exit`, events to engine events (focus lost → pause input, etc.). |
| `swapchain.rs` | Format choice (sRGB first), 2-layer array swapchain, wrapped textures, acquire/wait/release. Later: depth swapchain. |
| `frame.rs` | `begin_frame() -> Option<XrFrame>`: wait + begin + locate_views + acquire. `end_frame(XrFrame)`: release + end with the projection layer, or with no layers when `should_render` is false. Enforces call order through types: `XrFrame` is a must-use token that consumes itself on end. |
| `math.rs` | Pose to view matrix, fov to projection (§2), XR ↔ engine coordinate conventions. |
| `input.rs` (later) | Action sets, controller poses, haptics. |
| `android.rs` (cfg) | `AndroidPlatformInfo` from android-activity pointers. |
| `sim.rs` (or a separate crate) | **Simulated headset** implementing the same `XrFrame` contract: mouse/WASD head pose, IPD 63 mm, a 2-layer wgpu-owned array texture, blitted side-by-side to the window. Chosen automatically when `detect` fails. |

---

## 7. Contract between `kyanite_xr` and the renderer

```rust
/// Produced by kyanite_xr each frame (or by the simulated headset).
pub struct XrFrame {
    pub predicted_display_time_ns: i64,
    pub predicted_period_ns: i64,
    pub should_render: bool,                 // false => renderer must not touch target; end_frame still called
    pub views: [XrView; 2],                  // eye 0 = left = array layer 0
    pub target: XrTarget,
}
pub struct XrView { pub view: Mat4, pub proj: Mat4, pub pose: Pose /* world-space eye pose */, pub fov: Fov }
pub struct XrTarget {
    pub color: wgpu::Texture,                // 2-layer D2 array, RENDER_ATTACHMENT only, external (runtime-owned)
    pub format: wgpu::TextureFormat,         // usually Rgba8UnormSrgb; renderer outputs linear, hw encodes
    pub size: (u32, u32),
    pub multiview: bool,                     // true => one pass, multiview_mask 0b11; false => one pass per layer
}
```

Renderer obligations:
- **(a)** Render both views into layers 0 and 1, starting with `LoadOp::Clear`. Write only through render-pass color attachments. Leave the texture in color-attachment state: no copy, sample or storage use.
- **(b)** Own all other targets: depth array, MSAA array plus resolve into the target, post-process intermediates.
- **(c)** Submit all work for the frame on the shared `wgpu::Queue` **before** `end_frame` returns control, on the same thread as `end_frame`.
- **(d)** Accept that the device, queue and adapter come from `kyanite_xr`. Feature and limit set: `MULTIVIEW` when available, plus whatever the renderer asked for in `RendererCaps` before device creation.
- **(e)** Compile multiview and non-multiview shader variants as separate modules.
- **(f)** Never hold `XrTarget.color` past `end_frame`. It is a different image each frame (3-image ring).

`kyanite_xr` obligations:
- Timing.
- Event and state handling.
- Correct ownership: no-op drop callback, teardown order.
- Optional mirror: it hands the renderer one eye's wgpu-owned copy, never the swapchain image.

---

## 8. SteamVR settings changes (made, then restored)

File: `C:\Program Files (x86)\Steam\config\steamvr.vrsettings`.
- Backed up to `scratch\s1\backup\steamvr.vrsettings.orig`.
- SHA-256 `43fafbf5…c349b5d`.

Temporarily added:
- `steamvr.requireHmd=false`
- `steamvr.forcedDriver="null"`
- `steamvr.activateMultipleDrivers=true`
- `steamvr.enableHomeApp=false`
- `driver_null.enable=true`
- `power.pauseCompositorOnStandby=false`
- `power.turnOffScreensTimeout=3600`

The two `power.*` keys were essential. Without them the null HMD enters standby after 5 s and the session never leaves SYNCHRONIZED.

Restore:
- SteamVR was started with `bin\win64\vrstartup.exe` and stopped by killing `vrmonitor`, `vrdashboard`, `vrcompositor`, `vrwebhelper`, `vrserver` and `vrstartup`.
- The original file was copied back, **twice**: SteamVR rewrote it during the last no-HMD test.
- The final SHA-256 equals the backup (`43fafbf5…`) [V].
- No SteamVR process is left running. The OpenXR ActiveRuntime registry value was never touched.

Side effects outside the settings file:
- SteamVR wrote its usual logs under `Steam\logs\`, including `xrclient_xr_spike.txt`.
- It may have recorded an auto-generated app key `system.generated.openxr.kyanite_xr_spike.xr_spike.exe` [B].

---

## 9. Recommendations
1. Adopt the §2 sequence and the §7 contract as-is. Put all ash and wgpu-hal code in `kyanite_xr::vulkan`, and pin `wgpu =30.0.2` with `openxr =0.22.0`.
2. **Use multiview from day one, with the per-layer fallback.** Both are proven. One 2-layer array swapchain serves both paths.
3. Detection runs behind a 2 s deadline. Any error means the simulated headset, with an `XrUnavailable` message naming the cause and fix. Measured worst case: 112 ms.
4. For a dev and CI "real runtime without a headset", document the SteamVR null-driver recipe from §8 as an opt-in script. It must back up and restore the file. Never change it silently from the engine.
   - Also add a VVL-enabled run once the Vulkan SDK is installed.
5. Follow-up spikes:
   - **(a)** run on a real headset (Quest via Link/Steam Link, or Quest native) to verify pacing at 72/90 Hz and the compositor showing the image;
   - **(b)** Quest Android APK with this exact code: Vulkan 1.1, bundled loader;
   - **(c)** MSAA array plus resolve into the swapchain;
   - **(d)** depth layer submission.

## 10. Unverified / doubts
- **Real-HMD pacing and display.** The null driver paces at about 32 Hz with every present dropped or reprojected. The image reaching an eye was verified only by app-side readback plus SteamVR accepting `xrEndFrame` with no errors. No compositor window output was captured.
- **No Vulkan validation layers.** Barrier or layout errors that SteamVR tolerates on AMD could fail on Quest (Adreno) or on NVIDIA.
- **Android:** the crate type-checks for `aarch64-linux-android`. Nothing ran on Quest. The Vulkan 1.1 request there is untested.
- Whether SteamVR's own Vulkan → D3D11 composition copy costs measurable GPU time was not measured. SteamVR reported the app's GPU time at 0.9 ms.
- Behavior with SteamVR "fully started but headset asleep" on a real HMD is inferred from the null-driver standby behavior [B].
