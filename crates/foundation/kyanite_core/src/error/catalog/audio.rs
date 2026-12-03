//! `KY6xxx` — audio playback, microphone capture and voice chat.

use crate::ErrorInfo;

/// No audio output device is available.
pub const NO_AUDIO_OUTPUT: ErrorInfo = ErrorInfo::new(
    6001,
    "No audio output device",
    "Connect speakers or headphones; the game keeps running silently meanwhile.",
);
/// The requested input device name does not exist.
pub const INPUT_DEVICE_NOT_FOUND: ErrorInfo = ErrorInfo::new(
    6002,
    "Microphone not found",
    "Use one of the names listed by `kyanite audio devices`; names are matched exactly, then case-insensitively.",
);
/// Microphone permission was denied (Android) or the device is busy.
pub const MICROPHONE_ACCESS_DENIED: ErrorInfo = ErrorInfo::new(
    6003,
    "Microphone access denied",
    "Grant the microphone permission to the app (Android: Settings > Apps > Permissions) and close apps that hold the device exclusively.",
);
/// A sound file could not be decoded.
pub const SOUND_DECODE_FAILED: ErrorInfo = ErrorInfo::new(
    6004,
    "Sound file could not be decoded",
    "Convert the sound to Ogg Vorbis (`.ogg`) or WAV (`.wav`).",
);
/// The voice codec failed to encode or decode.
pub const VOICE_CODEC_FAILED: ErrorInfo = ErrorInfo::new(
    6005,
    "Voice codec error",
    "Usually caused by a corrupted packet; it is dropped automatically. If it repeats, report it.",
);

/// Every entry of this domain.
pub const ALL: &[&ErrorInfo] = &[
    &NO_AUDIO_OUTPUT,
    &INPUT_DEVICE_NOT_FOUND,
    &MICROPHONE_ACCESS_DENIED,
    &SOUND_DECODE_FAILED,
    &VOICE_CODEC_FAILED,
];
