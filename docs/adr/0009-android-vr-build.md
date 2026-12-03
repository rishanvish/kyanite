# 0009 — Android VR build chain

- Status: Accepted (2026-12-03) — research: [`docs/research/03`](../research/03-openxr-android-vr.md)

## Options
`cargo-apk` (deprecated), `xbuild` (dead), `cargo-quad-apk` (dead), `cargo-ndk` + Gradle (heavy, needs
Java project), **direct SDK tools** (cargo + NDK clang → `aapt2 link` → add `.so` → `zipalign -P 16` →
`apksigner`).

## Decision
`kyanite build --target android-vr` runs the direct pipeline from Rust (`kyanite_build`): no Gradle, no
Java sources. Manifest template: `minSdkVersion 32`, `targetSdkVersion 34`, arm64-v8a only,
`com.oculus.intent.category.VR`, `com.oculus.supportedDevices = quest2|questpro|quest3|quest3s`,
`excludeFromRecents`, head-tracking feature, `RECORD_AUDIO` (voice), Khronos loader `<queries>` and
OpenXR permissions. The Khronos `libopenxr_loader.so` (1.1.65) is vendored into the APK. Debug builds sign
with an auto-generated debug keystore (never committed). Entry point: `android-activity 0.6.1`
(`native-activity`). Fallback if Java is needed later: `cargo-ndk` + Gradle.

## Consequences
We maintain the manifest ourselves (no Gradle manifest merging). Toolchain located through
`ANDROID_HOME` / `ANDROID_NDK_HOME`; missing tools produce `KY800x` errors.
