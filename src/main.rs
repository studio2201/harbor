//! main.rs — rig entry point; subcommand dispatch only.
use std::process::exit;

use rig_cli::cmd;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match cmd::dispatch(&args) {
        Ok(code) => exit(code),
        Err(err) => {
            eprintln!("error: {}", err.message);
            exit(err.code);
        }
    }
}
