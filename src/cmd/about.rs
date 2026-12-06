//! about.rs — the suite inventory.
use crate::cmd::CmdError;
use crate::core::suite::{self, Extension};
use crate::theme;

/// Show what the suite is made of and how it is installed.
pub fn run(args: &[String]) -> Result<i32, CmdError> {
    if !args.is_empty() {
        return Err(CmdError::usage("about takes no arguments"));
    }
    let shell = suite::shell_major();
    println!("{}", theme::head("harbor — studio2201 GNOME suite"));
    println!(
        "{}",
        theme::note(&format!(
            "running GNOME Shell: {}",
            shell
                .map(|v| v.to_string())
                .unwrap_or_else(|| "unknown".into())
        ))
    );
    for ext in suite::SUITE.iter() {
        show(ext, shell);
    }
    Ok(0)
}

/// Print one extension of the suite.
fn show(ext: &Extension, shell: Option<u32>) {
    let repo = suite::repo_path(ext);
    let state = if suite::is_installed(ext) {
        theme::ok("installed")
    } else {
        theme::warn("missing")
    };
    println!("{}", theme::head(ext.name));
    println!("  uuid     {}", ext.uuid);
    println!("  repo     {}", repo.display());
    match suite::read_meta(ext) {
        Ok(meta) => {
            println!("  version  {} ({})", meta.version_name, meta.version);
            println!("  shell    {}", meta.shell_version.join(", "));
            if let Some(major) = shell {
                let declared = meta.shell_version.iter().any(|v| v == &major.to_string());
                if !declared {
                    println!(
                        "  {}",
                        theme::warn(&format!(
                            "running GNOME {} is not in the declared shell-version",
                            major
                        ))
                    );
                }
            }
        }
        Err(err) => println!("  version  {}", theme::fail(&err)),
    }
    println!("  state    {}", state);
}
