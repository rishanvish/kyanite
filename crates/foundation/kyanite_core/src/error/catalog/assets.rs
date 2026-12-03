//! `KY2xxx` — asset loading, scene and prefab files.

use crate::ErrorInfo;

/// An asset path does not point to an existing file.
pub const ASSET_FILE_NOT_FOUND: ErrorInfo = ErrorInfo::new(
    2001,
    "Asset file not found",
    "Asset paths are relative to the project's `assets/` folder and case-sensitive; check the spelling.",
);
/// The asset's file extension has no loader.
pub const UNSUPPORTED_ASSET_FORMAT: ErrorInfo = ErrorInfo::new(
    2002,
    "Unsupported asset format",
    "Convert the file to a supported format (meshes: `.glb`/`.gltf`; scenes: `.scene.ron`; sounds: `.ogg`/`.wav`).",
);
/// A scene file does not match the scene schema.
pub const SCENE_INVALID: ErrorInfo = ErrorInfo::new(
    2003,
    "Scene file does not match the scene schema",
    "Fix the reported entity or component; see docs/scene-format.md for the schema and an example.",
);
/// A scene references a component type that is not registered.
pub const UNKNOWN_COMPONENT: ErrorInfo = ErrorInfo::new(
    2004,
    "Unknown component type in scene",
    "Use a component name listed by `kyanite check --list-components`, or register your component in your game plugin.",
);
/// Two entities in the same scene share a name.
pub const DUPLICATE_ENTITY_NAME: ErrorInfo = ErrorInfo::new(
    2005,
    "Duplicate entity name in scene",
    "Entity names must be unique among siblings; rename one of them.",
);
/// A scene references an entity that does not exist.
pub const UNKNOWN_ENTITY_REFERENCE: ErrorInfo = ErrorInfo::new(
    2006,
    "Reference to an unknown entity",
    "Check the referenced entity path (e.g. `Player/Camera`) against the entities declared in the scene.",
);
/// A glTF file could not be imported.
pub const GLTF_IMPORT_FAILED: ErrorInfo = ErrorInfo::new(
    2007,
    "glTF import failed",
    "Re-export the model as binary glTF (`.glb`) with triangulated meshes; embedded textures are supported.",
);

// --- 2100-2199: asset server (kyanite_assets) ---
/// An asset path is malformed or escapes the assets folder.
pub const ASSET_PATH_INVALID: ErrorInfo = ErrorInfo::new(
    2100,
    "Invalid asset path",
    "Use a path relative to the project's `assets/` folder, with forward slashes and no `..`, e.g. `models/ship.glb`.",
);
/// An asset was requested as a type that the loader of its extension does not produce.
pub const ASSET_TYPE_MISMATCH: ErrorInfo = ErrorInfo::new(
    2101,
    "Asset requested as the wrong type",
    "Request the asset type produced by the loader of this extension (named in the message), or register a loader for the requested type.",
);
/// An asset file exists but its content could not be decoded by its loader.
pub const ASSET_DECODE_FAILED: ErrorInfo = ErrorInfo::new(
    2102,
    "Asset file could not be decoded",
    "The file exists but its content is invalid for its format; fix or re-export the file.",
);

/// Every entry of this domain.
pub const ALL: &[&ErrorInfo] = &[
    &ASSET_FILE_NOT_FOUND,
    &UNSUPPORTED_ASSET_FORMAT,
    &SCENE_INVALID,
    &UNKNOWN_COMPONENT,
    &DUPLICATE_ENTITY_NAME,
    &UNKNOWN_ENTITY_REFERENCE,
    &GLTF_IMPORT_FAILED,
    &ASSET_PATH_INVALID,
    &ASSET_TYPE_MISMATCH,
    &ASSET_DECODE_FAILED,
];
