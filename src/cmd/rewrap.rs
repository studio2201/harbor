//! rewrap.rs — re-wrap the long lines of an extension.
use std::fs;
use std::path::{Path, PathBuf};

use crate::cmd::CmdError;
use crate::core::suite;
use crate::core::wrap::{wrap_text, LIMIT};

/// The Page Rule: a file must not exceed this many lines.
const MAX_FILE: usize = 256;
use crate::theme;

/// Re-wrap the long lines of one extension, or of the suite.
pub fn run(args: &[String]) -> Result<i32, CmdError> {
    if args.len() > 1 {
        return Err(CmdError::usage("rewrap takes at most one extension"));
    }
    let wanted = args.first().map(|name| name.as_str());
    let extensions = suite::select(wanted)?;
    let mut changed = 0;
    let mut remaining = 0;
    for ext in extensions {
        let root = suite::source_root(ext);
        let mut pages = Vec::new();
        collect(&root, &mut pages);
        for page in pages {
            let text = match fs::read_to_string(&page) {
                Ok(text) => text,
                Err(_) => continue,
            };
            let wrapped = wrap_text(&text, LIMIT);
            if wrapped == text {
                continue;
            }
            if wrapped.lines().count() > MAX_FILE {
                // Re-wrapping would push the file past the Page Rule: it needs a split.
                remaining += 1;
                continue;
            }
            if fs::write(&page, &wrapped).is_err() {
                println!(
                    "{}",
                    theme::fail(&format!("cannot write {}", page.display()))
                );
                continue;
            }
            changed += 1;
        }
        remaining += count_long(&root);
    }
    println!("{}", theme::ok(&format!("re-wrapped {} files", changed)));
    if remaining > 0 {
        println!(
            "{}",
            theme::warn(&format!(
                "{} lines are still too long and need a hand",
                remaining
            ))
        );
    }
    Ok(0)
}

/// Collect the JavaScript pages of a directory.
fn collect(dir: &Path, pages: &mut Vec<PathBuf>) {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(_) => return,
    };
    for entry in entries.filter_map(|e| e.ok()) {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') || name == "dist" || name == "target" {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            collect(&path, pages);
        } else if name.ends_with(".js") {
            pages.push(path);
        }
    }
}

/// The lines that are still longer than the limit.
fn count_long(dir: &Path) -> usize {
    let mut pages = Vec::new();
    collect(dir, &mut pages);
    let mut count = 0;
    for page in pages {
        if let Ok(text) = fs::read_to_string(&page) {
            count += text
                .lines()
                .filter(|line| line.chars().count() > LIMIT)
                .count();
        }
    }
    count
}
