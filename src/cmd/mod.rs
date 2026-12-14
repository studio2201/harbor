//! mod.rs — subcommand dispatch for rig.
pub mod about;
pub mod feedback;
pub mod install;
pub mod pack;
pub mod release;
pub mod rewrap;
pub mod sync;
pub mod verify;

/// A failure with the exit code it should produce.
pub struct CmdError {
    pub code: i32,
    pub message: String,
}

impl CmdError {
    /// A usage error: the command line was wrong.
    pub fn usage(message: &str) -> Self {
        CmdError {
            code: 2,
            message: message.to_string(),
        }
    }

    /// A failure: the command ran but could not finish.
    pub fn fail(message: &str) -> Self {
        CmdError {
            code: 1,
            message: message.to_string(),
        }
    }
}

impl From<String> for CmdError {
    fn from(message: String) -> Self {
        CmdError::fail(&message)
    }
}

/// The commands rig understands.
const HELP: &str = "rig — suite CLI for the studio2201 GNOME extensions

usage:
  rig about                  show the suite inventory
  rig feedback <ext> <title> [body]   file a report on an extension
  rig verify [ext]           run the GJS suite and the shape ladder
  rig pack [ext]             pack an extension with the CI flags
  rig install [ext]          install a packed extension
  rig sync [ext]             fetch and report drift
  rig release <ext> <ver>    bump the version and write the changelog

exit codes: 0 success, 1 failure, 2 bad usage";

/// Route a command line to a subcommand.
pub fn dispatch(args: &[String]) -> Result<i32, CmdError> {
    let command = match args.first() {
        Some(name) => name.as_str(),
        None => {
            println!("{}", HELP);
            return Err(CmdError::usage("no subcommand given"));
        }
    };
    let rest = &args[1..];
    match command {
        "about" => about::run(rest),
        "feedback" => feedback::run(rest),
        "verify" => verify::run(rest),
        "pack" => pack::run(rest),
        "install" => install::run(rest),
        "sync" => sync::run(rest),
        "release" => release::run(rest),
        "rewrap" => rewrap::run(rest),
        "help" | "--help" | "-h" => {
            println!("{}", HELP);
            Ok(0)
        }
        "--version" | "-V" => {
            println!("rig {}", env!("CARGO_PKG_VERSION"));
            Ok(0)
        }
        other if other.starts_with('-') => {
            Err(CmdError::usage(&format!("unknown flag: {}", other)))
        }
        other => Err(CmdError::usage(&format!("unknown subcommand: {}", other))),
    }
}
