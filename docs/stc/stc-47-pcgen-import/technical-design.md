---
canonical: true
owner: operator
bundle_id: STC-47
slug: pcgen-import
canonical_branch: tranche-47
artifact_type: technical-design
date: 2026-12-06
status: authored, not launched — paths and lines read at `b7de7a56a5` (tranche-47, on origin/develop `354fa5e310`); *new* paths are design choices the owning card confirms
---

# STC-47 Technical Design

Every `file:line` below was read at `b7de7a56a5`. Commands run from the repo root. A line marked *new* does not
exist yet; the card named builds it. Card IDs, lanes and tokens are `kanban.md`'s and `decisions.md §5`'s.

## §1 The line

A `.pcg` file goes through two programs. The **sidecar** (`pcg_import`, root workspace) reads the file and writes
a JSON file. The **app** (desktop workspace) reads that JSON, asks the engine to compute the character, saves it,
and later loads it for the sheet tab and the print. Every number the sheet tab or the print shows must be an engine
explanation row (`../stc-27-future-state-book-content-ingestion/decisions.md §29.1`). This package changes
both programs and the comparison that measures them. It adds no new path beside today's.

| Part | Code | Changed here by |
|---|---|---|
| The converter | `crates/codex-ingest/src/pcg_import/{parse,catalog,map,wire}.rs`; binary `crates/codex-ingest/src/bin/pcg_import.rs` | E4.6, E4.8, E4.9, E4.13n3, E4.13p, E4.13l2, E4.13m, E5.4 (`map` token) |
| The app's import | `apps/desktop/src-tauri/src/character_hub.rs:8977-9040` | E4.4 (`hub` token) |
| The import screen | `apps/desktop/src/characterHub/LoadCharacterScreen.tsx:406-430` | E4.4, E4.5 |
| The engine | `src/rules_core/**` (Pathfinder), `src/rules_core/pilot_compute/sf_*.rs` (Starfinder) | E4.13a – q, E5.1 – E5.4 (`classcore`, `adapter` tokens) |
| The data | `data/**`, made by the converter `crates/codex-ingest/src/pcgen_import/sheet_rule/convert.rs` | E4.1, E4.7, E4.11, E4.13n2, E4.13n4, E5.1, E5.4 (`data` token) |
| The comparison | `crates/codex-ingest/tests/pcg_import_parity.rs`, `apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs` | E0.4, every E4.13 card, the fold (`diff` token) |

## §2 The import path today

| Step | What happens | Code |
|---|---|---|
| 1 | The player picks a `.pcg`; the screen calls `importPcg` | `LoadCharacterScreen.tsx:406-416` |
| 2 | The command finds the sidecar beside the app binary and the data root, and makes a fresh character folder | `import_pcg`, `character_hub.rs:9032-9040`; `pcg_sidecar_beside` `:8861` |
| 3 | The sidecar runs with `<file> --out <json> --data-root <dir>`. A non-zero exit is the converter's refusal, returned in its words | `run_pcg_sidecar` `:8872-8888` |
| 4 | The converter reads the bytes (a stray byte is not a refusal), loads the catalog, converts, writes JSON | `pcg_import::run`, `crates/codex-ingest/src/pcg_import/mod.rs:18-28` |
| 5 | `convert` refuses only a file that is not a PCGen 6 character, and a companion file (§8). The `GAMEMODE` line picks the catalog | `map.rs:240-270`; `Catalog::for_game_mode` `catalog.rs:149` |
| 6 | Each line goes by its key under `MAPPING` (`map.rs:61-150`): a field, a custom record, a derived value (reported, not read) or a PCGen setting. A name Codex does not hold becomes a custom record with a report line. No line is dropped | `Importer::read` `map.rs:490-534`; `read_by_rule` `:536-555` |
| 7 | `finish` builds the character. Pathfinder: the favored class bonus as grants, the engine's default rows (`add_engine_rows`), then each file spell kept only if the engine takes it. Starfinder: the race and theme adjustments from the engine, then each pick kept only if the engine takes it | `map.rs:1160-1224`; `:1374-1413`; `:1418-1453`; `:1323-1351`; `:729-746` |
| 8 | The notes block `## Imported from PCGen (<file>, <date>)` lists, by kind, what was not mapped (10 sub-headings) | `notes_block` `map.rs:1048-1067`; `NoteKind::heading` `:318-331` |
| 9 | The app applies Buy Custom parts; a refused build adds `### Custom parts not applied` to the notes | `apply_pcg_custom_builds` `character_hub.rs:8895-8943`; `:8987-8992` |
| 10 | The engine computes the character. Pathfinder: `resolve_unified_pilot_snapshot`, which returns every diagnostic when any claim-blocking one other than the two baseline ids is present. Starfinder: `sf_adapter::compute_sheet`, one refusal | `import_character_from_json` `character_hub.rs:8692-8720`; `pf1_adapter.rs:805-823`; `sf_adapter.rs:146-173` |
| 11 | `Saved`: the app writes `bio.json` and `equipment_sets.json`, then loads the character once. Anything short of `Saved` removes the folder | `character_hub.rs:8995-9007` |
| 12 | The sheet tab and the print read the loaded character: the snapshot and the explanation rows (`SheetSources.loaded`) | `load_saved_character_at_root` `character_hub.rs:3032`; `print/blocks/mod.rs:49-50`; `row_value` `print/blocks/core.rs:99-101` |

The response carries the sidecar's report (`PcgImportReportDto`, `character_hub.rs:8831-8839`, the converter's
`Report`, `wire.rs:214-225`). The screen shows it in `PcgImportReportPanel` (`LoadCharacterScreen.tsx:183`).

## §3 "Import failed" and "Import Errors" (E4.3, E4.4, E4.5, E4.6)

**Today.** "Import failed" comes from one place: the screen, when the outcome is not `Saved`
(`LoadCharacterScreen.tsx:424`; the JSON import has the same line at `:448`). A sidecar refusal shows its own
words (`:427`). The engine's refusal of any one element refuses the whole character (step 10). Two of the 62
builds are refused today: `pf_goldielocks` and `sf_mechanic_drone`
(`awk -F'\t' 'FNR>1 && $4 ~ /^refused/{print $1}' tests/fixtures/pcg_characters/differences-*.tsv` prints 2 names).

**No code writes an "Import Errors" section today.** One reader already exists: the local samples check takes the
lines under that heading (`import_error_lines`, `apps/desktop/src-tauri/src/pcg_sample_dir_import.rs:25-35`). The
print renders the heading as plain text (`print/blocks/markdown.rs:185-188`; `print_pf_blocks.rs:3890-3922`).

**What changes.**
1. **E4.4 (the loop).** In `import_pcg_json`, around `import_character_from_json`: when the result is `Blocked`,
   find each element the claim-blocking diagnostics name (a spell, an item, a feat, a trait, a pick), take it out of
   the request, record it, and compute again, until the character is `Saved` or no named element is left. A class
   level is never taken out. The record becomes a `## Import Errors` section in `bio.notes`, one line per thing,
   in plain words, and a new `importErrors` field on `PcgImportReportDto` with `#[serde(default)]` (the converter
   writes no such field). The screen says "Imported with N errors" and opens the sheet. The loop must read every
   round: `pf1_adapter.rs:817-823` returns only the headless list while another blocker stands, so the corpus
   blockers show on a later round. A diagnostic that names no element ends the loop as `Blocked`; the card measures
   how often that happens on the 38 local samples before it ships.
2. **E4.3** removes the worn-items refusal first, so the loop does not have to.
3. **E4.5 (the report prompt).** After an import with errors, one prompt shows the exact text and asks. Yes calls
   `send_report` (`report_api.rs:152`). The body holds the error lines and the app and PCGen versions, never the
   character's name, notes or file, and stays under `MAX_BODY_BYTES` (`report_api.rs:12`, 8,192 bytes).
4. **E4.6** moves languages, biography and notes into `bio.json`'s own fields. Today `close_biography`
   (`map.rs:1470-1480`) makes "Languages" and "Biography" custom feats.

## §4 The comparison instrument

**Two gates.** Each renders a build twice: by PCGen at the pinned oracle (exports made by
`scripts/oracle_harness/pcg_import_parity/run.sh`), and by Codex.

| Gate | Compares | Codex side | Its list |
|---|---|---|---|
| `crates/codex-ingest/tests/pcg_import_parity.rs` (root) | race, classes, feats, chosen spells, gear, money; every Starfinder total | `codex_view` `:272-330` over the converter's output; `starfinder_totals` `:332-404` | `differences-import.tsv` (1,383 rows) |
| `apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs` | every Pathfinder total | the player's path: converter, `import_pcg_json`, `load_saved_character_at_root` (`sheet_of` `:386-399`); `codex_view` reads the explanation rows (`:277-338`) | `differences-sheet.tsv` (9,352 rows) |

Row counts: `awk 'END{print FILENAME, NR-1}' tests/fixtures/pcg_characters/differences-import.tsv` and the same on
`differences-sheet.tsv`. Builds: 62, the 7 PCGen samples (`SAMPLES`, `pcg_import_parity.rs:54`) and 55 committed
characters (`ls tests/fixtures/pcg_characters/*/*.pcg | awk 'END{print NR}'`).

**The rule.** A value one side lacks reads `absent` and differs. A refused file differs in every value PCGen
exports, plus one `import` row. A difference is a row `build, field, pcgen, codex` of the gate's list. The test
fails on a measured difference the list does not hold, on a listed row no longer measured, and when the two lists
together pass the number in `tests/fixtures/pcg_characters/difference-count.txt` (10,735), which only goes down
(`verdict`, `pcg_import_parity.rs:528-546`). An export key no arm of `pcgen_view` reads fails the test.

**The difference table** is the owner map above the lists. Its shape is `character, value, pcgen, codex,
mechanism, list`, and a mechanisms file maps each mechanism to the card that clears it. STC-45's table
(`../stc-45-abilities-feedback/artifacts/epic_1/difference-table.tsv`, 10,735 rows, 72 mechanisms) is the input.
E0.3 re-derives it at the base into this package's `artifacts/epic_0/` with an owner card of this board for every
row. The checker `scripts/oracle_harness/check_difference_table.py` (`:24-58`) fails when the table and the two
lists differ, when the table's length is not the committed count, when a row has no mechanism, or when a
mechanism's card is not a board row.

**The fold** (`decisions.md §5.6`). A card fixes the cause in its lane and does not edit the lists. One agent then
holds the `diff` token, runs both gates once with `PCG_PARITY_OUT=<dir>`, and writes the lists, the count, the table
and the owner map from the dump. The root gate writes `<dir>/differences-import.tsv` and one `<build>.json` per
build (`:498-502`, `:589-592`); the desktop gate writes `<build>.differences.tsv` and `<build>.rows.tsv`, every
engine row of the sheet (`:443-450`).

**E0.4 widens it.** The root gate's "Does not cover" list (`pcg_import_parity.rs:28-35`) names three shapes this
package compares: a parameterised feat's parameter (`feat_name` keys `Spell Focus (Enchantment)` by its stem,
`:252-255`); a prepared caster's class list (the desktop gate skips it, `pcg_import_parity_desktop.rs:32`, `:257-258`);
the proficiency part of a Starfinder weapon's category (dropped at `pcg_import_parity.rs:183-184`). E0.4 is the one
card that may raise the committed count (`decisions.md` D-10). It runs before E0.3, so the new rows get owners.

## §5 A `ruled` row

A rule difference stays only as a row of `scripts/oracle_harness/pcg_import_parity/explained.tsv` (root gate) or
`explained_desktop.tsv` (desktop gate). Both hold 0 rows today, a header only
(`awk -F'\t' 'FNR>1{n++} END{print n+0}' scripts/oracle_harness/pcg_import_parity/explained*.tsv` prints 0).

| Cell | Meaning |
|---|---|
| `build` | a build of the set; a row for no build fails (`pcg_import_parity.rs:571`) |
| `field` | the field; a trailing `*` covers every field with that prefix |
| `pcgen`, `codex` | the two values; `*` matches any value |
| `why` | `ruled`. A committed ledger may hold no other reason (`ledger`, `:432-450`; desktop `:366`) |
| `decision` | names the Q id and its section of `decisions.md §2`, for example `Q-E1.7-8, decisions.md §2.3`. The test asks only for a `§` (`:445`) |

A difference a row covers counts as `ruled`, not as a difference. A row that covers no difference fails as stale
(`:516`). E4.13n5 writes the rows for the six rulings Q-E1.7-2, -4, -6, -8, -9 and -10 (10 rows today; D-11). E4.13d writes
the 2 rows of Q-5c (`decisions.md §2.11`, *scout* count; D-25).
`scripts/oracle_harness/pcg_import_parity/compare.py` (`covers`, `:27-31`) repeats the matching rule for the
per-build view; a change to the rule changes both.

## §6 Monster classes: levels from a race or a creature kit (E5.1 – E5.4)

**Today: a Pathfinder monster gets no levels.**
- The import reads a class by name. A name the catalog does not hold becomes a custom feat (`read_class`,
  `map.rs:557-581`). With no class held, `class_levels` keeps the first class's slug so the engine names its refusal
  (`map.rs:1355-1372`).
- The converter turns `MONSTERCLASS` into a grant only for a Starfinder race (`convert.rs:2010-2020`: the drone's
  `MONSTERCLASS:Drone:1`). For a Pathfinder record the key is in the dropped list (`convert.rs:2064-2069`). The
  corpus keeps it (`data/corpus/beastiary/monster/naga_guardian.json:14` `Aberration:12`; `dragon_gold.json:9`
  `Dragon:8`). A `Grant` holds `by` and `when` only (`src/rules_core/sheet_rule.rs:536-539`): no level count.
- A monster is not a race: the race resolver loads only `data/corpus/<book>/race/` (`race_resolver.rs:1`,
  `:707-711`). A monster race id raises `defense.size_modifier.unknown_race`
  (`pilot_compute/class_shared_core.rs:1365-1366`).
- A monster class is never a chassis: `ClassChassis::is_conventional` is false for `TYPE:Monster`
  (`class_chassis_sheet_rules.rs:175-177`), and the three readers skip it (`generic_class_chassis.rs:146`,
  `multiclass_fold.rs:117`, `apps/desktop/src-tauri/src/class_catalog_generic.rs:158-160`).
- The three casters' rules exist: their tables (`class_casting_tables.rs:60-62`; the level each opens 1st-level
  spells, `:767`), and their list, the Sorcerer's and the Cleric's together (`class_spell_levels.rs:71`, `:195-200`).
  `explain_tabled_caster_spell_rows` already chains the levels a held record grants (`class_casting_tables.rs:333-341`,
  `granted_casting_levels` `:142`). The hub test holds 7 of 10 tabled casters; its doc comment names the three as
  waiting (`pf1_adapter.rs:1795-1803`, loop `:1810-1818`).

`pf_goldielocks` is refused with `class_chassis.unsupported, combat.baseline_unsupported,
defense.size_modifier.unknown_race, defense.total_save.unsupported, skill.selected_modifier.unsupported`
(`awk -F'\t' '$1=="pf_goldielocks" && $2=="import"' tests/fixtures/pcg_characters/differences-*.tsv`). Its export
holds `Sorcerer/Cleric (Arcane)` with no level and `Dragon` at 30
(`scripts/oracle_harness/pcg_import_parity/exports/pf_goldielocks.txt:4-8`).

**What changes.**
1. **E5.1, one generic mechanism** (D-3). The race resolver also loads `monster/` records. The converter's
   `MONSTERCLASS` arm runs for a Pathfinder monster record and carries the level count `<n>` from the record (*new*
   field beside the grant, or a fact; the card picks the shape). The chassis readers accept a monster class when the
   held race grants it; a monster class is never a free pick. The data is made again by the converter, never by hand.
   Design choice the card confirms: the race's levels are derived from the race at compute time, not saved as
   `class_levels`, so a saved character holds the race only.
2. **E5.2.** A naga race may add levels of its naga class; any other race is refused with the `PRERACE` reason.
3. **E5.3.** A Couatl's race grants Sorcerer/Cleric (Arcane) caster levels; the known count is policed through
   `granted_casting_levels`; the print shows the per-day and known rows (`print/blocks/spells.rs`).
4. **E5.4, the creature kit.** The 12 `Dragon Age` kits convert and apply as a creature kit: Dragon levels by age
   (8 from the race, 22 from the Great Wyrm kit) and the age template. `Racial Traits ~ Gold Dragon` resolves, so
   its caster-level bonus lands. The import maps `Dragon (Gold) (Great Wyrm)` to the race plus the kit. When a
   file's `CLASS` level for a granted class differs from what the race and kit grant, the difference is an "Import
   Errors" line, never a silent change. The caster level is read from the oracle, never typed.

## §7 Starfinder skill ranks in the backend (E6.5)

**Today.**
- Creation saves no ranks: `skill_allocations: Vec::new()` (`apps/desktop/src-tauri/src/sf_creation.rs:377`).
- Only the level-up polices ranks. It sets each skill's maximum to the new character level (`sf_level_up.rs:413`)
  and refuses a skill above it with `REFUSED_SKILL_RANKS` (`:518-530`). It also refuses an unknown skill and a
  rank count of 0 or less (`:508-516`).
- The engine does not police ranks: `sf_skills` refuses only a skill record it cannot read
  (`src/rules_core/pilot_compute/sf_skills.rs:64-85`, `:130`). No screen edits ranks after the level-up.
- The skill-rank budget per level is printed text, not a sheet total (`sf_level_up.rs:22-25`).
- The census row for skill ranks measures creation and writes `change` as the literal `"no"`
  (`sf_creation.rs:1838-1839`); its gap is owned in `GAP_CARDS` (`:1409-1415`).

**What changes.** Creation asks for the level-1 ranks; the sheet lets the player change ranks at any time, through
an optional `skill_ranks` field on the choices request (no new command). The backend refuses a skill above the
character level on both paths. **The maximum is one function**, shared with the level-up's check, so the three
paths cannot drift. No rank budget is built in Rust or TypeScript (print the rule). E6.5 strikes the `skill ranks`
line of `GAP_CARDS`. E6.4b (an ability increase changed after the level-up) needs a saved record of which scores
were raised: today the level-up writes the raised scores only (`sf_level_up.rs:11`), and 16 + 2 and 17 + 1 both give
18 (`sf_abilities::increase_term`).

## §8 The drone companion file (E6.4a, E4.13l2)

**Today.** A PCGen mechanic file holds a `FOLLOWER` line (`TYPE`, `RACE`, `HITDICE`, `FILE`); the drone's file holds
a `MASTER` line (`TYPE`, `HITDICE`, `FILE`, `ADJUSTMENT`) (tag keys of the oracle's `sf_mechanic.pcg` and
`sf_mechanic_drone.pcg` under `$PCGEN_REPO_DIR/code/testsuite/PCGfiles`). The import makes both lines custom feats
(`MAPPING`, `map.rs:111-112`). A file with a `MASTER` line that the Starfinder engine does not compute alone is
refused by name (`map.rs:256-268`; SD-42 `decisions.md §21` Q-A). Its 60 rows are mechanism `drone-file-refused`.
Codex draws the drone as one more held set over the master's package and prints its lines under the master's sheet,
every line of kind `companion` (`apps/desktop/src-tauri/src/sf_drone_print.rs:1-25`, `companion_lines` `:103`,
called from `sf_sheet_print.rs:330`). No drone total is computed (`sf_drone_print.rs:21-22`). Nothing offers the
drone's picks: `sf_creation::discover` (`sf_creation.rs:477`) walks the master's held set only; its three callers are
creation (`:695`), level-up (`sf_level_up.rs:258`) and the choices dialog (`sf_choices.rs:411`).

**What changes** (D-7; Q-3 ruled "Onto its mechanic", `decisions.md §7.3`).
1. **E6.4a** makes `discover` offer the drone's picks and fixes their save keys: the drone's choosing rule ids in the
   master's `selected_choices`. It writes no import file.
2. **E4.13l2** reverses the refusal for the import. A drone file imports onto its mechanic: its picks map onto
   E6.4a's keys in the master's save. With no mechanic to take it, the import lists the drone under "Import Errors"
   and saves nothing for it. `pcg_import_sf.rs:134-135` and `pcg_import_stacks.rs:172-173`, which expect the
   refusal today, change with it. Each card strikes its `STILL_REFUSED` line of E4.4's test.

## §9 The twins

A twin is a surface that re-derives a rules number instead of rendering an engine `explanations` row
(`../stc-27-future-state-book-content-ingestion/decisions.md §29.2`). The surfaces below were found by reading the
code this design touches; it is not a sweep of the repo.

| # | Surface | What it re-derives | Engine source | Owner |
|---|---|---|---|---|
| T-1 | `map.rs::starfinder_build` (`map.rs:1484-1492`) | the Starfinder build from the save; its comment says it is retyped "because the sidecar does not link the app" | `sf_loadout::build_from_input` (`src/rules_core/pilot_compute/sf_loadout.rs:245`), now in the root crate the sidecar links | E4.13m: call the engine's builder and delete the copy |
| T-2 | `starfinder_totals` (`pcg_import_parity.rs:332-404`) | every Starfinder total the comparison reads; it joins weapon damage itself (`:394-396`) and never applies the bulk condition | `sf_adapter::compute_sheet` (`sf_adapter.rs:146-173`), which applies `apply_bulk_condition` (`:161`) | E4.13m: until fixed, a Starfinder total under a bulk condition compares a number the sheet does not print |
| T-3 | `map.rs::final_scores` (`map.rs:1288-1318`) | the race's ability adjustment and the floating +2, from the catalog, into the saved score | the race record the engine reads | E5.1: a monster race's ability changes must reach the score by one route |
| T-4 | The Melee line: `CharacterSheet.tsx:4008` (with a `?? 0` fallback), `LoadCharacterScreen.tsx:131`, `print/blocks/core.rs:314`, `print/blocks/print_pf_blocks.rs:741` | not a re-derivation: they read the snapshot field `baselineMeleeAttackBonus`, while Ranged reads the row `combat.baseline_ranged_attack_bonus` | the explanation row | E4.13n1: change the line on all four, or the fix lands on some surfaces only |
| T-5 | `KNOWN_SPELL_CLASSES` (`apps/desktop/src/characterHub/customModel.ts:154-172`) | the spell levels each known-spell caster learns, as a hard list (an option list, not a printed number) | `class_casting_tables.rs:60-62` and the tables beside them | E5.2, E5.3: check the three monster rows against the engine's tables |
| T-6 | The Starfinder skill maximum (`sf_level_up.rs:413`) | the per-skill maximum, local to the level-up | none: no engine function | E6.5: one shared function (§7) |

## §10 What this design does not cover

- Files outside the named sets (the 62 builds; the 38 local samples when `CODEX_SAMPLE_DIR` is set).
- How often an engine diagnostic names no element (§3.1): E4.4 measures it on the samples first.
- The source of `pf_goldielocks`' Sorcerer/Cleric (Arcane) caster level: the age formula gives 18, the export
  says 19 (E5 digest; not found). E5.4 finds it in the oracle.
- The twin list (§9) covers only the code this design read. E4.13n1's first step lists every surface of the attack
  lines; E7.3 checks the architecture pages.
- No cargo or test was run for this file.
