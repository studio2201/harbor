//! test_refusal.rs — harbor must refuse what it cannot do, and say why.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use harbor_cli::cmd::verify;

fn temp_dir(name: &str) -> PathBuf {
    let base = std::env::temp_dir().join(format!("harbor-refusal-{}-{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).expect("create temp dir");
    base
}

fn harbor() -> Command {
    Command::new(env!("CARGO_BIN_EXE_harbor"))
}

fn write(path: &Path, text: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent");
    }
    fs::write(path, text).expect("write fixture");
}

#[test]
fn an_unknown_flag_exits_two() {
    let out = harbor()
        .arg("--unknown-flag-zzz")
        .output()
        .expect("run harbor");
    assert_eq!(out.status.code(), Some(2), "unknown flags must exit 2");
}

#[test]
fn an_unknown_subcommand_exits_two() {
    let out = harbor().arg("nonsense").output().expect("run harbor");
    assert_eq!(
        out.status.code(),
        Some(2),
        "unknown subcommands must exit 2"
    );
}

#[test]
fn too_many_arguments_exit_two() {
    let out = harbor()
        .args(["about", "extra"])
        .output()
        .expect("run harbor");
    assert_eq!(out.status.code(), Some(2), "extra arguments must exit 2");
}

#[test]
fn a_missing_extension_is_refused() {
    let out = harbor()
        .args(["install", "nosuchextension"])
        .output()
        .expect("run harbor");
    assert_eq!(
        out.status.code(),
        Some(1),
        "a missing extension must exit 1"
    );
    let text = String::from_utf8_lossy(&out.stderr);
    assert!(text.contains("unknown extension"), "the error must say why");
}

#[test]
fn a_bad_version_is_refused() {
    let out = harbor()
        .args(["release", "coral", "not-a-version"])
        .output()
        .expect("run harbor");
    assert_eq!(out.status.code(), Some(1), "a bad version must exit 1");
}

#[test]
fn the_gate_names_the_rule_and_the_file() {
    let repo = temp_dir("repo");
    let long = format!("// {}\n{}", "x".repeat(200), "y".repeat(200));
    write(&repo.join("extension/big.js"), &long);
    for index in 0..9 {
        write(&repo.join(format!("extension/d{}.js", index)), &long);
    }
    let problems = verify::check_repo(&repo);
    let text = problems.join("\n");
    assert!(
        text.contains("characters (max 128)"),
        "the gate must report the line length rule: {}",
        text
    );
    assert!(
        text.contains("big.js"),
        "the gate must name the offending file: {}",
        text
    );
    assert!(
        text.contains("visible entries (max 8)"),
        "the gate must report the directory rule: {}",
        text
    );
    assert!(
        text.contains("tests/ has"),
        "the gate must report the test file rule: {}",
        text
    );
    let _ = fs::remove_dir_all(&repo);
}

#[test]
fn the_gate_refuses_a_repository_without_tests() {
    let repo = temp_dir("bare");
    write(&repo.join("extension/one.js"), &"// ok\n".repeat(20));
    let problems = verify::check_repo(&repo);
    let text = problems.join("\n");
    assert!(
        text.contains("tests/ is missing"),
        "the gate must say: {}",
        text
    );
    let _ = fs::remove_dir_all(&repo);
}

#[test]
fn json_parsing_fails_closed() {
    use harbor_cli::core::json;
    assert!(json::parse("{").is_err(), "a truncated document must fail");
    assert!(
        json::parse("{\"a\": }").is_err(),
        "a missing value must fail"
    );
    assert!(json::parse("[1, 2").is_err(), "an unclosed array must fail");
    assert!(
        json::parse("{} trailing").is_err(),
        "trailing data must fail"
    );
    assert!(
        json::parse("{\"a\": 1}").is_ok(),
        "a valid document must parse"
    );
}
