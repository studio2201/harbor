//! install.rs — install a packed extension and enable it.
use std::process::Command;

use crate::cmd::CmdError;
use crate::core::dconf;
use crate::core::suite::{self, Extension};
use crate::theme;

/// Install one extension, or the whole suite.
pub fn run(args: &[String]) -> Result<i32, CmdError> {
    if args.len() > 1 {
        return Err(CmdError::usage("install takes at most one extension"));
    }
    let wanted = args.first().map(|name| name.as_str());
    let extensions = suite::select(wanted)?;
    let mut failed = 0;
    for ext in extensions {
        match install(ext) {
            Ok(dir) => println!("{}", theme::ok(&format!("{}: {}", ext.name, dir.display()))),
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

/// Install one extension into the GNOME Shell extensions directory.
fn install(ext: &Extension) -> Result<std::path::PathBuf, String> {
    let zip = suite::zip_path(ext);
    if !zip.is_file() {
        return Err(format!("no packed zip at {}", zip.display()));
    }
    let sha = zip.with_extension("zip.sha256");
    if sha.is_file() {
        let dir = zip.parent().ok_or("zip has no parent")?;
        let out = Command::new("sha256sum")
            .arg("-c")
            .arg(&sha)
            .current_dir(dir)
            .output()
            .map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(format!("sha256 mismatch for {}", zip.display()));
        }
    }
    let dir = suite::installed_dir(ext);
    // A stale file from an older layout would shadow the new one, so the
    // directory is emptied before the archive is unpacked.
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
    }
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let out = Command::new("unzip")
        .arg("-o")
        .arg("-q")
        .arg(&zip)
        .arg("-d")
        .arg(&dir)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err("unzip failed".to_string());
    }
    let schemas = dir.join("schemas");
    if schemas.is_dir() {
        let out = Command::new("glib-compile-schemas")
            .arg(&schemas)
            .output()
            .map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err("glib-compile-schemas failed".to_string());
        }
    }
    enable(ext)?;
    Ok(dir)
}

/// Put the extension on the enabled list and off the disabled list.
fn enable(ext: &Extension) -> Result<(), String> {
    let mut enabled = dconf::read_list(dconf::ENABLED);
    if !enabled.iter().any(|uuid| uuid == ext.uuid) {
        enabled.push(ext.uuid.to_string());
    }
    dconf::write_list(dconf::ENABLED, &enabled)?;
    let disabled = dconf::read_list(dconf::DISABLED);
    let kept: Vec<String> = disabled
        .into_iter()
        .filter(|uuid| uuid != ext.uuid)
        .collect();
    dconf::write_list(dconf::DISABLED, &kept)?;
    Ok(())
}
