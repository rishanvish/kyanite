//! `KY9xxx` — desktop editor.

use crate::ErrorInfo;

/// An editor command could not be applied.
pub const COMMAND_REJECTED: ErrorInfo = ErrorInfo::new(
    9001,
    "Editor command rejected",
    "The target entity or property no longer exists; refresh the scene and retry.",
);
/// Nothing to undo or redo.
pub const NOTHING_TO_UNDO: ErrorInfo = ErrorInfo::new(
    9002,
    "Nothing to undo or redo",
    "The history is empty in that direction; no action is needed.",
);
/// The game process launched by Play crashed.
pub const PLAY_PROCESS_CRASHED: ErrorInfo = ErrorInfo::new(
    9003,
    "Game process crashed during Play",
    "The editor is unaffected; read the game log shown in the console panel and fix the reported error.",
);

/// Every entry of this domain.
pub const ALL: &[&ErrorInfo] = &[&COMMAND_REJECTED, &NOTHING_TO_UNDO, &PLAY_PROCESS_CRASHED];
