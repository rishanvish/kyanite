//! Builds the "asset file not found" error, with the closest existing file names.

use std::path::Path;

use kyanite_core::{KyError, codes};

use super::AssetPath;

/// At most this many directory entries are compared, to keep the error cheap.
const MAX_SCANNED_ENTRIES: usize = 1024;
/// At most this many names are suggested.
const MAX_SUGGESTIONS: usize = 3;

/// `KY2001` error for `path` (resolved to `full_path`), naming close existing files when cheap.
pub(crate) fn missing_file_error(path: &AssetPath, full_path: &Path) -> KyError {
    let detail = format!("`{path}` does not exist (looked for `{}`)", full_path.display());
    let Some(folder) = full_path.parent() else {
        return KyError::new(&codes::assets::ASSET_FILE_NOT_FOUND, detail);
    };
    let Ok(entries) = std::fs::read_dir(folder) else {
        return KyError::new(
            &codes::assets::ASSET_FILE_NOT_FOUND,
            format!("{detail}; the folder does not exist"),
        )
        .with_fix(format!("Create the folder `{}` or fix the folder part of the path.", folder.display()));
    };
    let wanted = path.file_name().to_lowercase();
    let mut scored: Vec<(usize, String)> = entries
        .take(MAX_SCANNED_ENTRIES)
        .filter_map(Result::ok)
        .filter_map(|entry| entry.file_name().into_string().ok())
        .map(|name| (edit_distance(&wanted, &name.to_lowercase()), name))
        .filter(|(distance, _)| *distance <= (wanted.chars().count() / 3).max(2))
        .collect();
    scored.sort();
    if scored.is_empty() {
        return KyError::new(&codes::assets::ASSET_FILE_NOT_FOUND, detail);
    }
    let folder_prefix =
        path.as_str().rsplit_once('/').map(|(folder, _)| format!("{folder}/")).unwrap_or_default();
    let names: Vec<String> = scored
        .into_iter()
        .take(MAX_SUGGESTIONS)
        .map(|(_, name)| format!("`{folder_prefix}{name}`"))
        .collect();
    KyError::new(&codes::assets::ASSET_FILE_NOT_FOUND, detail)
        .with_fix(format!("Did you mean {}? Asset paths are case-sensitive.", names.join(" or ")))
}

/// Levenshtein distance between two short strings.
fn edit_distance(left: &str, right: &str) -> usize {
    let right: Vec<char> = right.chars().collect();
    let mut previous: Vec<usize> = (0..=right.len()).collect();
    let mut current = vec![0; right.len() + 1];
    for (row, left_char) in left.chars().enumerate() {
        current[0] = row + 1;
        for (column, right_char) in right.iter().enumerate() {
            let substitution = previous[column] + usize::from(left_char != *right_char);
            current[column + 1] = substitution.min(previous[column + 1] + 1).min(current[column] + 1);
        }
        std::mem::swap(&mut previous, &mut current);
    }
    previous[right.len()]
}

#[cfg(test)]
mod tests {
    use super::edit_distance;

    #[test]
    fn distance_counts_edits() {
        assert_eq!(edit_distance("ship.glb", "ship.glb"), 0);
        assert_eq!(edit_distance("shp.glb", "ship.glb"), 1);
        assert_eq!(edit_distance("player.txt", "Player.txt".to_lowercase().as_str()), 0);
    }
}
