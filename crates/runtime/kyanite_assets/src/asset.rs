//! The `Asset` marker trait.

/// A type that can be stored in [`crate::Assets`] and referenced by a [`crate::Handle`]:
/// meshes, textures, sounds, text... Implement it (it has no methods) for your own data types,
/// then register a [`crate::AssetLoader`] that produces it from file bytes.
///
/// ```
/// use kyanite_assets::Asset;
///
/// struct DialogueScript {
///     lines: Vec<String>,
/// }
///
/// impl Asset for DialogueScript {}
/// # let script = DialogueScript { lines: vec!["Hello".to_owned()] };
/// # assert_eq!(script.lines.len(), 1);
/// ```
pub trait Asset: Send + Sync + 'static {}
