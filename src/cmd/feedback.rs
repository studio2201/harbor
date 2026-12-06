//! feedback.rs — dispatch a report to the right extension repository.
use std::process::Command;

use crate::cmd::CmdError;
use crate::core::suite;
use crate::theme;

/// File a report against one extension repository.
pub fn run(args: &[String]) -> Result<i32, CmdError> {
    if args.len() < 2 {
        return Err(CmdError::usage("feedback needs <extension> <title> [body]"));
    }
    let ext = suite::find(&args[0])
        .ok_or_else(|| CmdError::usage(&format!("unknown extension: {}", args[0])))?;
    let title = args[1].clone();
    let body = match args.get(2) {
        Some(text) => text.clone(),
        None => default_body(ext.name),
    };
    let repo = format!("studio2201/{}", ext.name);
    let status = Command::new("gh")
        .args([
            "issue", "create", "--repo", &repo, "--title", &title, "--body", &body,
        ])
        .status()
        .map_err(|e| CmdError::fail(&format!("gh: {}", e)))?;
    if status.success() {
        println!("{}", theme::ok(&format!("report filed on {}", repo)));
        Ok(0)
    } else {
        Err(CmdError::fail(&format!(
            "gh issue create failed for {}",
            repo
        )))
    }
}

/// The body used when the caller gives none.
fn default_body(name: &str) -> String {
    format!(
        "## What happened\n\n## What was expected\n\n## Steps\n\n1. \n\n## Environment\n\n- Studio 2201: {} ",
        name
    )
}
