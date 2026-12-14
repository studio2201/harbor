//! pack.rs — pack an extension with the flags the CI uses.
use std::path::Path;
use std::process::Command;

use crate::cmd::CmdError;
use crate::core::suite::{self, Extension};
use crate::theme;

/// Pack one extension, or the whole suite.
pub fn run(args: &[String]) -> Result<i32, CmdError> {
    if args.len() > 1 {
        return Err(CmdError::usage("pack takes at most one extension"));
    }
    let wanted = args.first().map(|name| name.as_str());
    let extensions = suite::select(wanted)?;
    let mut failed = 0;
    for ext in extensions {
        match pack(ext) {
            Ok(zip) => println!("{}", theme::ok(&format!("{}: {}", ext.name, zip.display()))),
            Err(err) => {
                failed += 1;
                println!("{}", theme::fail(&format!("{}: {}", ext.name, err)));
            }
        }
    }
    if failed > 0 {
        return Ok(1);
    }
    Ok(0)
}

/// Pack one extension and return the zip it produced.
fn pack(ext: &Extension) -> Result<std::path::PathBuf, String> {
    if suite::has_makefile(ext) {
        let repo = suite::repo_path(ext);
        let out = Command::new("make")
            .arg("pack")
            .current_dir(&repo)
            .output()
            .map_err(|e| e.to_string())?;
        if !out.status.success() {
            let text = String::from_utf8_lossy(&out.stderr);
            return Err(text
                .lines()
                .last()
                .unwrap_or("make pack failed")
                .trim()
                .to_string());
        }
        let zip = suite::zip_path(ext);
        write_sha256(&zip)?;
        return Ok(zip);
    }
    let root = suite::pack_root(ext);
    if !root.join("metadata.json").is_file() {
        return Err(format!("no metadata.json in {}", root.display()));
    }
    let schema = suite::schema_path(ext).ok_or_else(|| format!("no schema for {}", ext.name))?;
    let dist = suite::repo_path(ext).join("dist");
    let mut command = Command::new("gnome-extensions");
    command
        .arg("pack")
        .arg(&root)
        .arg("--force")
        .arg(format!("--out-dir={}", dist.display()))
        .arg(format!("--schema={}", schema.display()));
    for dir in source_dirs(&root) {
        command.arg(format!("--extra-source={}", dir));
    }
    let out = command.output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        let text = String::from_utf8_lossy(&out.stderr);
        return Err(text
            .lines()
            .last()
            .unwrap_or("pack failed")
            .trim()
            .to_string());
    }
    let zip = suite::zip_path(ext);
    write_sha256(&zip)?;
    Ok(zip)
}

/// Write <zip>.sha256 beside the packed archive.
fn write_sha256(zip: &Path) -> Result<(), String> {
    let dir = zip.parent().ok_or("zip has no parent")?;
    let name = zip
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("bad zip name")?;
    let out = Command::new("sha256sum")
        .arg(name)
        .current_dir(dir)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err("sha256sum failed".to_string());
    }
    let sha_path = zip.with_extension("zip.sha256");
    std::fs::write(&sha_path, &out.stdout).map_err(|e| e.to_string())
}

/// The directories of the pack root that belong in the archive.
fn source_dirs(root: &Path) -> Vec<String> {
    let mut dirs = Vec::new();
    let entries = match std::fs::read_dir(root) {
        Ok(entries) => entries,
        Err(_) => return dirs,
    };
    for entry in entries.filter_map(|e| e.ok()) {
        let name = entry.file_name().to_string_lossy().to_string();
        if entry.path().is_dir() && name != "schemas" {
            dirs.push(name);
        }
    }
    dirs.sort();
    dirs
}
