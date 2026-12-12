## [0.2.19] — 2026-12-12

### Changed
- Fixed inverted `opens_regex` and `${...}` template literal masking in `lex.rs`.
- Extended `parse.rs` to enforce `MAX_FN_LINES = 64` and `MAX_PARAMS = 8` on class methods and constructors while fixing byte/char offsets and expression-body arrows.
- Added `hygiene.rs` (multi-statement lines, single-line `try/catch`, bare empty `catch`, unused ES imports, duplicate consecutive lines) and `repo_meta.rs` (`README.md`/`metadata.json` alignment, `test_refusal.js` `<= 128` bound sync, suite-wide byte-identical `shell/ui/settings/color.js`).
- Synced `VERSION`, `Cargo.toml`, and `Cargo.lock` for `v0.2.19`.

## [0.2.17] — 2026-12-06

### Changed
- `PLAN.md` — §15.8 closes the cycle: after the reboot that loaded kelp 2.8.7, the three
  gestures ran against the shipped build's own claim with eighteen presses and eighteen
  handler lines, the claim survived a Mutter rebuild, the band slid instead of re-fitting,
  and the snapshot held all fourteen keys. The user confirmed it by eye.
- `PLAN.md` — §15.8 records what is left behind: the keypad variants of the chords cannot
  be injected, the check windows belong to the gapplication service, and the flash is proven
  by routing rather than by pixels.

## [0.2.16] — 2026-12-06

### Changed
- `PLAN.md` — §15.8 adds the idempotence proof for the 2.8.7 claim: `apply()` twice changes
  nothing, `restore()` empties the snapshot and a fresh start takes the chords again.
- `PLAN.md` — §15.8 records the alternative that was not taken: disabling kelp 2.8.5 before
  the restart would have sidestepped the snapshot migration at the price of the tiling and
  the arrows.

## [0.2.15] — 2026-12-06

### Changed
- `PLAN.md` — §15.8 records that the reboot the user reported predated kelp 2.8.6 by
  fifty minutes, and that GNOME 51 imports an extension once
  (`await import(extensionJs.get_uri())`), so a new build needs a new session.
- `PLAN.md` — the defect in the 2.8.6 claim: a key an earlier session had already
  suppressed was skipped before it was recorded, so the snapshot those values lived in was
  overwritten and the accelerators it took could never be restored. The proof against the
  real schemas: 2.8.6 keeps 0/7 of them and restores nothing, 2.8.7 keeps 7/7 and
  restores all seven.
- `PLAN.md` — the live check under the shipped claim set: ten gestures in, ten answered,
  the strip-level lines back, the band sliding (`scroll=1`) when the focus crossed the
  viewport edge, and the two dconf lessons — the asynchronous GSettings write and the
  user's live values not being the schema defaults.

## [0.2.14] — 2026-12-06

### Changed
- `PLAN.md` — §15.7 records the root cause of the arrow gestures that died between rebuilds:
  GNOME 51's `toggle-tiled-left`/`toggle-tiled-right` builtins own `<Super>Left` and
  `<Super>Right`, and Mutter keeps one binding per (keycode, modifier), so the two fight
  over one slot and the winner flips on every rebuild.
- `PLAN.md` — the mechanism read from the Mutter 51 sources and the live A/B that isolates
  it: 10 presses and 6 log lines with the stock chords present, 10 of 10 with them cleared,
  across three table rebuilds.
- `PLAN.md` — the 28-stroke collision sweep across the three stock keybinding schemas, and
  the record that the stock chords and the user's `hint-color-rgba` were put back.

## [0.2.13] — 2026-12-06

### Changed
- `PLAN.md` — §15.6 records the limits of the live check the agent drove: the flash was
  proven by routing and not by pixels, the clean A/B is run 2 against run 3, and the
  refused move in run 2 is inferred from the silence that v2.8.2 closes.
- `PLAN.md` — the record that the injected keyboard was removed and the seven stock
  accelerators were restored to exactly their previous values.

# Changelog — harbor

All notable changes to the harbor suite CLI are documented here.
Format: [Keep a Changelog](https://keepachangelog.com/) 1.1.0.
This project adheres to [Semantic Versioning](https://semver.org/).

## [0.2.12] — 2026-12-06

### Changed
- `PLAN.md` — §15.6 records the live check the agent drove against the running session:
  the key injection through `/dev/uinput`, the journal of three runs, and what they
  prove.

### Confirmed
- The **move gesture was broken by the `move-to-monitor-*` collision**, not only by the
  two-column oscillation: Mutter swallowed the `Super+Shift+Left` press outright, and
  the winner flipped between rebuilds — the same gesture was lost and then won in one
  session. kelp `v2.8.3` removes the collision by construction.
- The **`Super+Up` / `Super+Down` flash is the same coin flip** between kelp's own
  bindings and GNOME's `maximize` / `unmaximize`.

## [0.2.11] — 2026-12-06

### Changed
- `PLAN.md` — §15 records the review of the three kelp releases: the move-to-monitor
  collision is a latent hazard rather than the cause of that evening's symptom, the
  accelerator snapshot ordering, the class executed against a memory backend, and the
  one path that cannot recover by itself.

### Fixed
- kelp `v2.8.5` — the stock-accelerator snapshot is written **before** the first
  accelerator is cleared, so a session that dies mid-way cannot strand the user without
  their `Super+Up` maximize.

## [0.2.10] — 2026-12-06

### Changed
- `PLAN.md` — §15 now records the post-reboot live check, the user's questionnaire
  answers, and the two follow-up decisions.
- The **S2 decision is reversed** — the Seahorse move gesture keeps the selection on the
  **window that moved**, not on the vacated column. kelp `v2.8.2` ships that flip, and
  `move_step` now logs a refused move.
- The `Super+Up` / `Super+Down` flash is **diagnosed and fixed**: the stock `maximize` /
  `unmaximize` bindings are Mutter builtins that cannot be removed through the shell API
  and whose winner against kelp's own bindings is arbitrary. kelp `v2.8.3` clears the seven
  stock accelerators it claims and restores them when it is disabled.
- The `Super+Arrow` sliding report is **measured and fixed**: the plain focus key moves no
  window, but the band was re-fitted instead of slid. kelp `v2.8.4` gives the viewport a
  constant width and every column the same share, so a scroll slides the band by one
  column pitch.

## [0.2.9] — 2026-12-06

### Changed
- `PLAN.md` — §15 names kelp `v2.8.1` (the guard that pins the Seahorse focus and
  management-move wiring, so a later edit cannot drop the `resolve_target()` call)
  rather than `v2.8.0`, and records that the guard covers `modal_tiler.js` as well as
  `controller_workspace.js`.

## [0.2.8] — 2026-12-06

### Changed
- `PLAN.md` — §15 records the 2026-12-06 evening cycle: the dead entry-point
  sweep across all six repos, the two decisions the evidence changed (seabed's
  `find_open_file_manager_target_at` keeps its export because
  `shell/desktop/desktop_dnd.js` called it without importing it, and kelp's 16
  extra dead exports), the kelp Seahorse arrow-key fix (S1-S5) with its regression
  coverage and its two stated limits, and the live check that is still open.

## [0.2.7] — 2026-12-06

### Removed
- `to_compact` in `src/core/json.rs` and `in_home` in `src/core/suite.rs` — both
  were published from the library, but nothing in `src/` or `tests/` ever called
  them. Their helpers stay: `write_value` is still used by `to_pretty`, and
  `home` is still used by `projects_root` and `ext_dir`.

## [0.2.6] — 2026-12-06

### Changed
- `PLAN.md` — the install audit and the A3 row record the post-reboot evidence: all
  five extensions ACTIVE at the released versions, and a journal with 0 extension
  errors and 0 uncaught JavaScript errors on the first boot that ran the new code.

## [0.2.5] — 2026-12-06

### Changed
- `PLAN.md` — the version table records the versions this cycle published.

## [0.2.4] — 2026-12-06

### Added
- The projects root now follows the tree that actually holds the suite: the first
  of `~/Projects` and `~/projects` that contains the organisation directory wins,
  so the tool keeps working after the tree is repulled into `~/Projects/<org>/<repo>`.
  `HARBOR_PROJECTS` still overrides both.

### Changed
- `PLAN.md` — the rung 4 cost is re-measured with the gate's own reading: **45**
  files, not the 59 a coarse scan reported.

## [0.2.3] — 2026-12-06

### Changed
- `PLAN.md` — the *still open* table records that `~/projects` is safe to delete and
  states why: every repo is clean and in sync, every tag is pushed, every release
  zip is published, and the six repos were re-cloned from GitHub and verified.

## [0.2.2] — 2026-12-06

### Changed
- `PLAN.md` — the status block now says what `harbor verify` actually enforces: the
  rungs that are gates, the one that is not (rung 4, with its measured cost), the
  counting rule, and the release cycle of 2026-12-06.

## [0.2.1] — 2026-12-06

### Fixed
- The lexical layer now masks regular-expression literals, not only strings and
  comments. A regex that contained a quote or a bracket used to desynchronise the
  brace counter, so a function after it was measured with the wrong length — a long
  function could hide behind a regex, and a short one could look long. The slash is
  read as a division unless the previous token allows a regex.

## [0.2.0] — 2026-12-05

### Added
- The missing rungs of the shape ladder are now enforced by `harbor verify`: link count
  (rung 1), parameters per function (rung 8), functions per page (rung 16), identifier and
  page-filename length (rung 32) and code lines per function (rung 64).
- `src/core/ladder/` — the port of the card rules to JavaScript, with the lexical layer,
  the parser and the link check, each covered by unit tests.
- `PLAN.md` — the convergence plan for the suite, corrected and kept with the tool that
  owns the suite.

### Changed
- The extension repositories are resolved under `<root>/<org>/<repo>`, so `kelp` is now
  `studio2201/kelp` like the other four. `HARBOR_PROJECTS` points at the root that holds
  the organisation directory.

## [0.1.0] — 2026-12-05

### Added
- `harbor about` — the suite inventory: uuid, repo, branch, versions, install state.
- `harbor feedback` — dispatch a report to the right extension repository via `gh`.
- `harbor verify` — per-repo GJS suite plus the shape-ladder gate.
- `harbor pack` — pack an extension with the exact CI flags.
- `harbor install` — install a packed extension, compile schemas, update dconf.
- `harbor sync` — fetch and report drift across the five extension repositories.
- `harbor release` — bump version-name and the integer version, write the changelog.
