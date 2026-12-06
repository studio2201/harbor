//! suite.rs — the five-extension inventory and the paths around it.
use std::path::{Path, PathBuf};

use crate::core::json::{self, Value};

/// One extension of the studio2201 suite.
pub struct Extension {
    pub name: &'static str,
    pub uuid: &'static str,
    pub repo: &'static str,
}

/// The suite inventory, in release order.
pub const SUITE: [Extension; 5] = [
    Extension {
        name: "coral",
        uuid: "coral@studio2201.github.io",
        repo: "studio2201/coral",
    },
    Extension {
        name: "kelp",
        uuid: "kelp@studio2201.github.io",
        repo: "studio2201/kelp",
    },
    Extension {
        name: "reef",
        uuid: "reef@studio2201.github.io",
        repo: "studio2201/reef",
    },
    Extension {
        name: "seabed",
        uuid: "seabed@studio2201.github.io",
        repo: "studio2201/seabed",
    },
    Extension {
        name: "shoal",
        uuid: "shoal@studio2201.github.io",
        repo: "studio2201/shoal",
    },
];

/// The values read from an extension metadata document.
pub struct Meta {
    pub version_name: String,
    pub version: i64,
    pub shell_version: Vec<String>,
}

pub fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_default())
}

/// The root that holds the organisation directory of the extension repositories.
///
/// `HARBOR_PROJECTS` wins. Otherwise the first of `~/Projects` and `~/projects`
/// that actually holds the organisation directory is used, so the tool works
/// before and after the tree is repulled into `~/Projects/<org>/<repo>`. When
/// neither holds it, the repull layout is the default.
pub fn projects_root() -> PathBuf {
    if let Ok(path) = std::env::var("HARBOR_PROJECTS") {
        if !path.is_empty() {
            return PathBuf::from(path);
        }
    }
    root_in(&home())
}

/// The root to use inside a given home directory.
///
/// The first of `~/Projects` and `~/projects` that holds the organisation
/// directory wins; otherwise the first that exists at all; otherwise the
/// repull layout is the default.
pub fn root_in(home: &Path) -> PathBuf {
    let org = organisation();
    for name in ["Projects", "projects"] {
        let candidate = home.join(name);
        if candidate.join(&org).is_dir() {
            return candidate;
        }
    }
    for name in ["Projects", "projects"] {
        let candidate = home.join(name);
        if candidate.is_dir() {
            return candidate;
        }
    }
    home.join("Projects")
}

/// The organisation directory that holds the extension repositories.
pub fn organisation() -> String {
    SUITE
        .first()
        .and_then(|ext| ext.repo.split('/').next())
        .unwrap_or("studio2201")
        .to_string()
}

pub fn repo_path(ext: &Extension) -> PathBuf {
    projects_root().join(ext.repo)
}

pub fn ext_dir(ext: &Extension) -> PathBuf {
    home()
        .join(".local/share/gnome-shell/extensions")
        .join(ext.uuid)
}

/// The metadata document of an extension, wherever the layout keeps it.
pub fn metadata_path(ext: &Extension) -> Option<PathBuf> {
    let repo = repo_path(ext);
    [
        repo.join("metadata.json"),
        repo.join("extension/metadata.json"),
    ]
    .into_iter()
    .find(|candidate| candidate.is_file())
}

/// The source tree of an extension, wherever the layout keeps it.
pub fn source_root(ext: &Extension) -> PathBuf {
    repo_path(ext)
}

/// Whether the repository assembles its own archive.
pub fn has_makefile(ext: &Extension) -> bool {
    repo_path(ext).join("Makefile").is_file()
}

/// The directory that is packed: the assembled dist, or the extension tree.
pub fn pack_root(ext: &Extension) -> PathBuf {
    let repo = repo_path(ext);
    let dist = repo.join("dist");
    if dist.join("metadata.json").is_file() {
        return dist;
    }
    repo.join("extension")
}

pub fn find(name: &str) -> Option<&'static Extension> {
    SUITE.iter().find(|ext| ext.name == name)
}

/// The extension named by a command line argument, or every extension.
pub fn select(name: Option<&str>) -> Result<Vec<&'static Extension>, String> {
    match name {
        None => Ok(SUITE.iter().collect()),
        Some(want) => match find(want) {
            Some(ext) => Ok(vec![ext]),
            None => Err(format!("unknown extension: {}", want)),
        },
    }
}

/// Read the version fields of an extension.
pub fn read_meta(ext: &Extension) -> Result<Meta, String> {
    let path = metadata_path(ext).ok_or_else(|| format!("{}: no metadata.json", ext.name))?;
    let text = std::fs::read_to_string(&path)
        .map_err(|e| format!("{}: cannot read {}: {}", ext.name, path.display(), e))?;
    let value = json::parse(&text).map_err(|e| format!("{}: {}", ext.name, e))?;
    let version_name = value
        .get("version-name")
        .and_then(Value::as_str)
        .ok_or_else(|| format!("{}: metadata has no version-name", ext.name))?
        .to_string();
    let version = value
        .get("version")
        .and_then(Value::as_i64)
        .ok_or_else(|| format!("{}: metadata has no integer version", ext.name))?;
    let shell_version = value
        .get("shell-version")
        .and_then(Value::as_arr)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .ok_or_else(|| format!("{}: metadata has no shell-version", ext.name))?;
    Ok(Meta {
        version_name,
        version,
        shell_version,
    })
}

/// The integer version a semantic version maps to.
pub fn version_int(version_name: &str) -> Result<i64, String> {
    let parts: Vec<&str> = version_name.split('.').collect();
    if parts.len() != 3 {
        return Err(format!("{}: expected major.minor.patch", version_name));
    }
    let mut out = 0i64;
    for part in parts {
        let n: i64 = part
            .parse()
            .map_err(|_| format!("{}: not a number", part))?;
        out = out * 10 + n;
    }
    Ok(out)
}

/// The path of the packed zip of an extension.
pub fn zip_path(ext: &Extension) -> PathBuf {
    repo_path(ext)
        .join("dist")
        .join(format!("{}.shell-extension.zip", ext.uuid))
}

/// The schema file of an extension.
pub fn schema_path(ext: &Extension) -> Option<PathBuf> {
    let root = pack_root(ext);
    let schemas = root.join("schemas");
    if !schemas.is_dir() {
        return None;
    }
    let wanted = format!("org.gnome.shell.extensions.{}.gschema.xml", ext.name);
    let candidate = schemas.join(&wanted);
    if candidate.is_file() {
        return Some(candidate);
    }
    std::fs::read_dir(&schemas).ok().and_then(|entries| {
        entries
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .find(|p| p.extension().map(|x| x == "xml").unwrap_or(false))
    })
}

/// The directory holding the installed extension.
pub fn installed_dir(ext: &Extension) -> PathBuf {
    ext_dir(ext)
}

/// Whether an extension is installed on this machine.
pub fn is_installed(ext: &Extension) -> bool {
    installed_dir(ext).join("metadata.json").is_file()
}

/// The running GNOME Shell major version, when it can be read.
pub fn shell_major() -> Option<u32> {
    let out = std::process::Command::new("gnome-shell")
        .arg("--version")
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let rest = text.split_whitespace().last()?;
    rest.split('.').next()?.parse().ok()
}

/// Whether a path is inside the home directory.
pub fn in_home(path: &Path) -> bool {
    path.starts_with(home())
}
