# Changelog — harbor

All notable changes to the harbor suite CLI are documented here.
Format: [Keep a Changelog](https://keepachangelog.com/) 1.1.0.
This project adheres to [Semantic Versioning](https://semver.org/).

## [0.1.0] — 2026-12-05

### Added
- `harbor about` — the suite inventory: uuid, repo, branch, versions, install state.
- `harbor feedback` — dispatch a report to the right extension repository via `gh`.
- `harbor verify` — per-repo GJS suite plus the shape-ladder gate.
- `harbor pack` — pack an extension with the exact CI flags.
- `harbor install` — install a packed extension, compile schemas, update dconf.
- `harbor sync` — fetch and report drift across the six repositories.
- `harbor release` — bump version-name and the integer version, write the changelog.
