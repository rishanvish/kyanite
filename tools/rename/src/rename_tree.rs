//! Applies a rename to a whole folder tree.

use std::fs;
use std::path::Path;

use crate::NameVariants;
use crate::walk::collect;

/// Options of [`rename_tree`].
#[derive(Clone, Copy, Debug, Default)]
pub struct RenameOptions {
    /// Report what would change without writing anything.
    pub dry_run: bool,
}

/// What [`rename_tree`] changed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RenameSummary {
    /// Text files whose content changed.
    pub files_edited: usize,
    /// Files and folders renamed.
    pub paths_renamed: usize,
}

/// Replaces the name in every UTF-8 file under `root`, then renames paths (deepest first).
pub fn rename_tree(
    root: &Path,
    from: &NameVariants,
    to: &NameVariants,
    options: &RenameOptions,
) -> Result<RenameSummary, String> {
    let paths = collect(root)?;
    let mut summary = RenameSummary::default();
    for path in paths.iter().filter(|path| path.is_file()) {
        let Ok(bytes) = fs::read(path) else { continue };
        let Ok(text) = String::from_utf8(bytes) else { continue };
        let replaced = from.replace_in(&text, to);
        if replaced != text {
            summary.files_edited += 1;
            if !options.dry_run {
                fs::write(path, replaced)
                    .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
            }
        }
    }
    // Deepest paths first, so renaming a folder never invalidates a pending child path.
    let mut renames: Vec<_> = paths
        .iter()
        .filter_map(|path| {
            let name = path.file_name()?.to_string_lossy().to_string();
            let new_name = from.replace_in(&name, to);
            (new_name != name).then(|| (path.clone(), path.with_file_name(new_name)))
        })
        .collect();
    renames.sort_by_key(|(path, _)| std::cmp::Reverse(path.components().count()));
    for (old, new) in renames {
        summary.paths_renamed += 1;
        if !options.dry_run {
            fs::rename(&old, &new)
                .map_err(|error| format!("cannot rename {} to {}: {error}", old.display(), new.display()))?;
        }
    }
    Ok(summary)
}
