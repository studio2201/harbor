//! repo_meta.rs — repository metadata, README tag, refusal bounds, and suite identity checks.
use std::path::{Path, PathBuf};

use super::{lex, MAX_LINE};
use crate::core::{json, suite};

const COLOR_REL: &str = "shell/ui/settings/color.js";
const NON_LINE_LEN: [&str; 7] = [
    "lines", "files", "js_files", "pages", "dirs", "entries", "visible",
];

/// Run per-repository metadata and refusal-test checks.
pub fn check(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    check_metadata_and_readme(root, &mut out);
    check_refusal_bounds(root, &mut out);
    out
}

fn read_str(path: &Path, label: &str, out: &mut Vec<String>) -> Option<String> {
    std::fs::read_to_string(path)
        .map_err(|e| out.push(format!("{label}: {e}")))
        .ok()
}

fn check_metadata_and_readme(root: &Path, out: &mut Vec<String>) {
    let candidates = [
        root.join("metadata.json"),
        root.join("extension/metadata.json"),
    ];
    let Some(meta_path) = candidates.into_iter().find(|p| p.is_file()) else {
        return;
    };
    let label = meta_path
        .strip_prefix(root)
        .unwrap_or(&meta_path)
        .display()
        .to_string();
    let Some(text) = read_str(&meta_path, &label, out) else {
        return;
    };
    let val = match json::parse(&text) {
        Ok(v) => v,
        Err(e) => {
            out.push(format!("{label}: {e}"));
            return;
        }
    };
    let Some(vname) = val.get("version-name").and_then(json::Value::as_str) else {
        out.push(format!("{label}: missing version-name"));
        return;
    };
    let Some(ver) = val.get("version").and_then(json::Value::as_i64) else {
        out.push(format!("{label}: missing integer version"));
        return;
    };
    match suite::version_int(vname) {
        Ok(want) if ver != want => out.push(format!(
            "{label}: version {ver} does not match version-name {vname} (expected {want})"
        )),
        Err(e) => out.push(format!("{label}: {e}")),
        _ => {}
    }
    let readme = root.join("README.md");
    if readme.is_file() {
        check_readme_tags(&readme, vname, out);
    }
}

fn check_readme_tags(path: &Path, version_name: &str, out: &mut Vec<String>) {
    let Some(text) = read_str(path, "README.md", out) else {
        return;
    };
    let want = format!("v{version_name}");
    let mut found = 0usize;
    for (idx, line) in text.lines().enumerate() {
        for tag in extract_v_tags(line) {
            found += 1;
            if tag != want {
                out.push(format!(
                    "README.md:{}: release tag {tag} does not match {want}",
                    idx + 1
                ));
            }
        }
    }
    if found == 0 {
        out.push(format!("README.md: no {want} release tag found"));
    }
}

fn extract_v_tags(line: &str) -> Vec<String> {
    let bytes = line.as_bytes();
    let (mut tags, mut i) = (Vec::new(), 0usize);
    while i < bytes.len() {
        let prev_ok = i == 0 || !bytes[i - 1].is_ascii_alphanumeric();
        if bytes[i] == b'v' && prev_ok {
            if let Some((end, tag)) = parse_semver(bytes, i) {
                tags.push(tag);
                i = end;
                continue;
            }
        }
        i += 1;
    }
    tags
}

fn parse_semver(bytes: &[u8], start: usize) -> Option<(usize, String)> {
    let mut i = start + 1;
    for part in 0..3 {
        let d_start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        if i == d_start {
            return None;
        }
        if part < 2 {
            if bytes.get(i) != Some(&b'.') {
                return None;
            }
            i += 1;
        }
    }
    if bytes
        .get(i)
        .is_some_and(|b| *b == b'.' || b.is_ascii_digit())
    {
        return None;
    }
    Some((i, String::from_utf8_lossy(&bytes[start..i]).to_string()))
}

fn check_refusal_bounds(root: &Path, out: &mut Vec<String>) {
    let path = root.join("tests/test_refusal.js");
    if !path.is_file() {
        return;
    }
    let Some(text) = read_str(&path, "tests/test_refusal.js", out) else {
        return;
    };
    let masked = lex::mask(&text);
    for (idx, (raw, code)) in text.lines().zip(masked.lines()).enumerate() {
        if let Some(bound) = find_bad_line_bound(raw, code) {
            out.push(format!(
                "tests/test_refusal.js:{}: line-length bound {bound} exceeds max {MAX_LINE}",
                idx + 1
            ));
        }
    }
}

fn find_bad_line_bound(raw: &str, code: &str) -> Option<usize> {
    check_max_line_assign(code)
        .filter(|&n| n > MAX_LINE)
        .or_else(|| check_len_cmp(code).filter(|&n| n > MAX_LINE))
        .or_else(|| check_exceeds_chars(raw).filter(|&n| n > MAX_LINE))
}

fn check_max_line_assign(code: &str) -> Option<usize> {
    let pos = code.find("MAX_LINE")?;
    let before = code[..pos].chars().next_back();
    let after = code[pos + 8..].trim_start();
    if before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') {
        return None;
    }
    let rhs = after.strip_prefix('=')?.trim_start();
    if rhs.starts_with('=') {
        return None;
    }
    take_uint(rhs)
}

fn check_len_cmp(code: &str) -> Option<usize> {
    for (pos, _) in code.match_indices(".length") {
        let bytes = code.as_bytes();
        let mut s = pos;
        while s > 0 && (bytes[s - 1].is_ascii_alphanumeric() || bytes[s - 1] == b'_') {
            s -= 1;
        }
        if NON_LINE_LEN.contains(&&code[s..pos]) {
            continue;
        }
        let rest = code[pos + 7..].trim_start();
        let rhs = rest
            .strip_prefix("<=")
            .or_else(|| rest.strip_prefix('<'))
            .or_else(|| rest.strip_prefix('>'));
        if let Some(n) = rhs.and_then(|r| take_uint(r.trim_start())) {
            if n > MAX_LINE {
                return Some(n);
            }
        }
    }
    None
}

fn check_exceeds_chars(raw: &str) -> Option<usize> {
    let pos = raw.find("exceeds ")?;
    let after = raw[pos + 8..].trim_start();
    let n = take_uint(after)?;
    let digits_len = after.bytes().take_while(|b| b.is_ascii_digit()).count();
    after[digits_len..]
        .trim_start()
        .starts_with("chars")
        .then_some(n)
}

fn take_uint(s: &str) -> Option<usize> {
    let end = s.bytes().take_while(|b| b.is_ascii_digit()).count();
    (end > 0).then(|| s[..end].parse().ok()).flatten()
}

/// Verify `shell/ui/settings/color.js` is byte-for-byte identical across repos that have it.
pub fn check_suite_color_identity(repos: &[PathBuf]) -> Vec<String> {
    let mut out = Vec::new();
    let mut loaded: Vec<(String, Vec<u8>)> = Vec::new();
    for repo in repos {
        let path = repo.join(COLOR_REL);
        if !path.is_file() {
            continue;
        }
        let name = repo
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("repo")
            .to_string();
        match std::fs::read(&path) {
            Ok(bytes) => loaded.push((name, bytes)),
            Err(e) => out.push(format!("{name}: {COLOR_REL}: {e}")),
        }
    }
    if loaded.len() < 2 {
        return out;
    }
    let best = (0..loaded.len())
        .max_by_key(|&i| loaded.iter().filter(|(_, b)| *b == loaded[i].1).count())
        .unwrap_or(0);
    for (name, bytes) in &loaded {
        if *bytes != loaded[best].1 {
            out.push(format!(
                "{name}: {COLOR_REL} differs from {} ({} bytes vs {} bytes)",
                loaded[best].0,
                bytes.len(),
                loaded[best].1.len()
            ));
        }
    }
    out
}
