//! links.rs — rung 1 of the ladder: link count == 1.
//!
//! No symlinks and no hardlinks anywhere in the repository. The `.git`
//! directory is skipped: git owns its own object store and a local clone may
//! hardlink objects into it, which says nothing about the repository content.
use std::os::unix::fs::MetadataExt;
use std::path::Path;

/// Every symlink and hardlink under `root`.
pub fn check(root: &Path) -> Vec<String> {
    let mut problems: Vec<String> = Vec::new();
    walk(root, root, &mut problems);
    problems
}

/// Walk one directory of the tree.
fn walk(root: &Path, dir: &Path, problems: &mut Vec<String>) {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(_) => return,
    };
    for entry in entries.filter_map(|e| e.ok()) {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name == ".git" {
            continue;
        }
        let meta = match std::fs::symlink_metadata(&path) {
            Ok(meta) => meta,
            Err(_) => continue,
        };
        if meta.file_type().is_symlink() {
            problems.push(format!("{}: symlink", label(root, &path)));
            continue;
        }
        if meta.is_dir() {
            walk(root, &path, problems);
        } else if meta.is_file() && meta.nlink() > 1 {
            problems.push(format!(
                "{}: hard link ({} links)",
                label(root, &path),
                meta.nlink()
            ));
        }
    }
}

/// The path of a file relative to the root of the repository.
fn label(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
}
