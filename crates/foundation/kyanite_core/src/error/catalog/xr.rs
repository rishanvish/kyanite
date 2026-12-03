//! `KY5xxx` — OpenXR runtime, headsets and controllers.

use crate::ErrorInfo;

/// No OpenXR runtime is installed or active.
pub const NO_XR_RUNTIME: ErrorInfo = ErrorInfo::new(
    5001,
    "No OpenXR runtime found",
    "Install and start SteamVR (or another OpenXR runtime) and set it as the active runtime, or run with `--xr simulated`.",
);
/// The OpenXR runtime is present but no headset is connected.
pub const NO_HEADSET: ErrorInfo = ErrorInfo::new(
    5002,
    "No VR headset connected",
    "Connect and wake up the headset, or run with `--xr simulated` to use the keyboard/mouse headset simulator.",
);
/// The OpenXR runtime does not support the graphics API used by the engine.
pub const XR_GRAPHICS_UNSUPPORTED: ErrorInfo = ErrorInfo::new(
    5003,
    "OpenXR runtime does not support Vulkan",
    "Kyanite renders VR through Vulkan; use a runtime that exposes `XR_KHR_vulkan_enable2` (SteamVR, Meta Quest Link, Monado).",
);
/// The XR session was lost (headset removed, runtime stopped).
pub const XR_SESSION_LOST: ErrorInfo = ErrorInfo::new(
    5004,
    "OpenXR session lost",
    "The runtime stopped or the headset disconnected; restart the runtime and the game.",
);

/// Every entry of this domain.
pub const ALL: &[&ErrorInfo] = &[&NO_XR_RUNTIME, &NO_HEADSET, &XR_GRAPHICS_UNSUPPORTED, &XR_SESSION_LOST];
