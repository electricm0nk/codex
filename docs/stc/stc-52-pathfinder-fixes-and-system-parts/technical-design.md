---
title: STC-52 — technical design
artifact_type: technical-design
bundle_id: STC-52
date: 2027-01-01
---

# STC-52 — technical design

Where each fix and each tool lands. The evidence is the seven scout records `artifacts/cycle_0/scout-*.md`. The
scouts only read code and data: no build, no test and no app ran. A line number below is the scout's, at `tranche-52`
commit `6e652fbbff3`; a card reads the line again before it writes. Each claim keeps its status: **proven** (read in
code or data, or printed by a command here), **likely** (inferred), **guess**. A card's first step proves a guess or
stops.

The choices behind each part are in `decisions.md` (D-5 to D-35). The cards are in `epic-breakdown.md`. This page
does not add a card and does not change a choice.

Words used: **part** = a named set of files that one session may write alone. **Whole-list caster** = a class that
prepares its spells from its whole class list. **Gate** = a converted condition on a feat, class or feature.
**DTO** = the data record a desktop command returns to the screen. **Door** = `scripts/run_tests.sh`.
**Picker** = `scripts/affected_tests.py`.

## 1. The new-character form (E1.1, E1.2)

### 1.1 No line about a creature held back by rule (E1.1, P1)

**Today (proven).** The form prints "Races not offered:" and one line per entry of `rosterDiagnostics`, under the
Create button, before any submit (`apps/desktop/src/characterHub/CreateCharacterForm.tsx`). The list comes from
`build_race_creation_roster` in `apps/desktop/src-tauri/src/character_hub.rs`. Its field `diagnostics` was made for
real faults of the race data. Since 2026-12-10 the function `monster_race_roster` also pushes one line per creature
that is held back by rule (no walking speed, no racial hit dice). How many lines: about 91, an estimate from the data
files (`python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/count_withheld.py .`);
the card prints the real figure with its test.

**Design.**

- The response `RaceCreationRosterResponse` gains a field `withheld` (name and reason per creature), as
  `ClassCreationRosterResponse` already has. `monster_race_roster` pushes to `withheld` at its three sites.
  `diagnostics` is then empty in a healthy checkout, which is what its own doc comment says.
- The TypeScript twin in `apps/desktop/src/characterHub/raceRoster.ts` gets the field. The form does not draw it.
- The form keeps its block and the red box "No race could be read" for real faults. It does not filter lines by
  their text.
- No command registration changes. The print and the sheet read only `races`.

### 1.2 Create opens the sheet (E1.2, P2)

**Today (proven).** After a create the form stays open. `CharacterHubPage.tsx` passes `onCreated={reload}`, and
`reload` only refreshes the Load list. The player sees a small panel "<name> is ready". The button is enabled again,
and each click makes a new id, so a second click saves a second copy.

**Design.**

- One pure function in `apps/desktop/src/characterHub/hubNavigation.ts` answers "what happens after a create". It
  has three results: saved and opened gives the sheet; saved and not opened gives the form with a message; the player
  already left the form gives no jump. `hubNavigation.test.ts` holds the three cases. That test also reads the page
  file as text; its existing counts must stay true.
- The order after a create: the bio save, the Custom save, one `load_saved_character` call, then the switch to mode
  `sheet`. The Custom save changes the saved scores, so the open comes last.
- `onCreated` passes the new character id and the follow-up warnings. The page loads the detail and sets the sheet,
  only if the mode is still `create`.
- A failed open keeps the form, says that the character is saved, and names Load Character. Create stays disabled
  for that draft.
- A warning of the bio or Custom save shows on the sheet, through one new optional prop of `CharacterSheet` that
  sets the first value of the sheet's alert.
- The "is ready" panel and the code that only feeds it are removed with their test cases.
- Pathfinder only (`decisions.md` D-6). The handler is written so that the two other built-in systems can use it
  later.
- No Rust, DTO, command or print change.

The screen-test rows that click Create and then `Back` break by this design. E7.1 changes them (section 8).

## 2. The whole-list fact (E2.1)

**Today (proven).** The app knows a whole-list caster from 7 class names written by hand in one screen file
(`grep -n WHOLE_LIST_CASTERS apps/desktop/src/characterHub/spellDialogModel.ts`). The converted class records carry
no such fact: the fact names over all class records are `Abb`, `ClassType`, `CreatureKitLevels`, `SPELLTYPE`,
`SpellStat` and `SpellType`
(`grep -rhoE '"FactDeclare": ?\{"name": ?"[A-Za-z]+"' data/sheet_rules/*/class/*.json | sort | uniq -c`). The PCGen
source has it: 11 class lines under the Pathfinder folder carry `KNOWNSPELLS` with a `LEVEL` of 1 or more
(`eval "$(bash scripts/fetch-pcgen-oracle.sh --check --quiet)"; grep -rh "KNOWNSPELLS:" "$PCGEN_CORPUS_ROOT/pathfinder" --include='*class*.lst' | grep -c 'LEVEL=[1-9]'`).
The converter reads the token and drops that form on purpose.

**Design (`decisions.md` D-8).**

- **Converter.** In `crates/codex-ingest/src/pcgen_import/sheet_rule/convert.rs`, the `KNOWNSPELLS` arm adds one
  fact to the class record when any `LEVEL=n` has n of 1 or more: `FactDeclare { name: "KnowsWholeList", value:
  "true" }`. `LEVEL=0` alone adds nothing. The fact name is one const in `src/rules_core/sheet_rule.rs`, beside the
  const of `SpellStat`.
- **Data.** The program writes the tree (`sheet_rule_convert -- --write`). The expected diff is the class records
  that gain the fact, plus `_tokens.json` and the generated stamps. How many files is not known before the run; the
  receipt lists them.
- **One reader.** `pub(crate) fn knows_whole_list(class_id)` in `apps/desktop/src-tauri/src/class_spell_levels.rs`
  reads the fact beside `SpellType`. The DTO of `list_class_spell_levels` gains `knowsWholeList`, and so does its
  TypeScript twin `apps/desktop/src/boundary/loadClassSpellLevels.ts`.
- **Three callers, one answer.** The creation screen (E2.2) and the Spells tab (E2.3) take `knowsWholeList` from the
  DTO. The print (E2.4) calls `knows_whole_list` in Rust. No caller holds a list of class names.
- **The fallback.** A derived rule: the class has a class list and per-day rows, and no spells-known row, no
  book-size row and no psionic row. It needs no data write. Its limit: a class whose known table is merely missing
  would claim its whole list. It is used only as D-8 says, with a `shortcut:` comment at the function.

## 3. The message at creation (E2.2, P3)

**Today (proven).** For a druid the Spells dialog first says "knows no spells it picks", then "knows every spell on
its list", then shows an empty list area. The text in the Spells box of the form appears only after the dialog was
opened once.

**Design.**

- `spellDialogModel.ts` takes the answer from `knowsWholeList`. The hand-written set is deleted.
- The Spells box shows the message as soon as the class is chosen. The form asks the engine rows at class choice,
  not at the first open of the dialog. It asks only when a class is chosen.
- The text says: the class can prepare any spell on its list; there is nothing to choose now; the spells are on the
  Spells tab and on the printed sheet. Then the spells per day. The draft wording is in `epic-breakdown.md`, E2.2.
- A class with no per-day row at this level (a ranger of class level 1) gets the sentence that it casts no spells at
  this level yet. The model asks the class fact also when the engine has no per-day row.
- The dialog notice for such a class does not say "knows no spells", and does not name innate abilities when there
  are none.
- A wizard and a sorcerer keep their picker. The quotas and `draft_spell_options` are not touched.

## 4. The Spells view list (E2.3, P5)

**Today (proven).** The Spells tab lists only the saved picks (`spellsSelected`). A new druid has none, so the tab
shows bare level headings. The tab asks the class list of one routed class only.

**Design.**

- **The list is derived, never saved** (`decisions.md` D-9). For each class of the character with `knowsWholeList`,
  and each spell level whose per-day row is above 0, the tab lists every entry of that class list at that level.
- **Sources, all of them exist:**

  | Piece | Source |
  |---|---|
  | Castable levels | the engine's per-day rows; `castableSpellLevels(explanations, classId)` in `spellsTabModel.ts` |
  | The class list with levels | `list_class_spell_levels`, from `class_spell_list_entries(class_id)` |
  | School, level, components, description, book | `list_spells`, joined by the spell key |

- **The model.** `spellsTabModel.ts` gets one new function that turns the class list into derived rows. The existing
  resolver is fed with them. A derived row carries no "Prepared" or "Known" word and no "Forget" button.
- **The merge.** A saved pick that is on the list shows once, as a listed spell. A saved pick that is off the list
  stays visible with "Forget".
- **Every casting class.** The tab asks the class list of every class that has a per-day row, not only the routed
  one. `spellRoutingModel.ts` is not changed.
- **How it opens** (question O-1, the pick): one folding section per spell level, all text open inside a section,
  the Level and School filters on top.
- **Names.** A key of the internal stand-in form `Codex-Named Unit (...)` shows by the readable name of its
  converted rule, never by the key (`decisions.md` D-10).
- **"Add Spell"** on such a caster shows only when the override is on.
- **Size.** For a druid of class level 11 the list holds 474 spells
  (`python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/count_class_list.py druid 6`).
  How fast the tab is with that many rows was not measured; the card measures it.

## 5. The print layout for spells (E2.4, P4)

**Today (proven).** The Spells block is made in Rust and Typst:
`apps/desktop/src-tauri/src/print/blocks/spells.rs` and `apps/desktop/src-tauri/resources/print/looks/spells.typ`.
It reads only the saved picks. Per class it prints a table with one row per spell level; the column "Used" draws as
many boxes as the spells per day. The held spell names follow as a run-together paragraph, with no box near a name.
A druid with no saved pick prints no spell name at all.

**Design (ruling 13; `decisions.md` D-11).**

- **One line per known spell:** its boxes, then the name and the component codes. 9 pt, two columns.
- **Grouped by spell level.** A small heading per level carries the level, the DC and the per-day count. The heading
  repeats after a page break. The block is built as a Typst table, not with `columns()`: a table breaks over pages
  and repeats its heading.
- **Which spells.** For a whole-list caster: every entry of the class list at each level whose per-day row is above
  0, from `class_spell_list_entries`, by the answer of `knows_whole_list`. For a wizard: each book spell. For a
  sorcerer: each known spell.
- **How many boxes** (question O-3, the pick): as many as the spells per day of that level; one box at level 0. A
  spell of a level the character has no slots for prints its name with no box.
- **The row of boxes per level** (question O-4, the pick): it goes for a caster that prepares and stays for a caster
  with spells known.
- **Where** (question O-2, the pick): in the default section, where the Spells block is today.
- **The look reports its boxes.** The look's metadata gains a per-row box count, which the tests read. The test reads
  the number of rows from the class list; it does not hold a number.
- **Held picks off the list** print as today, without the false note "no spell list for this class" when the class
  has a list (`decisions.md` D-12).
- **Never into the save.** The whole list is not put into `spells_selected`. The Spellbook section stays as it is:
  full cards for saved picks only.
- **Names.** No printed name starts with `Codex-Named Unit`.

How long: about 4 to 6 pages for a druid of class level 11. That is the scout's estimate from letter widths; no PDF
was made. The card renders the druid sample's sheet once and writes the real page count.

## 6. The converter lane (E3.1, E3.2)

Both cards change the converter and write the whole tree `data/sheet_rules`. They run after E2.1, one at a time
(`decisions.md` D-13).

### 6.1 Gates that ask for more items than they list (E3.1, CODEX-517)

**Today (proven).** 51 gates in 23 files ask for at least N of fewer than N items
(`python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/walk.py data/sheet_rules | head -1`).
The helper `at_least` in `crates/codex-ingest/src/pcgen_import/sheet_rule/prereq.rs` writes the count with no look at
the number of items.

**Design (`decisions.md` D-15).** The change is in the converter, and only where the count is above the number of
items. The reader in `src/rules_core/sheet_rule.rs` is not changed. Five readings, tried in this order:

| # | Source shape | Converted as |
|---|---|---|
| 1 | The one item is the record's own key | a repeat limit that counts copies (`HeldCount` of the own rule against N) |
| 2 | All items are types | a count over the types together |
| 3 | A skill or weapon-proficiency count over a type | one sentence with the count, which never refuses |
| 4 | Else | all listed items (N becomes the number of items) |
| 5 | Two names glued by a missing comma; one name that is no record key | a small table of corrected item texts |

Reading 1 must use `HeldCount`: by the scout's reading `Holds{Rule,count}` ignores its count (**likely**; the card's
unit test proves it). Both add paths test the gate before the pick is added, so a limit of N allows the Nth pick.
The card also tests that a character who holds N copies still prints the Nth.

The Starfinder tree holds 1 gate of this shape (the same command with `data/starfinder-1e`). The card writes that
tree fresh and runs its `--check` itself, because no workflow does.

### 6.2 The sleuth's luck pool (E3.2, CODEX-516)

**Today (proven).** The luck record is words only. The PCGen data has no luck figure. The combined pool line shows
when 2 or more records with the tag `GritShared` are held, and the luck record has no such tag.

**Design (`decisions.md` D-17).**

- A correction table in the converter adds to the luck record: the tag, a variable for the luck points, and its
  value (the Charisma modifier, at least 1). It adds the luck term to the combined record.
- The table is applied when the source file is loaded
  (`crates/codex-ingest/src/pcgen_import/sheet_rule/closure.rs`), so that the define index and the tag index see the
  added tokens. Added later, the variable would convert to 0 (**likely**, by the scout's reading of the grit fix).
- A sleuth alone gets its points figure from a separate display record, granted only when fewer than 2 tagged
  records are held. This is how grit and panache do it.
- The new record moves pinned record counts. The card owns those pins and names each move.
- No row under `src/rules_core/pilot_compute/` (`decisions.md` D-14). No screen or print code: both read the
  converted line (**likely**; the card reads the line on both).

## 7. Chooser feats and the gnome's skill (E3.3, E3.4, E3.5)

**Chooser feats (E3.3).** Today `weapon_target_refusal` in `apps/desktop/src-tauri/src/feat_catalog.rs` refuses only
weapon feats; a skill, school or power feat takes any text or none. The create form marks such a feat "choose on the
sheet after creation". The engine knows 15 chooser feats
(`awk '/pub const CHOOSER_FEAT_CONTRACTS/,/^];/' src/rules_core/feat_effects.rs | grep -c 'feat_key:'`). Design: the
refusal covers every chooser feat. The skill list and the school list move into Rust, because a backend guard needs
them; the front end reads them from there or keeps its own with a test that both agree (the card picks and says
which). The create form asks for the skill or the school under Feats, as it does for a weapon. The import writes its
picks past the guard, so old and imported characters load.

**Weapon feats that follow another feat (E3.4).** The list for Weapon Specialization and Greater Weapon Focus is the
weapons of the character's Weapon Focus picks. The list for Greater Weapon Specialization is the weapons of the
Weapon Specialization picks. The list function now needs the character's picks, so its two call sites in
`character_hub.rs` change. The request from the front end changes too: today `listWeaponTargetsForFeat` carries only
the Exotic Weapon Proficiency picks (`grep -n exoticPicks apps/desktop/src/boundary/listWeaponTargets.ts`), so the
create form and the sheet must send the picks of the followed feat. Creation, the sheet and level-up use the same
list.

**The gnome's Knowledge skill (E3.5).** The card starts with a probe: on a saved gnome with the Academician trait,
which parts does Knowledge (engineering) show, and is there a place to name the skill? The cause is half open
(**guess**: no reader for the trait's pick). Then: the import maps the line to the trait's pick in
`crates/codex-ingest/src/pcg_import/map.rs`; the chosen skill gets +2 with its source named. The difference to
PCGen is one ruled row (question O-7). If the probe finds that a new pick screen is needed, the card ends `partial`
with the import half done.

## 8. Tools (E4.1, E4.2, E4.3) and the screen rows (E7.1)

**A launched app belongs to one agent (E4.1).** Today the display number is derived from the agent's name, with 30
slots, and two names can get one display
(`for a in stc51-e8-1f stc51-e8-1p; do echo $a $(( 60 + $(cksum <<<"$a" | cut -d' ' -f1) % 30 )); done` prints 88
twice). Design, all in `apps/desktop/.claude/skills/run-desktop/driver.sh`:

- The display is claimed at launch: `Xvfb -displayfd` picks a free one and the number goes into the agent's state
  file. The dev port follows it. An agent with no state file has no app; `stop` kills only the pids of its own state
  file.
- The launch clock does not count a second while `cargo` or `rustc` runs below the agent's own launch. One outer
  limit, with its own variable, ends a hung build.
- `lib/driver.mjs` and `run.mjs` need no change if `_app_pid` prints nothing without the agent's state file
  (**likely**).

**The ruled-rows tool (E4.2).** Two rows of `scripts/oracle_harness/pcg_import_parity/ruled_rows.tsv` go from
`ruled` to `fix`, with a decision text (`decisions.md` D-24). The two ledgers stay byte-equal. A new test runs
`main(["--check"])` on the committed files. One import-path line makes the test run from the repo root.

**Script tests in the PR check (E4.3).** One new job `script-tests` in `.github/workflows/pr-tests.yml`; the summary
job `report` needs it. The job needs the full git history, the pinned PCGen data, and the Python packages the tests
import, with pins. The same card adds `--no-fail-fast` to the desktop test step and a step that runs the Starfinder
tree's freshness check. `scripts/tests/test_pr_tests_workflow.py` pins the job list and changes in the same commit.
No new `verify.sh` stage (`decisions.md` D-25).

**Screen rows (E7.1).** `apps/desktop/scripts/ui-smoke/spec.json` has one writer. For a Pathfinder row that clicks
Create and then goes on with `Back`, `Load Character`, the name and `Load`: those steps go, because the row is on
the sheet already. A row that expected "<name> is ready" expects the sheet's own text. A row that stood on `Back`
after a create uses the sheet's close. The rows of the two other systems stay. This is the scout's plan per row
(**likely**; no row was tried).

## 9. The owner map and the write-scope check (E5.1, E5.2)

**Today (proven).** No owner map exists. `scripts/receipt_return_check.py` refuses a changed file outside a card's
list of exact paths; it takes no glob and no part name and sees no uncommitted file. The only git hook guards names.

### 9.1 The map format

One checked-in file, `scripts/owner-map.toml`, read by `scripts/owner_map.py` with Python's `tomllib`.

```toml
# The first rule that matches a file wins.
# `*` stays inside one path segment. `**` crosses segments. `?` is one letter.
# `{name}` is one path segment and becomes the part `<part>:<segment>`.
[[part]]
name = "pf1e-book:{book}"
kind = "part"            # part | shared | record
owns = ["data/corpus/{book}/**"]

[[part]]
name = "app-shell"
kind = "shared"
handling = "one-owner"   # for shared only: generate | split | one-owner
owns = ["apps/desktop/src-tauri/src/main.rs"]
```

- The parts are those of `decisions.md` D-27. A new book needs no edit of the map.
- A catch-all rule (such as the rest of `tests/`) says "not claimed by another part". It does not say "proven
  Pathfinder". The tool lists the files that only a catch-all places.
- The folder word of the third built-in system is a guarded word. The map does not spell it: its globs use `?` for
  one letter, and `validate` proves that each glob still matches files.
- `changed_files` and the table `BROAD` are imported from `scripts/affected_tests.py`, not copied.

### 9.2 The commands

| Command | What it does | Exit |
|---|---|---|
| `owner_map.py place <file>...` | prints the owner of each file | 0 |
| `owner_map.py count` | files per part, and a total that equals `git ls-files \| wc -l` | 0 |
| `owner_map.py validate` | fails on a tracked file with no rule, on a glob that matches no file, and on a `BROAD` file in a part with no written exception | 0 or 1 |
| `owner_map.py check --part <part> --base <ref> [--package <folder>]` | the write-scope check | 0, 1 or 2 |

### 9.3 The write-scope check

- **Input.** One or more part names and a base. It reads commits since the base, uncommitted files and untracked
  files, with renames shown as both paths.
- **Answer.** Exit 0: every changed file is inside the parts. Exit 1: one line per foreign file, with its owner.
  Exit 2: bad input or an unknown part.
- **Always allowed.** The session's own package folder (`--package`) and its own retro event file. Not all of
  `docs/stc/`.
- **The map comes from the base commit**, so a session cannot widen its own part. If the base has no map, the check
  reads the tree and says so.
- **Where it runs.** In the dispatch prefix: before the first commit and before each push. In the job `changes` of
  the PR check: it reads a line `Write-scope: <parts>` from the pull request body. `Write-scope: lead <reason>`
  passes for a join or a package pull request. No line fails and says what to add. The body is untrusted text: it
  reaches the script by an environment variable only. The job reads the body fresh at run time with `gh api`, as
  it already reads the file list (`grep -n 'gh api' .github/workflows/pr-tests.yml`), not from the event payload.
  The workflow has no `types:` line, so an edit of the body starts no run; after the session adds the line, a
  re-run of the job sees it.
- **No git hook** (`decisions.md` D-28).
- **In STC-52 the check is built, not yet used on the cards.** The cards of this package are held apart by the
  serial-files table. STC-53 is its first real use.

### 9.4 The plan and the cloud start (E5.3, E5.4)

E5.3 writes two pages: `docs/architecture/parts.md`, which a fresh session starts from, and
`artifacts/epic_5/split-plan.md`, which decides the points of `decisions.md` D-30. E5.4 proves the start once: one
fresh cloud session works from the parts page alone. The setup it needs becomes `scripts/cloud_setup.sh`. What a
cloud session lacks today is listed in `artifacts/cycle_0/scout-owner-map-and-scope-check.md`, section 7.

## 10. The count for the one rule-data language (E6.1, E6.2, E6.3)

**Today (proven).** Two languages hold rules as data. The sheet-rule language has 210 kinds in 25 enums
(`python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/kinds.py schema | tail -1`).
Pathfinder data uses 197 of the 210 in 101,468 rules (the same script with `use data/sheet_rules`, first two
lines). The pack language is small and has no game word in it. The three samples of ruling 7 do not give the same
unit: the small book is converted rules, a parked system is raw PCGen tokens, the existing pack repo is already in
the pack language. The bridge for the parked systems is the converter's mapping table
(`data/token_mapping/mapping-table.v1.json`).

**Design of the count (`decisions.md` D-32).**

- **The unit.** One row per kind of the sheet-rule language, plus one row per gap class of the third sample that no
  kind covers. And the other direction: one row per shape of the pack language, with "can the sheet-rule language
  say it".
- **The file.** `artifacts/epic_6/rule-kinds.tsv`, with these columns: enum; kind; uses in all Pathfinder rules;
  uses in the small book; token types of the parked systems that map here; the third sample's gap class; verdict;
  how, or which change; prints.
- **Verdicts.** `yes`: the schema accepts it and the engine computes it today; the cell names the field or
  function. `change`: a 1.x version could add it; the cell names the change. `no`: it needs a new major version or a
  part the pack engine does not have. A kind a pack can only print as text is not `yes`.
- **The checker.** `artifacts/epic_6/rule_kind_count.py --check` passes when every kind has exactly one verdict row,
  every `yes` names a place, every `change` names a change of the list, and the use counts equal a fresh walk.
  `--selftest` shows that it fails when one row is deleted. It stays in `artifacts/`: it is a one-time count.
- **The samples.** The small book `qadira_gateway_to_the_east`; all ten parked systems by script and `gaslight` by
  hand; the existing pack repo by its own list of gaps. That repo is private: counts and function words only enter
  this repo.
- **The rule for the pick** is fixed before the count runs (D-32). The decision page `artifacts/epic_6/one-language.md`
  applies it. The operator makes the pick (question O-11).

The scout's draft verdicts cover 108 of the 210 kinds, 63 of them `yes`
(`python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/cover.py data/sheet_rules/qadira_gateway_to_the_east | head -1`).
They are a draft from reading, not proven.

**The design for ruling 6 (E6.3)** is one page, `artifacts/epic_6/pack-design.md`. It builds nothing. What it must
decide is listed in `epic-breakdown.md`, E6.3, and `decisions.md` D-33.

## 11. The run record and its checker (E6.4, E6.5, E7.2)

**Today (proven).** Each package writes `release-notes.md` with a section "User-Visible Changes" in free words. A
validator exists, `scripts/tranche/validate-tranche-notes.py`; it checks seven headings. The pull request check and
the build already run it on the notes that `docs/stc/current-release.json` names. Its own test runs in no workflow.

**The format (`decisions.md` D-34).** One section, `## What changed for a player`, between "Summary" and
"User-Visible Changes". It holds exactly one fenced block whose info string is `json player-changes`:

```json
[
  {"system": "pathfinder-1e", "since": "0.52", "text": "A druid's Spells tab lists every spell the druid can prepare."}
]
```

| Key | Rule the checker holds |
|---|---|
| `system` | one id of a built-in system, or `rule-packs`, or `all` |
| `since` | `0.<package number>` (the first build of that line) or `0.<package number>.<build>`; the package number must equal the `bundle_id` of the notes |
| `text` | one line, 1 to 300 characters, in player words: no card, package or decision id, no repo path, no code mark |

- Exactly these three keys. An empty list says that nothing changed for a player. A missing section fails, and so
  does a second block.
- **The system ids are read at run time** from `src/rules_core/game_system.rs`. The checker spells none of them,
  because one is a guarded word. If the file cannot be read, or no id is found, the checker fails; it does not fall
  back to a list.
- **The checker is the validator that exists**, extended. Its report line gains the number of player changes. No
  gate work is needed: both gates already run it.
- **The first example** is the STC-51 notes. The checker and that block land in one commit, or the release-notes
  check is red while `current-release.json` names STC-51. Each player line is checked against its source line in
  that file.
- **The test runs in a gate.** `.github/workflows/release-tooling-tests.yml` gains the path and runs
  `scripts/tranche/tests`.
- A tried diff is `artifacts/cycle_0/scout-tools/run-record.diff`. In it the third id is a stand-in, so it does not
  apply as it stands.

**A reader outside the repo** lifts the block with one line:
`awk '/^```json player-changes$/{f=1;next} /^```$/{f=0} f' <release-notes.md>`.

**Skills and templates (E6.5).** The change to the three files outside the repo is prepared as
`artifacts/epic_6/skills.diff`. Applying it waits for the operator's yes (`decisions.md` D-35, question O-13).

**This package's own notes (E7.2)** are the second example. E7.2 also moves the version surfaces to `0.52.0` and
`docs/stc/current-release.json` to this package (`decisions.md` D-38).

## 12. Does not cover

- Nothing here was built, run or printed. Each "Design" is a plan; each "Today" is a reading of code, except where a
  command is given.
- The causes marked **likely** or **guess** are not proven. The card proves each first.
- The class lists themselves were not checked for a missing or wrong spell. Domain spells, a shaman's spirit magic
  and archetype changes of a class list are not in the derived list.
- The text the app serves for each spell of the druid list was not checked; only the source tables were.
- The page count of the print and the speed of the Spells tab are not measured.
- The owner map separates writing. It does not separate building or test cost: all code still compiles as one
  workspace.
- The run-record checker holds the form. It cannot see a false statement, a missing change or a wrong game system.
- The language count does not see rules that are hand-written Rust and in no data.
