//! `KY8xxx` — packaging for desktop and Android VR.

use crate::ErrorInfo;

/// The Android SDK was not found.
pub const ANDROID_SDK_NOT_FOUND: ErrorInfo = ErrorInfo::new(
    8001,
    "Android SDK not found",
    "Install the Android SDK and set `ANDROID_HOME` to its folder; see docs/guides/android-vr.md.",
);
/// The Android NDK was not found.
pub const ANDROID_NDK_NOT_FOUND: ErrorInfo = ErrorInfo::new(
    8002,
    "Android NDK not found",
    "Install NDK r27 or newer with `sdkmanager \"ndk;<version>\"` and set `ANDROID_NDK_HOME`; see docs/guides/android-vr.md.",
);
/// A required build tool (aapt2, zipalign, apksigner, javac...) is missing.
pub const BUILD_TOOL_MISSING: ErrorInfo = ErrorInfo::new(
    8003,
    "Required build tool missing",
    "Install the tool named in the message; `kyanite doctor` lists every missing prerequisite.",
);
/// Compilation of the game failed.
pub const COMPILATION_FAILED: ErrorInfo = ErrorInfo::new(
    8004,
    "Game compilation failed",
    "Read the compiler errors above; fix them, then run `kyanite check` before building again.",
);
/// The requested build target is unknown.
pub const UNKNOWN_BUILD_TARGET: ErrorInfo =
    ErrorInfo::new(8005, "Unknown build target", "Use one of: `desktop`, `android-vr`.");
/// APK signing failed.
pub const SIGNING_FAILED: ErrorInfo = ErrorInfo::new(
    8006,
    "APK signing failed",
    "Check the keystore path and passwords; debug builds generate a debug keystore automatically.",
);

/// Every entry of this domain.
pub const ALL: &[&ErrorInfo] = &[
    &ANDROID_SDK_NOT_FOUND,
    &ANDROID_NDK_NOT_FOUND,
    &BUILD_TOOL_MISSING,
    &COMPILATION_FAILED,
    &UNKNOWN_BUILD_TARGET,
    &SIGNING_FAILED,
];
