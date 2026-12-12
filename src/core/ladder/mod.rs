//! ladder/mod.rs — the rungs of the Power-of-2 ladder that harbor enforces.
//!
//! The card is `openOODA/openOODA/cards/rules.md`. The page ladder (rung 32
//! pages, rung 128 characters per line, rung 256 lines per file, rung 16
//! entries per directory) lives in `cmd/verify.rs`; the rungs that need to
//! read a page are here.
pub mod hygiene;
pub mod lex;
pub mod links;
pub mod parse;
pub mod repo_meta;
pub mod shape;

#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

/// rung 8 — at most 8 parameters per function.
pub const MAX_PARAMS: usize = 8;
/// rung 16 — at most 16 functions per page.
pub const MAX_FUNCTIONS: usize = 16;
/// rung 32 — at most 32 characters per identifier or page filename.
pub const MAX_IDENT: usize = 32;
/// rung 64 — at most 64 code lines per function.
pub const MAX_FN_LINES: usize = 64;
/// rung 128 — at most 128 characters per line.
pub const MAX_LINE: usize = 128;

/// Every violation of the rungs that read a page, plus the link and metadata checks.
pub fn check(root: &Path, pages: &[PathBuf]) -> Vec<String> {
    let mut problems: Vec<String> = links::check(root);
    problems.extend(repo_meta::check(root));
    for page in pages {
        let name = match page.file_name().and_then(|n| n.to_str()) {
            Some(name) => name.to_string(),
            None => continue,
        };
        let label = match page.strip_prefix(root) {
            Ok(rel) => rel.display().to_string(),
            Err(_) => name.clone(),
        };
        if name.len() > MAX_IDENT {
            problems.push(format!(
                "{}: page filename is {} characters (max {})",
                label,
                name.len(),
                MAX_IDENT
            ));
        }
        let text = match std::fs::read_to_string(page) {
            Ok(text) => text,
            Err(err) => {
                problems.push(format!("{}: {}", label, err));
                continue;
            }
        };
        problems.extend(shape::check_page(&text, &label));
    }
    problems
}
