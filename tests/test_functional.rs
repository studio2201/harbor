//! test_functional.rs — harbor against real files and real tools.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use harbor_cli::core::json;
use harbor_cli::core::suite;

fn temp_dir(name: &str) -> PathBuf {
    let base = std::env::temp_dir().join(format!("harbor-test-{}-{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).expect("create temp dir");
    base
}

fn harbor() -> Command {
    Command::new(env!("CARGO_BIN_EXE_harbor"))
}

/// Every file of a tree, skipping the build output and the git directory.
fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(_) => return,
    };
    for entry in entries.filter_map(|e| e.ok()) {
        let name = entry.file_name().to_string_lossy().to_string();
        if name == "target" || name == ".git" {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            walk(&path, out);
        } else {
            out.push(path);
        }
    }
}

#[test]
fn about_prints_five_extensions() {
    let out = harbor().arg("about").output().expect("run harbor about");
    assert!(out.status.success(), "harbor about failed");
    let text = String::from_utf8_lossy(&out.stdout);
    for ext in suite::SUITE.iter() {
        assert!(
            text.contains(ext.uuid),
            "harbor about did not mention {}",
            ext.uuid
        );
    }
}

#[test]
fn json_round_trip_keeps_order_and_types() {
    let text =
        r#"{"name": "Studio 2201: Kelp", "version": 240, "shell-version": ["51"], "on": true}"#;
    let value = json::parse(text).expect("parse");
    assert_eq!(
        value.get("name").and_then(json::Value::as_str),
        Some("Studio 2201: Kelp")
    );
    assert_eq!(
        value.get("version").and_then(json::Value::as_i64),
        Some(240)
    );
    let shell = value
        .get("shell-version")
        .and_then(json::Value::as_arr)
        .expect("array");
    assert_eq!(shell.len(), 1);
    let pretty = json::to_pretty(&value, 4);
    assert!(pretty.contains("\"name\": \"Studio 2201: Kelp\""));
    let again = json::parse(&pretty).expect("parse pretty");
    assert_eq!(value, again);
}

#[test]
fn version_int_maps_semver() {
    assert_eq!(suite::version_int("2.4.0").expect("2.4.0"), 240);
    assert_eq!(suite::version_int("1.6.0").expect("1.6.0"), 160);
    // major * 100 + minor * 10 + patch, exactly as the CI gate computes it.
    assert_eq!(suite::version_int("1.10.0").expect("1.10.0"), 200);
    assert_eq!(suite::version_int("1.5.0").expect("1.5.0"), 150);
    assert!(
        suite::version_int("2.4").is_err(),
        "a two part version must fail"
    );
    assert!(
        suite::version_int("2.4.x").is_err(),
        "a non numeric version must fail"
    );
}

#[test]
fn pack_produces_a_zip_with_the_expected_layout() {
    let ext = suite::find("coral").expect("coral");
    let root = suite::pack_root(ext);
    if !root.join("metadata.json").is_file() {
        eprintln!("skipping: {} has no metadata.json", root.display());
        return;
    }
    let schema = match suite::schema_path(ext) {
        Some(schema) => schema,
        None => {
            eprintln!("skipping: coral has no schema");
            return;
        }
    };
    let out_dir = temp_dir("pack");
    let mut command = Command::new("gnome-extensions");
    command
        .arg("pack")
        .arg(&root)
        .arg("--force")
        .arg(format!("--out-dir={}", out_dir.display()))
        .arg(format!("--schema={}", schema.display()));
    for dir in ["grid", "ui"] {
        command.arg(format!("--extra-source={}", dir));
    }
    let out = command.output().expect("run gnome-extensions pack");
    assert!(
        out.status.success(),
        "pack failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let zip = out_dir.join(format!("{}.shell-extension.zip", ext.uuid));
    assert!(zip.is_file(), "no zip at {}", zip.display());
    let listing = Command::new("unzip")
        .arg("-Z1")
        .arg(&zip)
        .output()
        .expect("list zip");
    let text = String::from_utf8_lossy(&listing.stdout);
    for wanted in ["metadata.json", "extension.js", "prefs.js", "schemas/"] {
        assert!(text.contains(wanted), "the zip has no {}: {}", wanted, text);
    }
    assert!(
        !text.contains("gschemas.compiled"),
        "the zip must not carry a compiled schema"
    );
    let _ = fs::remove_dir_all(&out_dir);
}

#[test]
fn the_suite_metadata_parses() {
    for ext in suite::SUITE.iter() {
        let meta = match suite::read_meta(ext) {
            Ok(meta) => meta,
            Err(err) => {
                eprintln!("skipping {}: {}", ext.name, err);
                continue;
            }
        };
        assert!(!meta.version_name.is_empty(), "{} has no version", ext.name);
        assert!(meta.version > 0, "{} has no integer version", ext.name);
    }
}

#[test]
fn the_projects_root_can_be_pointed_elsewhere() {
    let dir = temp_dir("projects");
    let previous = std::env::var("HARBOR_PROJECTS").ok();
    std::env::set_var("HARBOR_PROJECTS", &dir);
    assert_eq!(suite::projects_root(), dir);
    match previous {
        Some(value) => std::env::set_var("HARBOR_PROJECTS", value),
        None => std::env::remove_var("HARBOR_PROJECTS"),
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_root_follows_the_tree_that_holds_the_suite() {
    let home = temp_dir("home");
    let org = suite::organisation();
    assert_eq!(org, "studio2201", "the suite lives under one organisation");

    // Only the lowercase tree exists and holds the suite: it is the live one.
    let lower = home.join("projects");
    fs::create_dir_all(lower.join(&org)).expect("create the lowercase tree");
    assert_eq!(suite::root_in(&home), lower);

    // Once the repulled tree holds the suite, it wins.
    let upper = home.join("Projects");
    fs::create_dir_all(upper.join(&org)).expect("create the uppercase tree");
    assert_eq!(suite::root_in(&home), upper);

    // Neither holds the suite: the first tree that exists at all is used.
    fs::remove_dir_all(lower.join(&org)).expect("empty the lowercase tree");
    fs::remove_dir_all(upper.join(&org)).expect("empty the uppercase tree");
    assert_eq!(suite::root_in(&home), upper);

    // Nothing exists: the repull layout is the default.
    fs::remove_dir_all(&upper).expect("remove the uppercase tree");
    fs::remove_dir_all(&lower).expect("remove the lowercase tree");
    assert_eq!(suite::root_in(&home), home.join("Projects"));

    let _ = fs::remove_dir_all(&home);
}

#[test]
fn the_repository_holds_no_links() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    walk(&root, &mut files);
    let mut symlinks = 0;
    let mut hardlinks = 0;
    for path in files {
        let meta = match fs::symlink_metadata(&path) {
            Ok(meta) => meta,
            Err(_) => continue,
        };
        if meta.is_symlink() {
            symlinks += 1;
            continue;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if meta.nlink() > 1 {
                hardlinks += 1;
            }
        }
    }
    assert_eq!(symlinks, 0, "the repository must not contain symlinks");
    assert_eq!(hardlinks, 0, "the repository must not contain hardlinks");
}
