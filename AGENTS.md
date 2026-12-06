# AGENTS.md — harbor

The suite CLI for the studio2201 GNOME extensions.

## Rules that bind this repository
1. **Rust, not host shell.** Every tool and check is a `.rs` file run with `cargo test` or
   `cargo run`. Never add a `.sh` or `.py` helper for a job Rust can do.
2. **Clean code.** A file must not exceed 256 lines. Leave no debug files and no dead code.
3. **Proof of work.** Fail closed with explicit exit codes: 0 success, 1 failure, 2 bad usage.
   A test that always passes is a sin.
4. **Honesty.** If a task is not finished, say so.
5. **Planning.** At most 5 tasks at one time.

## One recorded deviation from the ladder
The repository root holds **ten** visible entries, not eight. The two that are over the count are
`Cargo.lock` and `rust-toolchain.toml`: the lock file is what `cargo build --locked` in the
workflow checks against, and the toolchain file is what pins the compiler version across the
four build hosts. Both are required by the rules above, so the root keeps them and records the
deviation here rather than dropping a guarantee to satisfy a count.

## The shape ladder (openOODA)
| Rung | Rule |
|---|---|
| 1 | link count 1, one statement per line, no symlinks, no hardlinks |
| 2 | exactly two files in `tests/` |
| 4 | at most 4 levels of nesting, 4-axis review |
| 8 | at most 8 parameters per function, at most 8 entries per directory, 8-entry repository root |
| 16 | at least 16 lines per file, at most 16 entries per directory, at most 16 functions per file |
| 32 | at most 32 capabilities, 32-character identifiers, at most 32 pages per repository |
| 64 | at most 64 code lines per function |
| 128 | at most 128 characters per line |
| 256 | at most 256 lines per file |

## How the ladder is measured
`harbor verify` enforces the rungs above against the extension repositories. The
rungs that need to read a page are ported in `src/core/ladder/`:

- **A function** is a top-level function declaration or a top-level function expression bound
  to a `const` or `let`. The `.oo` model has no methods, so the faithful reading of
  "functions per file" counts top-level functions only. Class methods are not counted.
- **Code lines** exclude blank lines and comment-only lines, exactly as the card says.
- **Strings and comments carry no structure**, so they are masked out before anything is
  measured. A long string is not a long identifier.
- **The link count** covers the working tree. `.git` is skipped: git owns its own object store.
- The page filename is measured with the same 32-character limit as an identifier.

## CLI laws
- Subcommand dispatch only. No `--mode`, no `--persona`.
- `harbor about` and `harbor feedback` are mandatory.
- An unknown flag exits **2**.
- No shell-out relays through `/usr/bin/*`.

## Dependencies
Pure `std::` Rust. Zero crates from crates.io — the JSON reader in `src/core/json.rs` and
`src/core/json_parse.rs` is written here for that reason. Shell out to `git`, `gh`,
`gjs`, `gnome-extensions`, `dconf`, `glib-compile-schemas` and `unzip` as programs.
