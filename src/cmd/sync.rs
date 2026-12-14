//! sync.rs — fetch the repositories and report where they stand.
use crate::cmd::CmdError;
use crate::core::git;
use crate::core::suite::{self, Extension};
use crate::theme;

/// Report the drift of one extension, or of the suite.
pub fn run(args: &[String]) -> Result<i32, CmdError> {
    if args.len() > 1 {
        return Err(CmdError::usage("sync takes at most one extension"));
    }
    let wanted = args.first().map(|name| name.as_str());
    let extensions = suite::select(wanted)?;
    for ext in extensions {
        report(ext);
    }
    Ok(0)
}

/// Fetch one repository and print where it stands.
fn report(ext: &Extension) {
    let repo = suite::repo_path(ext);
    println!("{}", theme::head(ext.name));
    if !repo.is_dir() {
        println!(
            "    {}",
            theme::fail(&format!("no repository at {}", repo.display()))
        );
        return;
    }
    match git::fetch(&repo) {
        Ok(_) => println!("    {}", theme::note("fetched")),
        Err(err) => println!("    {}", theme::warn(&format!("fetch failed: {}", err))),
    }
    let branch = git::branch(&repo).unwrap_or_else(|_| "?".to_string());
    println!("    branch  {}", branch);
    match git::drift(&repo) {
        Ok((ahead, behind)) => {
            let mark = if ahead == 0 && behind == 0 {
                theme::ok("in sync with origin/master")
            } else {
                theme::warn(&format!("{} ahead, {} behind origin/master", ahead, behind))
            };
            println!("    drift   {}", mark);
        }
        Err(err) => println!("    drift   {}", theme::warn(&err)),
    }
    match git::is_clean(&repo) {
        Ok(true) => println!("    tree    {}", theme::note("clean")),
        Ok(false) => println!("    tree    {}", theme::warn("uncommitted changes")),
        Err(err) => println!("    tree    {}", theme::warn(&err)),
    }
}
