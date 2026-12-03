//! `KY4xxx` — GPU, renderer, meshes and materials.

use crate::ErrorInfo;

/// No GPU adapter could be found, not even the software fallback.
pub const NO_GPU_ADAPTER: ErrorInfo = ErrorInfo::new(
    4001,
    "No GPU adapter available",
    "Update your graphics drivers. On a machine without GPU, run with `--headless`, which uses the software renderer.",
);
/// The GPU device could not be created with the required features.
pub const DEVICE_CREATION_FAILED: ErrorInfo = ErrorInfo::new(
    4002,
    "GPU device creation failed",
    "Your GPU or driver lacks a required feature; update drivers or run with `--headless` to use the software renderer.",
);
/// The window surface could not be created or configured.
pub const SURFACE_FAILED: ErrorInfo = ErrorInfo::new(
    4003,
    "Window surface error",
    "Usually transient (window minimized or resized); if it persists, update your graphics drivers.",
);
/// A shader failed to compile.
pub const SHADER_COMPILATION_FAILED: ErrorInfo = ErrorInfo::new(
    4004,
    "Shader compilation failed",
    "This is a bug in an engine shader unless you wrote a custom one; report it with the full message.",
);
/// A screenshot could not be captured or written.
pub const SCREENSHOT_FAILED: ErrorInfo =
    ErrorInfo::new(4005, "Screenshot capture failed", "Check that the output folder exists and is writable.");
/// The number of views passed to the renderer is not supported.
pub const INVALID_VIEW_COUNT: ErrorInfo = ErrorInfo::new(
    4006,
    "Invalid number of render views",
    "Pass between 1 and the maximum number of views reported by `RendererCapabilities::max_views`.",
);

/// The OS window or its event loop could not be created.
pub const WINDOW_CREATION_FAILED: ErrorInfo = ErrorInfo::new(
    4101,
    "Window creation failed",
    "Check that a desktop session is available (no window on a server: run with `--headless`), and that only one event loop is created per process.",
);

/// Every entry of this domain.
pub const ALL: &[&ErrorInfo] = &[
    &NO_GPU_ADAPTER,
    &DEVICE_CREATION_FAILED,
    &SURFACE_FAILED,
    &SHADER_COMPILATION_FAILED,
    &SCREENSHOT_FAILED,
    &INVALID_VIEW_COUNT,
    &WINDOW_CREATION_FAILED,
];
