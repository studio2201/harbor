//! release.rs — bump the version of an extension and write its changelog.
use std::fs;

use crate::cmd::CmdError;
use crate::core::json::{self, Value};
use crate::core::suite;
use crate::theme;

/// Bump one extension to a new version.
pub fn run(args: &[String]) -> Result<i32, CmdError> {
    if args.len() != 2 {
        return Err(CmdError::usage("release needs <extension> <version>"));
    }
    let ext = suite::find(&args[0])
        .ok_or_else(|| CmdError::usage(&format!("unknown extension: {}", args[0])))?;
    let version = args[1].clone();
    let number = suite::version_int(&version)?;
    let path = suite::metadata_path(ext)
        .ok_or_else(|| CmdError::fail(&format!("{}: no metadata.json", ext.name)))?;
    let text = fs::read_to_string(&path).map_err(|e| CmdError::fail(&e.to_string()))?;
    let mut value = json::parse(&text).map_err(|e| CmdError::fail(&e))?;
    value.set("version-name", Value::Str(version.clone()));
    value.set("version", Value::Num(number as f64));
    let written = json::to_pretty(&value, 4);
    fs::write(&path, format!("{}\n", written)).map_err(|e| CmdError::fail(&e.to_string()))?;
    changelog(ext.name, &version)?;
    println!(
        "{}",
        theme::ok(&format!("{}: version {} ({})", ext.name, version, number))
    );
    println!("    tag v{}", version);
    Ok(0)
}

/// Add a release section to the changelog of an extension.
fn changelog(name: &str, version: &str) -> Result<(), String> {
    let path = suite::projects_root()
        .join(suite::find(name).map(|e| e.repo).unwrap_or(""))
        .join("CHANGES.md");
    let header = format!(
        "## [{}] — unreleased\n\n### Changed\n- version bump\n",
        version
    );
    if path.is_file() {
        let text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
        let mut out = String::new();
        let mut inserted = false;
        for line in text.lines() {
            if !inserted && line.starts_with("## [") {
                out.push_str(&header);
                out.push('\n');
                inserted = true;
            }
            out.push_str(line);
            out.push('\n');
        }
        if !inserted {
            out.push_str(&header);
        }
        fs::write(&path, out).map_err(|e| e.to_string())?;
    } else {
        // A repository without a changelog keeps its root within the ladder;
        // the release notes come from the GitHub release instead.
        println!(
            "{}",
            theme::note("no CHANGES.md here; the release notes come from the GitHub release")
        );
        println!(
            "{}",
            theme::note(&format!("changelog entry for {} {}:", name, version))
        );
        println!("{}", header.trim_end());
    }
    Ok(())
}
