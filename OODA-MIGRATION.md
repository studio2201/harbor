# studio2201 → openOODA Migration Plan

Author: Mavis (minimax Code) · Date: 2026-12-05 · Target: GNOME Shell 51 / GNOME OS 51

Goal: move the six studio2201 GNOME extensions toward Rust (or openOODA `.oo`) where it is
actually possible, and bring every file into conformance with the openOODA Power-of-2 shape
ladder from `openOODA/openOODA/cards/rules.md`.

---

## 1. The hard constraint (verified, not opinion)

**A GNOME Shell extension cannot be a Go or Rust program.** The shell's loader in
`js/ui/extensionSystem.js` (GNOME 51, branch `gnome-51`):

```js
async _callExtensionInit(uuid) {
    ...
    const extensionJs = dir.get_child('extension.js');
    if (!extensionJs.query_exists(null)) { ... }
    extensionModule = await import(extensionJs.get_uri());
}
```

`extension.js` is imported as an ES module. GNOME's own documentation is explicit: *"`extension.js`
is a required file of every extension. It must export a subclass of the base `Extension` and
implement the `enable()` and `disable()` methods."*

Consequences:

| Fact | Verified where |
|---|---|
| Entry point must be a GJS ES module | `gnome-shell@gnome-51:js/ui/extensionSystem.js` |
| Shell-facing APIs exist only via GI from JS (`gi://Meta`, `gi://Shell`, `gi://St`, `gi://Clutter`) | `gjs.guide/extensions/overview/imports-and-modules.html` |
| GNOME 51's extension system contains **no** native-library loader (`GIRepository`/`.so`/typelib greps: 0 hits in `extensionSystem.js`, `sharedInternals.js`, `extension.js`) | local grep of the three files |
| `gnome-shell` 51 **does** link `libgirepository-2.0.so.0`; GJS 1.90.1 is the runtime | `ldd /usr/bin/gnome-shell`, `gjs --version` on blackbird |

So: **the Shell-coupled surface must remain JavaScript.** Not as a style preference — as the
load mechanism. Anything that touches `Meta.Window`, `St`, `Clutter`, the panel, the app
system, or Mutter edge-tiling cannot move to another language, because those APIs are only
reachable from the Shell's JS context.

---

## 2. Layer map — what can go where

```
┌──────────────────────────────────────────────────────────────┐
│ Layer A  SHELL SURFACE        GJS (mandatory)                │
│   Meta / Shell / St / Clutter calls, actors, keybindings,    │
│   window tracking, focus, overview, panel                    │
│   → stays JavaScript, and should get THINNER                 │
├──────────────────────────────────────────────────────────────┤
│ Layer B  PURE CORE            Rust (recommended)             │
│   BSP tree math, rect/geometry algebra, arena/ECS,           │
│   float-rule parsing, colour math, layout policy             │
│   → already dependency-free and Shell-free in the JS today   │
├──────────────────────────────────────────────────────────────┤
│ Layer C  TOOLING              Rust, then openOODA .oo        │
│   pack / install / verify / enable / sync across the suite,  │
│   shape-ladder gate, refusal tests                           │
│   → this is where the org's Rust already lives (6 tools)     │
└──────────────────────────────────────────────────────────────┘
```

### Layer B candidate modules in kelp (already pure, zero Shell imports)

| Module | Lines | Why it qualifies |
|---|---|---|
| `extension/engine/octopus/forest.js` | 247 | BSP split math only |
| `extension/engine/octopus/forest_resize.js` | 244 | pure geometry |
| `extension/engine/octopus/fork.js` | 197 | ratio/tree algebra |
| `extension/engine/geom/rectangle.js` | 214 | rect algebra |
| `extension/engine/ecs/arena.js` | — | generational ECS storage |
| `extension/ui/settings/float_rules.js` | — | JSON + regex validation (OWASP checks) |

**Honest cost/benefit for a tiler:** the hot path is `Meta.Window.move()` → Mutter IPC. Moving
the tree math into Rust moves ~1% of the latency; the rest is the Shell→Mutter boundary that
cannot move. For `seabed`/`shoal`/`tide`/`coral` the work is inherently actor- and app-system
work, so Layer B is proportionally smaller there.

---

## 3. Language decision

| | Rust | Go | openOODA `.oo` |
|---|---|---|---|
| GObject bindings | `gobject-builder` → GIR; `glib-rs`/`gtk4-rs` are the strongest GNOME bindings in any language | cgo against GLib/GObject is painful; no first-class GObject ecosystem | young; needs its own GI story |
| Fits org's existing standards | **Yes** — the 6 CI tools already use "pure `std::` Rust, 0 crates from crates.io, ≤256 LOC/file" | No | Partially — the language is capability-secure, the toolchain is new |
| Zero-Trust / capability story | Good (auditor-grade Rust) | Weak | **Strongest** — capability tokens are the language's core premise |
| Binary/ABI cost | Per-arch `.so` + `.typelib`, versioned contract with the JS layer | Same, plus cgo | Same, plus `oodac` maturity risk |
| EGO review | Rejected (binary code) | Rejected | Rejected |

**Recommendation:**

1. **Rust for Layer B and Layer C.** It matches the org's existing Rust conventions exactly, and
   `gobject-builder` gives a clean path from a Rust crate to a typelib the JS can `require()`.
2. **openOODA `.oo` for the capability-sensitive slice of Layer C**, specifically the verifier and
   its refusal tests — the ooda rule *"2-file `tests/` suite: functional + refusal"* maps almost
   exactly onto what kelp's `tests/verify.js` already does (forbidden-import refusal, Page Rule
   refusal). Dogfooding `oodac` there is where the capability model earns its keep.
3. **Skip Go.** No advantage for this workload, worst GNOME binding story, and it is the only one
   of the three with no existing presence in the org.

### The native-core path, precisely

Because `gnome-shell` links `libgirepository-2.0`, an extension's `extension.js` can do:

```js
import GIRepository from 'gi://GIRepository';
GIRepository.require('libkelpcore', '1.0');   // loads the Rust-built .so + typelib
```

This is real but **advanced**: it means a Rust toolchain in CI, per-arch artifacts, a typelib
version contract, and an `extension.js` that still has to do all the Shell work. Start with **one**
module (recommend `engine/octopus/forest.js`) as a spike and measure before committing.

---

## 4. Shape-ladder conformance audit (measured on this machine)

Rules from `openOODA/openOODA/cards/rules.md`. Line counts include the trailing newline, so a
reported 257 = 256 content lines (within the rule).

| Rule | ooda limit | studio2201 today | Status |
|---|---|---|---|
| Lines per file | 16..=256 | 254–257 | ✅ at the ceiling |
| **Chars per line** | **≤128** | **184–200** | ❌ **every repo violates** |
| Entries per directory | ≤16 | ≤8 | ✅ stricter |
| **Pages per repo** | **≤32** | coral 12, reef 12, seabed 12, shoal 13, tide 11, **kelp 37** | ❌ kelp over by 5 |
| Lines per function | ≤64 | not enforced | ⚠️ gap |
| Functions per file | ≤16 | not enforced | ⚠️ gap |
| Parameters per function | ≤8 | not enforced | ⚠️ gap |
| `tests/` suite | 2 files (functional + refusal) | 1 file (`verify.js`) | ⚠️ gap |
| Repo root | 8 entries incl. `core/`, `cli/`, `anchor.oo` | `extension/`, `engine/`, `ui/`, `window/` | ⚠️ naming differs |
| Banned generic names | — | already banned | ✅ |
| Repo anatomy | `main.oo`, `core/`, `render/`, `ipc/`, `tests/` | `extension.js`, `engine/`, `ui/`, `window/` | ⚠️ mapping needed |

### Worst char-limit offenders (>128 chars/line)

| repo | files (max chars) |
|---|---|
| kelp | `modal_tiler.js`(188), `seahorse_tiler.js`(181), `fork.js`(159), `forest.js`(148), `controller.js`(148), `prefs.js`(146) |
| seabed | `desktop_manager.js`(199), `context_menu.js`(188), `desktop_grid.js`(181), `prefs.js`(152), `file_scanner.js`(135) |
| reef | `dock_container.js`(193), `prefs.js`(137), `color.js`(134), `dock_style.js`(129) |
| shoal | `panel_icon.js`(156), `prefs.js`(136), `color.js`(134), `watcher.js`(133) |
| tide | `launcher_dialog.js`(145), `color.js`(134), `gsettings.js`(129) |
| coral | `grid_redisplay.js`(139), `gsettings.js`(136), `color.js`(134) |

**Takeaway: the suite is already ~70% of the way to the ladder.** The remaining gaps are
mechanical and machine-checkable — `tests/verify.js` already enforces the Page Rule and directory
density, so the ladder checks are a small extension of an existing gate.

---

## 5. Phased plan

### Phase 1 — Ladder conformance in GJS (cheap, mechanical, no rewrites)
Extend each repo's `tests/verify.js` with the missing ooda rules: ≤128 chars/line, ≤64 code
lines/function, ≤16 functions/file, ≤8 parameters/function, ≤32 pages/repo, and split
`tests/` into a functional + refusal pair. Then fix what it flags. For kelp this means splitting
5 pages to get under 32.

### Phase 2 — Suite CLI in Rust (highest value per effort)
One zero-crate `std::` Rust binary that does, across all six repos: `pack`, `install`,
`verify` (runs each repo's ladder gate), `enable`, `sync`, `about`, `feedback` — matching the
ooda CLI law (*"subcommand dispatch only; `<binary> about` and `<binary> feedback` are mandatory;
unknown flags exit 2"*). Replaces the ad-hoc shell scripts used so far. Dogfood the ooda ladder
in its own source.

### Phase 3 — Native-core spike (one module, measured)
Move `engine/octopus/forest.js` (pure BSP math) to Rust via `gobject-builder`, load it from
kelp's `extension.js` via `GIRepository`, and measure. **Go/no-go on evidence**: if the win is
not measurable, stop — the JS stays.

### Phase 4 — openOODA `.oo` for the capability-sensitive tooling
Only after `oodac` is stable enough to be boring. Candidate: the shape-ladder verifier and its
refusal tests, where capability tokens and the "no forbidden effect" model map cleanly.

### Not recommended
- Rewriting the six extensions wholesale in Rust — the API they need does not exist outside GJS,
  and the rewrite would not reduce risk, it would multiply it.
- A Rust/Go daemon beside the extensions over D-Bus — breaks the "zero-subprocess" property the
  suite advertises, adds a failure mode and a process to every session, and EGO would not accept it.

---

## 6. Open question — naming collision

`anemone` was chosen as the name for a studio2201-owned **o-tiling**. But since the reboot,
**kelp is the tiler** in the suite (and is now GNOME 51-capable with the lock-screen fix). Decide:

- **(a)** `anemone` replaces kelp → rename kelp's repo + UUID, lose the `kelp@studio2201.github.io`
  UUID and its EGO listing (none currently — extension 11479 is 404), keep the code.
- **(b)** `anemone` is a *second*, studio2201-owned o-tiling alongside kelp → two tilers, two
  maintenance streams. Not recommended.
- **(c)** kelp stays, `anemone` is dropped → simplest; the o-tiling fork work becomes
  upstream PRs only, which is already filed (#148, #149, #105, #50).

Recommendation: **(c)** unless there is a specific reason to own a tiler outright — the upstream
issues are filed, the fixes are written, and kelp now works on GNOME 51.

---

## 7. Risks

| Risk | Mitigation |
|---|---|
| A Rust `.so` ABI-mismatch breaks the Shell at load | Version the typelib; pin per-arch artifacts; feature-flag the native path off by default |
| `.oo` toolchain immaturity blocks Phase 4 | Phases 1–3 deliver value independently; 4 is last and optional |
| Tightening to ≤128 chars creates churn | Do it per repo with the verify gate on, in its own commit |
| Splitting kelp under 32 pages regresses behavior | Each repo already has a headless behavioral suite; gate every split on it |
| EGO review refuses binary extensions | The suite is GitHub-only today; only matters if you pursue EGO listing |
