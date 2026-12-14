//! verify.rs — the per-repository gate: the GJS suite and the shape ladder.
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::cmd::CmdError;
use crate::core::ladder::{repo_meta, MAX_LINE};
use crate::core::suite::{self, Extension};
use crate::theme;

const MAX_PAGES: usize = 32;
const MAX_DIR: usize = 8;
const MAX_FILE: usize = 256;
const MIN_FILE: usize = 16;
const TEST_FILES: usize = 2;

/// Run the gate over the suite, or over one extension.
pub fn run(args: &[String]) -> Result<i32, CmdError> {
    if args.len() > 1 {
        return Err(CmdError::usage("verify takes at most one extension"));
    }
    let wanted = args.first().map(|name| name.as_str());
    let extensions = suite::select(wanted)?;
    let mut failed = 0;
    for ext in &extensions {
        let problems = check(ext);
        if problems.is_empty() {
            println!("{}", theme::ok(&format!("{}: all checks passed", ext.name)));
        } else {
            failed += 1;
            println!(
                "{}",
                theme::fail(&format!("{}: {} problems", ext.name, problems.len()))
            );
            for problem in problems {
                println!("    {}", problem);
            }
        }
    }
    if args.is_empty() {
        let repos: Vec<PathBuf> = extensions.iter().map(|e| suite::repo_path(e)).collect();
        let color_problems = repo_meta::check_suite_color_identity(&repos);
        if !color_problems.is_empty() {
            failed += 1;
            println!(
                "{}",
                theme::fail(&format!(
                    "suite color identity: {} problems",
                    color_problems.len()
                ))
            );
            for problem in color_problems {
                println!("    {}", problem);
            }
        }
    }
    if failed > 0 {
        return Ok(1);
    }
    Ok(0)
}

/// Every problem found in one repository.
fn check(ext: &Extension) -> Vec<String> {
    let mut problems = check_repo(&suite::repo_path(ext));
    if let Ok(meta) = suite::read_meta(ext) {
        if !meta.shell_version.iter().any(|v| v == "51") {
            problems.push("metadata.json: shell-version missing 51".to_string());
        }
    }
    if let Some(mp) = suite::metadata_path(ext) {
        if let Ok(txt) = std::fs::read_to_string(&mp) {
            let want = format!("https://github.com/{}", ext.repo);
            if !txt.contains(&want) {
                problems.push(format!("metadata.json: url missing {want}"));
            }
        }
    }
    let ci = suite::repo_path(ext).join(".github/workflows/ci.yml");
    if let Ok(txt) = std::fs::read_to_string(&ci) {
        if !txt.contains("master") {
            problems.push("ci.yml: missing master branch trigger".to_string());
        }
    }
    problems
}

/// Every problem found in a repository directory.
pub fn check_repo(repo: &Path) -> Vec<String> {
    let mut problems = Vec::new();
    if !repo.is_dir() {
        problems.push(format!("no repository at {}", repo.display()));
        return problems;
    }
    problems.extend(run_suites(repo));
    problems.extend(ladder(repo));
    problems
}

/// Run every GJS test file of a repository.
fn run_suites(repo: &Path) -> Vec<String> {
    let mut problems = Vec::new();
    let tests = repo.join("tests");
    let mut files: Vec<PathBuf> = match std::fs::read_dir(&tests) {
        Ok(entries) => entries
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.path())
            .filter(|path| path.extension().map(|e| e == "js").unwrap_or(false))
            .collect(),
        Err(_) => {
            problems.push("tests/ is missing".to_string());
            return problems;
        }
    };
    files.sort();
    for file in files {
        let name = match file.file_name().and_then(|n| n.to_str()) {
            Some(name) => name.to_string(),
            None => continue,
        };
        match Command::new("gjs")
            .arg("-m")
            .arg(format!("tests/{}", name))
            .current_dir(repo)
            .output()
        {
            Ok(out) => {
                if !out.status.success() {
                    let text = String::from_utf8_lossy(&out.stderr);
                    problems.push(format!("{} failed: {}", name, first_line(&text)));
                }
            }
            Err(err) => problems.push(format!("{}: {}", name, err)),
        }
    }
    problems
}

/// The most telling line of a failure message.
fn first_line(text: &str) -> String {
    match text.lines().find(|line| line.contains("Error")) {
        Some(line) => line.trim().to_string(),
        None => text
            .lines()
            .find(|line| !line.trim().is_empty())
            .unwrap_or("failed")
            .trim()
            .to_string(),
    }
}

/// The shape ladder: pages, line length, file length, directory density, tests.
fn ladder(repo: &Path) -> Vec<String> {
    let mut problems = Vec::new();
    let mut pages = Vec::new();
    let mut dirs = Vec::new();
    collect(repo, &mut pages, &mut dirs);

    if pages.len() > MAX_PAGES {
        problems.push(format!(
            "{} pages exceeds the limit of {}",
            pages.len(),
            MAX_PAGES
        ));
    }
    for dir in dirs {
        let visible = visible_entries(&dir);
        if visible > MAX_DIR {
            problems.push(format!(
                "{} has {} visible entries (max {})",
                dir.display(),
                visible,
                MAX_DIR
            ));
        }
    }
    for page in &pages {
        let text = match std::fs::read_to_string(page) {
            Ok(text) => text,
            Err(err) => {
                problems.push(format!("{}: {}", page.display(), err));
                continue;
            }
        };
        let lines = text.lines().count();
        if !(MIN_FILE..=MAX_FILE).contains(&lines) {
            problems.push(format!(
                "{} has {} lines ({}..={})",
                page.display(),
                lines,
                MIN_FILE,
                MAX_FILE
            ));
        }
        for (number, line) in text.lines().enumerate() {
            if line.chars().count() > MAX_LINE {
                problems.push(format!(
                    "{}:{} is {} characters (max {})",
                    page.display(),
                    number + 1,
                    line.chars().count(),
                    MAX_LINE
                ));
            }
        }
    }
    problems.extend(crate::core::ladder::check(repo, &pages));
    let tests = match std::fs::read_dir(repo.join("tests")) {
        Ok(entries) => entries.filter_map(|e| e.ok()).count(),
        Err(_) => 0,
    };
    if tests != TEST_FILES {
        problems.push(format!("tests/ has {} files (want {})", tests, TEST_FILES));
    }
    problems
}

/// Collect the JavaScript pages and the directories of a repository.
fn collect(dir: &Path, pages: &mut Vec<PathBuf>, dirs: &mut Vec<PathBuf>) {
    dirs.push(dir.to_path_buf());
    let entries = match std::fs::read_dir(dir) {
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
            collect(&path, pages, dirs);
        } else if name.ends_with(".js") {
            pages.push(path);
        }
    }
}

/// The visible entries of a directory, ignoring build output.
fn visible_entries(dir: &Path) -> usize {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(_) => return 0,
    };
    entries
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().to_string())
        .filter(|name| !name.starts_with('.') && name != "dist" && name != "target")
        .count()
}
