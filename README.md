# rig

The suite CLI for the studio2201 GNOME extensions: **grid**, **tile**, **dock**, **desk** and **tray**.

rig owns the mechanical work around the five extensions so that no shell script has to:
pack an extension exactly the way CI packs it, install it and enable it, verify the shape
ladder, report drift across the repositories, and bump a version together with its changelog.

## Install

```bash
export RUSTUP_HOME="$HOME/.local/share/rustup"
export CARGO_HOME="$HOME/.local/share/cargo"
export PATH="$HOME/.local/share/rust/bin:$PATH"
cd ~/projects/studio2201/rig
cargo build --release
mkdir -p "$HOME/.local/share/rig/bin"
cp target/release/rig "$HOME/.local/share/rig/bin/rig"
```

No symlinks and no hardlinks: the toolchain lives in `~/.local/share/rust`, never in
`~/.cargo` or `~/.rustup`.

## Commands

| Command | What it does |
|---|---|
| `rig about` | The suite inventory: uuid, repo, branch, versions, install state, and a warning when the running GNOME Shell is not in the declared `shell-version`. |
| `rig feedback <ext> <title> [body]` | Files a report against the right extension repository with `gh`. |
| `rig verify [ext]` | Runs every GJS test file of a repository, then the shape ladder: page count, line length, file length, directory density, test files, root entries, link count, parameters per function, functions per page, identifier length and code lines per function. |
| `rig pack [ext]` | Packs an extension with the flags CI uses, including the `--extra-source` directories that carry the code. |
| `rig install [ext]` | Unpacks a packed extension into `~/.local/share/gnome-shell/extensions/`, compiles the schemas and moves the extension onto the enabled list. |
| `rig sync [ext]` | Fetches every repository and reports the branch, the drift against `origin/main` and the state of the working tree. |
| `rig release <ext> <ver>` | Bumps `version-name` and the integer `version` in `metadata.json`, writes the changelog entry and prints the tag to push. |

Exit codes: **0** success, **1** failure, **2** bad usage.

## The integer version

GNOME compares a single integer to decide whether a different build was loaded. rig maps
a semantic version onto it as `major * 100 + minor * 10 + patch`: `2.4.0` becomes `240`,
`1.6.0` becomes `160`. The mapping is checked by CI, so a tag can never drift away from the
metadata it ships.

## Environment

| Variable | Meaning |
|---|---|
| `RIG_PROJECTS` | The directory that holds the extension repositories. Defaults to `~/projects`. The repositories live under `<root>/<org>/<repo>`, so `RIG_PROJECTS=~/Projects` finds `~/Projects/studio2201/grid`. |
| `NO_COLOR` | Disables the coloured output. |

## Tests

```bash
cargo test            # the two test files
cargo clippy -- -D warnings
```
