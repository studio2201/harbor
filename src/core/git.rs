//! git.rs — git invocation for harbor.
use std::path::Path;
use std::process::Command;

/// Run git in a repository and return its trimmed stdout.
pub fn run(repo: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .current_dir(repo)
        .args(args)
        .output()
        .map_err(|e| format!("git {}: {}", args.join(" "), e))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() {
            format!("git {} failed", args.join(" "))
        } else {
            err
        });
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// The checked out branch name.
pub fn branch(repo: &Path) -> Result<String, String> {
    run(repo, &["rev-parse", "--abbrev-ref", "HEAD"])
}

/// The short head commit.
pub fn head(repo: &Path) -> Result<String, String> {
    run(repo, &["rev-parse", "--short", "HEAD"])
}

/// How far the branch is from origin/master: commits ahead and behind.
pub fn drift(repo: &Path) -> Result<(usize, usize), String> {
    let out = run(
        repo,
        &[
            "rev-list",
            "--left-right",
            "--count",
            "origin/master...HEAD",
        ],
    )?;
    let mut parts = out.split_whitespace();
    let behind = parts.next().unwrap_or("0").parse().unwrap_or(0);
    let ahead = parts.next().unwrap_or("0").parse().unwrap_or(0);
    Ok((ahead, behind))
}

/// Fetch every ref and tag.
pub fn fetch(repo: &Path) -> Result<String, String> {
    run(repo, &["fetch", "--all", "--tags", "--prune"])
}

/// Whether the working tree is clean.
pub fn is_clean(repo: &Path) -> Result<bool, String> {
    Ok(run(repo, &["status", "--porcelain"])?.is_empty())
}
