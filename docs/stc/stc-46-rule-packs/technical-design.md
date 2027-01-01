---
canonical: true
owner: operator
bundle_id: STC-46
slug: rule-packs
canonical_branch: tranche-46
artifact_type: technical-design
date: 2026-12-05
status: planning — paths read at `14e365f148` (stc-46-intake, on origin/develop `dbf1b52b66`); *new* paths are design choices the owning card confirms
---

# STC-46 Technical Design

## §1 The line

Three layers (`intake.md`, the working model): **engine** (in the app; no game names, no book text), **base pack**
(a game's names, text and records; names the engine it needs), **add-on pack** (later). This package builds the
pack path **beside** today's path:

| Path | Systems | Code | Touched here? |
|---|---|---|---|
| Today's | Pathfinder 1e, Starfinder 1e, Pack B's game | `src/rules_core/game_system.rs` (`GameSystem` enum), `apps/desktop/src-tauri/src/rule_system_adapter.rs` (`RuleSystemAdapter`, one implementation per system), `data/**` | no, except the landing screen lists pack systems beside them (§7.6) |
| The pack path (*new*) | any loaded pack; Pack A first | `crates/codex-pack/` *new*, `crates/formula-sheet/` *new*, `apps/desktop/src-tauri/src/packs/` *new*, `apps/desktop/src/packs/` *new*, `docs/packs/` *new* | built here |

`RuleSystemAdapter` is not reused: its methods take Pathfinder shapes (`CharacterInput`, `ClassLevelDelta`,
`PilotBaseChassisComputation`). The pack path has its own Tauri commands (§7). Folding both paths into one is a
later package.

**New folders name no third-party game** (`decisions.md §1`). The name guard (§8) is the control.

## §2 The pack file (D-3)

A gzip tar, `<pack_id>-<version>.codexpack`, as draft-0 builds it today (the Pack A repo's
`scripts/pack_build.py`: deterministic gzip tar, a SHA-256 list of members). Members:

| Member | Holds |
|---|---|
| `MANIFEST.json` | `pack_id`, `name`, `version` (semver of the pack), `rules_version` (`major.minor` of `docs/packs`), `engine` (`formula-sheet`), `maker`, `license` (text or an SPDX id plus text), `kinds` {kind: count} |
| `<kind>.json` | one JSON array of records per kind |
| `layout/sheet.json` | optional: the sheet layout (§6) |
| `images/*.png`, `*.jpg` | optional: images a layout names |
| the SHA-256 list | one line per member; the checker refuses a mismatch |

## §3 The rules (`docs/packs/`, *new*; E1)

| File | Job |
|---|---|
| `docs/packs/README.md` | what a pack is, the three layers, the three kinds of pack maker, the order to read |
| `docs/packs/ai-start-here.md` | for an AI: what to read in which order; the loop build → check → fix; the steps from a book to a pack; what never goes in a pack |
| `docs/packs/schema/manifest.schema.json` | the manifest |
| `docs/packs/schema/record.schema.json` | the record envelope every kind shares: `kind`, `name`, `source_page`, `text`, `text_only`, `choices`, `effects`, pointers `{kind, name}`, `transcription_note` |
| `docs/packs/schema/kinds/*.schema.json` | the kinds the engine reads: `ability`, `derived_value`, `track`, `creation_step`, `slot_container`, `item`, `rules_table`, `sheet_field` (names by function; a pack may carry other kinds as text-only records) |
| `docs/packs/schema/layout.schema.json` | the sheet layout (§6) |
| `docs/packs/formulas.md` | the formula grammar (§5.1) |
| `docs/packs/build-steps.md` | how `creation_step` records drive the default screens (§7.3) |
| `docs/packs/sheet-layout.md` | the sheet pieces and the grid |
| `docs/packs/versions.md` | `major.minor`; what a minor may add; what a major may break |
| `docs/packs/safety.md` | the limits (D-16) and what the checker refuses |
| `docs/packs/example/` | the invented example pack, as source (D-17) |

The repo README gets a **Rule packs** section that points at `docs/packs/README.md`.

The kinds and field names are set from **E0.2's census of Pack A** (every kind and field it uses) and Pack B's
needs table in `intake.md`. A field Pack A uses and the engine reads gets a schema; a field the engine does not read
is allowed as text.

## §4 The checker (`crates/codex-pack`, *new*; E2; D-6)

One crate, in the root workspace (`Cargo.toml` `members = ["crates/*"]`), linked by the desktop workspace by path.
Library: `read(bytes) -> Pack | Errors`, `check(&Pack) -> Report`. Binary: `codex-pack-check <file-or-src-dir>`
prints the report and exits non-zero on any error.

Order of checks, each refusing the whole pack (§4.5 of `decisions.md`):

1. **Size and form:** the file ≤ 50 MB; a gzip tar; no member path with `..`, a leading `/`, or a link; members
   only `.json`, `.png`, `.jpg`/`.jpeg`, the SHA list; each image ≤ 5 MB and its first bytes match its type.
2. **SHA list:** every member listed and matching.
3. **Manifest:** the schema; `rules_version` major equals the checker's; a newer minor → "update the app"; an older
   major → "the pack maker must update it"; `maker` and `license` present and not empty; `engine` known.
4. **Records:** every record against its kind's schema (the `jsonschema` crate, schemas embedded from
   `docs/packs/schema/` at build time); `kinds` counts equal the files' lengths; ≤ 20,000 records.
5. **Links:** every pointer resolves or carries `unresolved: true` with a note; every `choices.from` resolves;
   every name in a formula is a known value; every layout piece exists; no string is a URL the app would follow
   and no field is a file path.

**Errors** (E2.5): one line each — `<member>:<record name>:<field>: <what is wrong>. Fix: <how>`. All errors are
reported, not the first. The same report shows in the app's pack screen (§7.5).

## §5 The engine (`crates/formula-sheet`, *new*; E3)

Input: a checked pack and a character's choices. Output: explanation rows `{id, label, value, parts[]}` — the
same contract as today's engine rows: every number the sheet tab or the print shows is a row; nothing in
TypeScript or a print block derives one.

### §5.1 Formulas

Grammar (written in `docs/packs/formulas.md`, E1.2): numbers; names of values (abilities, derived values, the
current or max side of a track, a field of worn gear, a field of the record chosen at a build step); `+ - * /`;
parentheses; `ceil floor round min max`; comparison inside `when`. A die expression (`2d6`) is legal only where
the schema marks text-for-print; it is printed, never rolled (D-15). The needs table in `intake.md` lists the
shapes Pack A uses; every Pack A `derived_value` formula (13 of 14 carry one) must parse and compute (E3.1).

### §5.2 Effects

`{target, op: add|set, value, when, cap, minimum}`; stacking rule per target: `sum` (default) or `highest`
(Pack B's armour shape, carried in the schema for later).

### §5.3 Tracks, gear, slots

Two-value tracks (`current`, `max`); a value may read either side. A worn item's field may be read by a formula.
Slot containers: a base gives N slots; options fill them. Pack A uses gear modifications and implants this way.

### §5.4 What it does not do

Growth after creation (D-14); rolling dice (D-15); play (combat, actions).

## §6 The sheet layout (E1.4, E6.4)

A pack's `layout/sheet.json` lists pages; each page lists pieces with a place on the 12-column grid
(`GRID_COLUMNS`, `apps/desktop/src-tauri/src/print/model.rs:35`). Pieces: `text`, `number` (an explanation row
id), `box_group`, `track` (current/max), `list` (records of a kind the character has), `image`, `rule_text`. The
app turns it into a `SheetDocument` (`print/model.rs:28`) and prints it with the shared Typst frame
(`apps/desktop/src-tauri/resources/print/frame.typ`). Pack A's 119 `sheet_field` records (`sheet_page`,
`position`, `section`, `filled_by`) are the input E4.2 converts into this layout. A pack with no layout gets a
default sheet: every row of every ability, derived value and track, then the lists. The foot of every pack sheet
prints the pack's name, version, maker and licence line (`decisions.md §4.4`).

## §7 The app (E5, E6)

### §7.1 The store (E5.1)

`<app data>/packs/<pack_id>.codexpack` plus `<pack_id>.source.json` (`{kind: file|github, repo?, pulled_at,
version}`). One file per pack (D-12). Loaded and checked at each start; a pack that fails is listed with its
errors and not offered.

### §7.2 Upload (E5.2)

The file dialog (`@tauri-apps/plugin-dialog`, already a dependency) picks one `.codexpack`; the checker runs; on
pass it is stored; on fail nothing is stored and every error shows.

### §7.3 GitHub (E5.3; D-11)

The user names `owner/repo` and, for a private repo, pastes a key. The app asks GitHub's API for the latest
release (`ureq`, already in `apps/desktop/src-tauri/Cargo.toml`), requires exactly one `.codexpack` asset,
downloads it, checks it, stores it. At each start it checks again; a newer passing pack replaces the old one; any
failure keeps the old one and says why on the pack screen.

### §7.4 The key (E5.4; D-10)

`keyring` crate; one entry per source, named by `owner/repo`. Never written to a file, a save, a log, a receipt
or an error text. A 401 or 404 says "the key does not open this repo".

### §7.5 The pack screen (E5.5)

`apps/desktop/src/packs/` *new*: list packs (name, version, maker, licence, source, last pulled, status); add from
GitHub; add from a file; remove; show every checker error of a failed pack. Reached from settings and from the
landing screen.

### §7.6 The landing screen (E5.6)

`apps/desktop/src/characterHub/LandingScreen.tsx` lists today's systems from `RuleSetId` (line 14). It gains the
loaded packs, by their manifest `name`, from a Tauri command. Pack A's hard-coded coming-soon tile is removed when
the pack list replaces it (the tile is the pack path's placeholder).

### §7.7 The adapter and the save (E6.1; D-13)

`apps/desktop/src-tauri/src/packs/` *new*: commands `pack_new_character`, `pack_apply_step`, `pack_compute`,
`pack_save_character`, `pack_load_character`, `pack_print`. The save envelope (`src/saved_character/mod.rs:36`,
`game_system`) carries the pack id and a new `pack` object. On load, every record the character names that the
current pack lacks becomes a warning row on that line (`decisions.md §4.2`).

### §7.8 The build screens (E6.2)

Default screens drawn from `creation_step` records in `order`: each step's `choices` picks from a kind (pick list),
sets values by a method (point-buy row, array assignment, typed entry for a rolled value — the app does not roll),
offers a kit or a budget (kit-or-money piece), or takes text (text box). The screen pieces are generic and named by
function. A step whose shape no piece covers fails the checker with the piece it needs, so the gap is found at
check time, not at a user's screen.

### §7.9 The sheet tab and the print (E6.3, E6.4)

The sheet tab renders explanation rows by the same layout as the print (§6). Print: `pack_print` builds the
`SheetDocument` and goes through the existing PDF sinks (`print/mod.rs`).

## §8 The name guard (E0.1; D-8)

`scripts/name_term_guard.py` *new*: tokenises every file under the new folders (§1) into lowercased words and
fails on any word whose SHA-256 is in `scripts/name_term_hashes.txt` *new*. The lead seeds the hash list from the
operator's private list at E0.1 (the words never enter the repo or a receipt). A verify stage in the quick set. A
receipt reports counts only.

## §9 Pack A (E4; in its own private repo; D-4)

1. Rename fields to rules 1.0 by a committed map; add `maker`, `license`, `rules_version`, `engine`.
2. Convert its `sheet_field` records into `layout/sheet.json`.
3. Its `scripts/pack_check.py` calls `codex-pack-check`; its own tests stay; release `v0.2.0` with one
   `.codexpack` asset. Pack A's open book questions (its `release-notes.md`) are not this package's.
