//! Renames a temporary mini workspace and checks that no trace of the old name remains.

use std::fs;
use std::path::{Path, PathBuf};

use rename_engine::{NameVariants, RenameOptions, rename_tree};

fn temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rename-engine-{label}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn contains_old_name(dir: &Path) -> bool {
    fs::read_dir(dir).unwrap().flatten().any(|entry| {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_lowercase();
        name.contains("kyanite")
            || if path.is_dir() {
                contains_old_name(&path)
            } else {
                fs::read_to_string(&path).map(|text| text.to_lowercase().contains("kyanite")).unwrap_or(false)
            }
    })
}

#[test]
fn renames_contents_and_paths() {
    let root = temp_dir("full");
    write(&root.join("ENGINE_NAME"), "kyanite\n");
    write(
        &root.join("Cargo.toml"),
        "[workspace]\nmembers = [\"crates/kyanite_core\"]\n[workspace.dependencies]\nkyanite_core = { path = \"crates/kyanite_core\" }\n",
    );
    write(&root.join("crates/kyanite_core/Cargo.toml"), "[package]\nname = \"kyanite_core\"\n");
    write(&root.join("crates/kyanite_core/src/lib.rs"), "//! Kyanite core. Env: KYANITE_LOG\n");
    write(&root.join("android/AndroidManifest.xml"), "<manifest package=\"org.kyanite.player\"/>");
    write(&root.join("target/kyanite.bin"), "build output is skipped");

    let from = NameVariants::new("kyanite").unwrap();
    let to = NameVariants::new("polyrune").unwrap();
    let summary = rename_tree(&root, &from, &to, &RenameOptions::default()).unwrap();

    assert!(summary.files_edited >= 5);
    assert!(root.join("crates/polyrune_core/src/lib.rs").is_file());
    let lib = fs::read_to_string(root.join("crates/polyrune_core/src/lib.rs")).unwrap();
    assert_eq!(lib, "//! Polyrune core. Env: POLYRUNE_LOG\n");
    fs::remove_dir_all(root.join("target")).unwrap();
    assert!(!contains_old_name(&root), "old name still present");
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn dry_run_changes_nothing() {
    let root = temp_dir("dry");
    write(&root.join("crates/kyanite_app/src/lib.rs"), "kyanite");
    let from = NameVariants::new("kyanite").unwrap();
    let to = NameVariants::new("polyrune").unwrap();
    let summary = rename_tree(&root, &from, &to, &RenameOptions { dry_run: true }).unwrap();
    assert_eq!(summary, rename_engine::RenameSummary { files_edited: 1, paths_renamed: 1 });
    assert!(root.join("crates/kyanite_app/src/lib.rs").is_file());
    fs::remove_dir_all(&root).unwrap();
}
