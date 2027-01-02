---
title: STC-52 — epic breakdown
artifact_type: epic-breakdown
bundle_id: STC-52
date: 2027-01-01
---

# STC-52 — epic breakdown

The card set is `artifacts/cycle_0/card-plan.json`: 26 cards
(`python3 -c "import json;print(json.load(open('docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/card-plan.json'))['card_count'])"`).
This page does not add, drop or re-scope a card. A change to the set goes into the JSON first, then here.
`python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/plan_check.py check` checks the JSON
against the repo; the same script with `breakdown-check` fails when sections 1 and 4 of this page differ from the
JSON.

## YouTrack cards

Epic CODEX-526. Status lives only in YouTrack.

| Card | YouTrack |
|---|---|
| E1.1 | CODEX-527 |
| E1.2 | CODEX-528 |
| E2.1 | CODEX-529 |
| E2.2 | CODEX-530 |
| E2.3 | CODEX-531 |
| E2.4 | CODEX-532 |
| E3.1 | CODEX-533 |
| E3.2 | CODEX-534 |
| E3.3 | CODEX-535 |
| E3.4 | CODEX-536 |
| E3.5 | CODEX-537 |
| E4.1 | CODEX-538 |
| E4.2 | CODEX-539 |
| E4.3 | CODEX-540 |
| E5.1 | CODEX-541 |
| E5.2 | CODEX-542 |
| E5.3 | CODEX-543 |
| E5.4 | CODEX-544 |
| E6.1 | CODEX-545 |
| E6.2 | CODEX-546 |
| E6.3 | CODEX-547 |
| E6.4 | CODEX-548 |
| E6.5 | CODEX-549 |
| E7.1 | CODEX-550 |
| E7.2 | CODEX-551 |
| E7.3 | CODEX-552 |

## 1. Parallel and serial map

A card starts when every card it waits for is `Done` and no card of its "Never at the same time as" line is `In Progress`. Tier is the
model set by name on the agent call. "one at a time with" names the cards that edit the same file (section 3).
The YouTrack ids are in `youtrack.md`.

| Epic / Cycle | Parallel? | Tier | Notes |
|---|---|---|---|
| **E1: The new-character form: no withheld lines, and Create opens the sheet** (first goal) | | | |
| E1.1 Race roster: a creature held back by rule is not a fault line (P1) | yes, but one at a time with E3.3, E3.4 | opus | small; waits for nothing; serves P1 |
| E1.2 Create Character opens the new character's sheet (P2, Pathfinder) | no: after E1.1, one at a time with E2.2, E2.3, E3.3 | opus | medium; waits for E1.1; serves P2 |
| **E2: A caster that prepares from its whole class list: the fact, the message, the Spells tab, the print** (first goal) | | | |
| E2.1 The class record states "knows its whole list", and the app serves it | yes, but one at a time with E3.1, E3.2 | opus | medium; waits for nothing; serves P3, P4, P5, ruling 13 |
| E2.2 Creation: a clear message for a caster that prepares from its whole list (P3) | no: after E2.1, one at a time with E3.3, E3.4 | opus | small; waits for E1.2, E2.1; serves P3, ruling 13 |
| E2.3 Spells tab: every known spell of a whole-list caster, with its description (P5) | no: after E2.1, one at a time with E3.3, E3.4 | opus | medium; waits for E1.2, E2.1; serves P5, ruling 13 |
| E2.4 Print: each known spell on its own line with its boxes (P4) | yes-after-E2.1 | opus | medium; waits for E2.1; serves P4, ruling 13 |
| **E3: Pathfinder cards that waited: gates, the luck pool, chooser feats, the gnome's skill** (first goal) | | | |
| E3.1 Converter: a count over fewer items than it asks for becomes a rule a player can meet, or a limit that works (CODEX-517) | no: after E2.1, one at a time with E3.2 | opus | medium; waits for E2.1; serves CODEX-517 |
| E3.2 A sleuth's luck points print, and count in the combined pool (CODEX-516) | yes-after-E3.1 | opus | medium; waits for E3.1; serves CODEX-516 |
| E3.3 Every chooser feat names a real target and can be taken at creation (intake row 5.10) | no: after E1.2, one at a time with E1.1, E2.2, E2.3, E3.4, E3.5 | opus | medium; waits for E1.2; serves intake row 5.10 |
| E3.4 A weapon feat that follows another feat lists the weapons that feat holds (intake row 5.10) | no: after E3.3, one at a time with E1.1, E2.2, E2.3, E3.5 | opus | small; waits for E3.3; serves intake row 5.10 |
| E3.5 A gnome's chosen Knowledge skill gets its +2, and the import reads the line (intake row 5.8) | yes, but one at a time with E3.3, E3.4 | opus | medium; waits for nothing; serves intake row 5.8 |
| **E4: Tools a session needs to run alone** (second goal, tools) | | | |
| E4.1 A launched app belongs to one agent, and the launch limit does not count the build (CODEX-521, cold build, CODEX-389) | yes-always | opus | medium; waits for nothing; serves CODEX-521, cold-build launch limit, CODEX-389 |
| E4.2 The ruled-rows tool and the ledgers agree, and a test keeps them so (CODEX-525) | yes-always | sonnet | small; waits for nothing; serves CODEX-525 |
| E4.3 The PR check runs every Python script test, and the Starfinder tree's freshness (CODEX-178, intake rows 5.13 and 5.15) | no: after E3.1, one at a time with E5.2 | opus | medium; waits for E4.2, E3.1; serves CODEX-178, intake row 5.13, intake row 5.15 |
| **E5: The owner map, the write-scope check and the split plan** (second goal, planning) | | | |
| E5.1 The owner map: every tracked file has a part | yes-always | opus | medium; waits for nothing; serves ruling 1, ruling 4 |
| E5.2 The write-scope check stops a session that writes outside its part | no: after E5.1, one at a time with E4.3 | opus | small; waits for E5.1; serves ruling 1, ruling 4 |
| E5.3 The split plan, and the parts page a fresh session starts from | yes-after-E5.1 | opus | medium; waits for E5.1; serves ruling 1, ruling 4, intake row 5.15, intake row 5.9 |
| E5.4 A fresh cloud session starts from the parts page and passes the scope check, once | yes-after-E5.3 | opus | medium; waits for E4.1, E5.2, E5.3; serves ruling 4 |
| **E6: The one rule-data language, the pack design and the run record** (second goal, planning) | | | |
| E6.1 Count what the pack language cannot say, on three samples, in both directions | yes-always | opus | medium; waits for nothing; serves ruling 7 |
| E6.2 The decision page for the one rule-data language | yes-after-E6.1 | opus | small; waits for E6.1; serves ruling 7 |
| E6.3 One design for pack sameness levels 2 and 3 and the engine split | yes-after-E5.3 | opus | medium; waits for E6.2, E5.3; serves ruling 6, intake rows 5.1 to 5.4, intake row 5.9, STC-46 items L-1 to L-4 |
| E6.4 The run record: a player part a program can read, checked in both gates (ruling 10) | yes-always | sonnet | small; waits for nothing; serves ruling 10 |
| E6.5 The template and skill changes, prepared as a diff for the operator | yes-after-E5.2 | sonnet | small; waits for E6.4, E5.2; serves ruling 10, intake row 5.15, intake item 8 |
| **E7: Closure** (closure) | | | |
| E7.1 Closure: screen-test rows for every changed screen, run once | yes-after-E4.1 | opus | medium; waits for E1.1, E1.2, E2.2, E2.3, E2.4, E3.1, E3.2, E3.3, E3.4, E3.5, E4.1; serves P1, P2, P3, P5, intake row 5.10 |
| E7.2 Closure: the docs, the release notes and the version say what the code now does | yes-after-E7.1 | sonnet | small; waits for E4.2, E4.3, E5.1, E5.2, E5.3, E5.4, E6.1, E6.2, E6.3, E6.4, E6.5, E7.1; serves ruling 10, intake item 8 |
| E7.3 Closure: board, branch sweep, pull request into develop, build watch | yes-after-E7.2 | sonnet | small; waits for E7.2; serves CODEX-516, CODEX-517, CODEX-521, CODEX-525, CODEX-178, CODEX-436 |

**How it runs, in words.**

- **At the start, side by side:** E1.1, E2.1, E3.5, E4.1, E4.2, E5.1, E6.1 and E6.4. No two of them are on each
  other's "Never at the same time as" line. They share no file that is held by turn. E5.1 and E6.4 both add a row
  to the test inventory, which is shared by merge (section 3). E3.5 starts on its own files; it takes
  `character_hub.rs` only if its probe needs it, and only when the lead gives the turn after E1.1. Three of them
  need cargo at once at most (the host's limit); the door makes a fourth wait.
- **The form and hub chain:** E1.1, then E1.2, then E2.2, then E3.3, then E3.4. E3.5 takes `character_hub.rs` between E1.1 and E3.3 if its probe needs the file. E3.4 also changes the form and the sheet file, after E3.3.
- **The converter lane:** E2.1, then E3.1, then E3.2. One at a time: each writes the whole rule tree.
- **After E2.1:** E2.2, E2.3 and E2.4 side by side (E2.2 and E2.3 also wait for E1.2).
- **The planning, beside all of that:** E5.1, then E5.2 and E5.3, then E5.4; E6.1, then E6.2, then E6.3; E6.4, then
  E6.5. Its files are scripts, workflows and docs. It meets the fix cards in no file but the test inventory
  (section 3). E5.4 also waits for E4.1 (one docs page, E4.1 first).
- **Closure:** E7.1, then E7.2, then E7.3. E7.1 waits for every fix card (E1, E2, E3) and for E4.1. E7.2 waits
  for E7.1 and for every card of E4, E5 and E6 that is still in the plan. So the merge of E7.3 has every card of
  the plan upstream: each is `Done`, or the lead moved it and took it out of the waits (section 2). E4.3 is the
  one planned exception: its wait is met by its planned `partial`, and its last item is proven in E7.3.

## 2. The ruling-12 checkpoints

Operator, ruling 12: *"if it's starting to look like we can't get it done by Sunday, we keep the STC-51 bugs and kick
all the planning to the next sprint"*. The lead makes the call at fixed times, by a test. All times are UTC; the
operator's zone is 5 hours behind. The full rule is `decisions.md` D-3.

| Checkpoint | Time (UTC) | Test | If the test fails |
|---|---|---|---|
| C0 | Saturday 2027-01-02 11:00 | Is E2.1 `complete`? | The lead switches E2.1 to the derived rule (`decisions.md` D-8), so that E2.2, E2.3 and E2.4 can start |
| **C1** | **Saturday 2027-01-02 17:00** | **How many of the 6 P cards (E1.1, E1.2, E2.1, E2.2, E2.3, E2.4) have a receipt with status `complete`?** | **Fewer than 4: the lead drops the planning. Every card of E5 and E6 that is not Done moves to STC-53 as one block. A tool card (E4) that is not yet In Progress moves with it: the lead's widening of ruling 12, question O-15** |
| C2 | Saturday 2027-01-02 23:00 | Is every card of E1, E2 and E3 `complete`? An E3.5 that is `partial` by plan is counted apart and does not fail the test | No new card starts. The planning is dropped as at C1 if it still runs. A P card that is open keeps every free agent. For each open card of E3 the lead asks the operator (tag `needs-todd`): hold the close, or move the card. E7.1 starts on what is merged |
| C3 | Sunday 2027-01-03 06:00 | Is the pull request `tranche-52 -> develop` open? | The lead tells the operator the new time and what is open, and asks about each E4 card that still holds E7.2: hold the close, or move it |

**The planning cut-off. It is not a clock time and it does not depend on a failed test.** At the moment E7.1 is
`complete`, every card of E5 and E6 that is not `Done` moves to STC-53 as one block, by the steps of C1, before E7.2
is dispatched. A tool card (E4) that is not yet `In Progress` moves with it (O-15); one that is `In Progress`
finishes, and E7.2 waits for it. So a late planning card can neither hold the close without a limit nor be merged
over. The cards that move are the ones this prints:
`for c in E5.1 E5.2 E5.3 E5.4 E6.1 E6.2 E6.3 E6.4 E6.5; do grep -q -E '^- \*\*Status:\*\* complete' docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_${c:1:1}/${c}_cycle_receipt.md 2>/dev/null || echo $c; done`.

**E3.5 at C2.** E3.5 may end `partial` by plan (its item 5). The lead asks the operator about it at once, when the
receipt lands, not at C2. At C2 the count then prints 10, the card that is missing is E3.5, and
`grep -c -E '^- \*\*Status:\*\* partial' docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_3/E3.5_cycle_receipt.md`
prints `1`: C2 passes, and the planning is not dropped for it.

The count for C1:
`for c in E1.1 E1.2 E2.1 E2.2 E2.3 E2.4; do grep -l -E '^- \*\*Status:\*\* complete' docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_${c:1:1}/${c}_cycle_receipt.md 2>/dev/null; done | wc -l`.

The first goal never moves at a checkpoint. A planning card that moves leaves the Epic and the board in the same
step, gets the tag `STC-53-intake`, is added to `later_package` of the card plan, and is taken out of the waits of
E7.2 and, for E5.2, out of the "Never at the same time as" line of E4.3.

Figures the cards start from, each run at package build on `tranche-52`:

- 46 of 326 screen-test rows click "Create character"
  (`python3 -c "import json;d=json.load(open('apps/desktop/scripts/ui-smoke/spec.json'))['rows'];print(len(d),sum(any(s.get('op')=='click' and s.get('target')=='Create character' for s in r.get('steps',[])) for r in d))"`).
  By the scout's split 21 of the 46 are Pathfinder rows; E7.1 counts them again.
- 113 Python script test files, 93 of them in no `verify.sh` stage (`git ls-files 'scripts/tests/test_*.py' | wc -l`;
  `for f in scripts/tests/test_*.py; do grep -v '^ *#' scripts/verify.sh | grep -q "$(basename $f)" || echo $f; done | wc -l`).
- 51 gates in 23 files ask for more items than they list
  (`python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/walk.py data/sheet_rules | head -1`).
- A druid of class level 11 knows 474 spells at spell levels 0 to 6
  (`python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/count_class_list.py druid 6`).

## 3. Files with more than one owner, and their order

There are two kinds of rows. **By turn:** a row with an order (`->`). Two cards never hold such a file at the same
time; the order is the landing order, and a wait or a "Never at the same time as" line holds it. Where a file is
large, each card owns the functions named; it does not edit another card's functions. **By merge:** a row that says
"shared by merge". Those cards may run at the same time; each edits its own lines, and the later card solves a
conflict at its merge. The rows by merge are two architecture pages, the test inventory and `progress.md`. The pairs
that can meet there: E1.2 and E2.4, and E2.3 and E2.4 (`docs/architecture/desktop-app.md`); E5.2 and E6.4
(`docs/architecture/testing.md`); E5.1 and E6.4 (the test inventory).

| File | Cards | Order |
|---|---|---|
| `apps/desktop/src-tauri/src/character_hub.rs` | E1.1, E3.5, E3.3, E3.4 | E1.1 -> E3.5 (only if its probe needs the file; it starts beside E1.1 on other files) -> E3.3 -> E3.4 |
| `apps/desktop/src/characterHub/CreateCharacterForm.tsx` | E1.1, E1.2, E2.2, E3.3, E3.4 | E1.1 -> E1.2 -> E2.2 -> E3.3 -> E3.4 (E3.3 may go before E2.2 only while E2.1 is not Done) |
| `apps/desktop/src/characterHub/CharacterSheet.tsx` | E1.2, E2.3, E3.3, E3.4 | E1.2 -> E2.3 -> E3.3 -> E3.4 |
| `apps/desktop/src/characterHub/createLayout.test.ts` | E1.1, E1.2 | E1.1 -> E1.2 |
| `crates/codex-ingest/src/pcgen_import/sheet_rule/convert.rs` | E2.1, E3.1, E3.2 | E2.1 -> E3.1 -> E3.2 (the converter lane) |
| `data/sheet_rules/**` (a whole-tree write) | E2.1, E3.1, E3.2 | E2.1 -> E3.1 -> E3.2; the program writes it, never a hand |
| `src/rules_core/sheet_rule.rs` | E2.1, E3.1, E3.2 | E2.1 (one const) -> E3.1 (held_record_gate and two tests; lead's grant, decisions.md D-44) -> E3.2 (tests only) |
| `apps/desktop/src/characterHub/spellDialogModel.test.ts` | E2.1, E2.2 | E2.1 (the new DTO field) -> E2.2 |
| `apps/desktop/src/characterHub/spellsTabModel.test.ts` | E2.1, E2.3 | E2.1 (the new DTO field) -> E2.3 |
| `apps/desktop/src-tauri/src/feat_catalog.rs` | E3.3, E3.4 | E3.3 -> E3.4 |
| `apps/desktop/src/characterHub/featTargetOptions.ts` | E3.3, E3.4 | E3.3 -> E3.4 |
| `apps/desktop/src/characterHub/featTargetOptions.test.ts` | E3.3, E3.4 | E3.3 -> E3.4 |
| `apps/desktop/src-tauri/src/class_spell_levels.rs` | E2.1, E2.3 | E2.1 -> E2.3 (tests only) |
| `.github/workflows/pr-tests.yml` | E5.2, E4.3 | E5.2 -> E4.3 (E4.3 alone if E5.2 is dropped) |
| `scripts/tests/test_pr_tests_workflow.py` | E5.2, E4.3 | E5.2 -> E4.3 |
| `scripts/owner_map.py` | E5.1, E5.2 | E5.1 -> E5.2 |
| `docs/architecture/desktop-app.md` | E1.2, E2.3, E2.4 | shared by merge, not by turn: the cards may run at one time; each owns its own lines (Character flow; the Spells tab line; the print's spells lines); a conflict is solved at the merge by the later card |
| `docs/architecture/testing.md` | E5.2, E6.4 | shared by merge, not by turn: the cards may run at one time; each owns its own lines; a conflict is solved at the merge by the later card |
| `docs/architecture/getting-started.md` | E4.1, E5.4 | E4.1 (the display lines) -> E5.4 (the cloud start); E5.4 waits for E4.1 |
| `docs/architecture/parts.md` | E5.3, E5.4 | E5.3 makes it -> E5.4 |
| `docs/testing/test-inventory.md` | every card that adds, moves or deletes a test file | shared by merge, not by turn; rendered from the .tsv by the same card in the same step; never edited by hand |
| `docs/testing/test-inventory.tsv` | every card that adds, moves or deletes a test file | shared by merge, not by turn: the card itself, at its merge, after a fetch: it adds its row, runs `python3 scripts/test_inventory.py render` and `check`, and on a conflict takes the branch's file, adds its row again and renders again |
| `apps/desktop/scripts/ui-smoke/spec.json` | E7.1 | E7.1 only |
| `docs/stc/stc-52-pathfinder-fixes-and-system-parts/decisions.md` | the lead, E6.2 | one writer at a time; the lead gives the turn |
| `docs/stc/stc-52-pathfinder-fixes-and-system-parts/progress.md` | every card | each card appends its own lines at its merge, after a fetch |

`character_hub.rs` is the file most cards touch. Its holders, in order, and what each owns:

| Card | Owns in `character_hub.rs` |
|---|---|
| E1.1 | `RaceCreationRosterResponse`, `monster_race_roster`, `build_race_creation_roster`, the three roster tests |
| E3.5 | `resolve_alternate_trait_choices`, `sheet_lines_for` and one test (lead's grant, `decisions.md` D-43) |
| E3.3 | the two call sites of `weapon_target_refusal`, the tests that pin the chooser guard |
| E3.4 | the same two call sites |

The same for `CreateCharacterForm.tsx`:

| Card | Owns in the form |
|---|---|
| E1.1 | the comment above the "Races not offered" block |
| E1.2 | `handleSubmit`, the `onCreated` prop types, the saved panel |
| E2.2 | the Spells box and the Spells dialog notice |
| E3.3 | the Feats part |
| E3.4 | the weapon list request in the Feats part |

And for `CharacterSheet.tsx`:

| Card | Owns in the sheet file |
|---|---|
| E1.2 | one optional prop and the first value of the alert |
| E2.3 | `SpellsTab` |
| E3.3 | the feat target step |
| E3.4 | the weapon list request in the feat target step |

E2.1 and E2.2 do not edit `character_hub.rs`: E2.1 serves the new fact through
`apps/desktop/src-tauri/src/class_spell_levels.rs`, and E2.2 must not touch `draft_spell_options`.

E4.3 owns the red script tests it finds, by claim (`scripts/tests/test_*.py`). That glob never takes in
`scripts/tests/test_owner_map.py`, which E5.1 makes and E5.2 extends.

The test inventory is the one file that fix cards and planning cards both edit. The card that adds a test merges its
own row, at its merge, after a fetch (`decisions.md` D-22).

## 4. Cards

Each card lists what it serves, when it is done, the files it owns and the tests it runs. Every card's first test
step is the picker. A card ends with one of three statuses: `complete`, `partial` (every remaining item named by
cause) or `blocked-escalated` (it needs a ruling of the operator). Needing more time is `partial`, never
`blocked-escalated`.

### E1: The new-character form: no withheld lines, and Create opens the sheet

#### E1.1 Race roster: a creature held back by rule is not a fault line (P1)

- **Serves:** P1. **Size:** small. **Tier:** opus. **Group:** fix-P.
- **Waits for:** nothing. **Never at the same time as:** E3.3, E3.4.
- **Done when:**
  1. Rust, red first: in a healthy checkout `build_race_creation_roster().diagnostics` is empty and a new field `withheld` names every monster-table creature that is not offered. The three tests that read the old mixed list hold the new split: `grep -n -E 'fn (creation_roster_offers_every_ingested_race|every_offered_monster_race_agrees|every_monster_table_creature_is_offered_or_withheld_by_name)' apps/desktop/src-tauri/src/character_hub.rs` lists them.
  2. Frontend, red first: `createLayout.test.ts` proves that an empty `rosterDiagnostics` draws no "Races not offered" block and that one real fault line still draws it.
  3. The red box "No race could be read" and the fault lines of the race corpus still show. The form does not filter by text.
  4. The receipt holds the real number of withheld creatures, printed by the test `every_offered_monster_race_agrees_with_its_converted_record` with `--nocapture`, with its command.
- **Owned files:**
  - `apps/desktop/src-tauri/src/character_hub.rs`
  - `apps/desktop/src/characterHub/raceRoster.ts`
  - `apps/desktop/src/characterHub/createLayout.test.ts`
  - `apps/desktop/src/characterHub/CreateCharacterForm.tsx`
- **Tests:**
  - python3 scripts/affected_tests.py --base origin/tranche-52 (run what it prints through scripts/run_tests.sh; the output goes in the receipt)
  - (cd apps/desktop && npm test -- src/characterHub/createLayout.test.ts src/characterHub/raceCreationCoverage.test.ts src/characterHub/raceRoster.test.ts src/characterHub/rosterErrorMessage.test.ts)
  - cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- character_hub::tests::creation_roster character_hub::tests::every_offered_monster character_hub::tests::every_monster_table (through scripts/run_tests.sh)
  - (cd apps/desktop && npm run typecheck)
- **Must not touch:** which races are offered; src/rules_core/race_creation.rs; src/rules_core/race_resolver.rs; the class roster; apps/desktop/scripts/ui-smoke/spec.json (the screen row is E7.1's).
- **Notes:** First holder of character_hub.rs and of the form. In character_hub.rs it owns: `RaceCreationRosterResponse`, `monster_race_roster`, `build_race_creation_roster` and the three tests named above. In the form it owns only the comment above the "Races not offered" block. Scout record: docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-p1-p2-create-form.md. The withheld count of about 91 is the scout's estimate from data files (`python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/count_withheld.py .`); the card replaces it by the test's figure.

#### E1.2 Create Character opens the new character's sheet (P2, Pathfinder)

- **Serves:** P2. **Size:** medium. **Tier:** opus. **Group:** fix-P.
- **Waits for:** E1.1. **Never at the same time as:** E2.2, E2.3, E3.3.
- **Done when:**
  1. Test first: the choice "what happens after a create" is one pure function in `hubNavigation.ts`, tested in `hubNavigation.test.ts`: saved and opened gives the sheet; saved and not opened gives the form with a message; the player already left the form gives no jump.
  2. After a Pathfinder create the hub is in mode `sheet` for the new character: the bio save and the Custom save run first, then one `load_saved_character` call, then the switch. Close on the sheet goes to the Load list, which holds the character once.
  3. A refused create stays on the form with its reasons, as today.
  4. A failed bio or Custom save shows its warning on the sheet (one new optional prop of `CharacterSheet`).
  5. A failed open says that the character is saved and names Load Character. Create is not enabled again for the same draft, so a second click cannot save a copy.
  6. The "is ready" panel and the code that only feeds it are removed with their test cases. `docs/architecture/desktop-app.md` (section "Character flow" and its diagram) says what happens now.
- **Owned files:**
  - `apps/desktop/src/characterHub/CreateCharacterForm.tsx`
  - `apps/desktop/src/characterHub/CharacterHubPage.tsx`
  - `apps/desktop/src/characterHub/hubNavigation.ts`
  - `apps/desktop/src/characterHub/hubNavigation.test.ts`
  - `apps/desktop/src/characterHub/buildCreateCharacterOutcomeSurface.ts`
  - `apps/desktop/src/characterHub/buildCreateCharacterOutcomeSurface.test.ts`
  - `apps/desktop/src/characterHub/CharacterSheet.tsx`
  - `apps/desktop/src/characterHub/createLayout.test.ts`
  - `docs/architecture/desktop-app.md`
- **Tests:**
  - python3 scripts/affected_tests.py --base origin/tranche-52 (run what it prints through scripts/run_tests.sh; the output goes in the receipt)
  - (cd apps/desktop && npm test) (the picker has no rule for CharacterHubPage.tsx and widens to the whole frontend set)
  - (cd apps/desktop && npm run typecheck)
- **Must not touch:** Rust code; the create request; the order bio, Custom, open; the Load screen; the two other systems' create forms (decisions.md D-6); apps/desktop/scripts/ui-smoke/spec.json.
- **Notes:** Second holder of the form. In CharacterSheet.tsx it owns one optional prop and the first value of the sheet's alert; the Spells tab is E2.3's. The screen rows that click Create break until E7.1 changes them (46 of 326 rows click Create: command in epic-breakdown.md section 2); no workflow runs those rows.

### E2: A caster that prepares from its whole class list: the fact, the message, the Spells tab, the print

#### E2.1 The class record states "knows its whole list", and the app serves it

- **Serves:** P3, P4, P5, ruling 13. **Size:** medium. **Tier:** opus. **Group:** fix-P.
- **Waits for:** nothing. **Never at the same time as:** E3.1, E3.2.
- **Done when:**
  1. Converter, red first: a PCGen class line with `KNOWNSPELLS` and any `LEVEL=n`, n of 1 or more, gives the class record the fact `KnowsWholeList`. `LEVEL=0` alone does not. The existing assert that no `#known_spell_` line is added still holds.
  2. The data is written by the program: `cargo run --locked --release -p codex-ingest --bin sheet_rule_convert -- --write`, then `-- --check` exits 0. The receipt lists every changed file of `git diff --stat origin/tranche-52 -- data/`; a file that is not a class record or a stamp is named with its reason.
  3. Desktop, red first: `list_class_spell_levels` answers `knowsWholeList: true` for cleric, druid, paladin, ranger, warpriest, shaman, antipaladin and adept, and false for wizard, sorcerer, magus, witch, hunter, fighter and rogue (unit test in `class_spell_levels.rs`).
  4. One reader for all callers: `pub(crate) fn knows_whole_list(class_id)` in `class_spell_levels.rs`. The print (E2.4) and the DTO use it. The TypeScript twin holds the field; the four hand-built DTO tests compile.
- **Owned files:**
  - `crates/codex-ingest/src/pcgen_import/sheet_rule/convert.rs`
  - `src/rules_core/sheet_rule.rs`
  - `data/sheet_rules/*/class/*.json` (written by the converter only)
  - `data/sheet_rules/_tokens.json` and the generated stamps (written by the converter only)
  - `apps/desktop/src-tauri/src/class_spell_levels.rs`
  - `apps/desktop/src/boundary/loadClassSpellLevels.ts`
  - `apps/desktop/src/characterHub/spellDialogModel.test.ts`
  - `apps/desktop/src/characterHub/spellsTabModel.test.ts`
  - `apps/desktop/src/characterHub/spellPickerOffering.test.ts`
  - `apps/desktop/src/characterHub/addSpellAffordanceModel.test.ts`
- **Tests:**
  - python3 scripts/affected_tests.py --base origin/tranche-52 (run what it prints through scripts/run_tests.sh; the output goes in the receipt)
  - cargo test -p codex-ingest --lib -- pcgen_import::sheet_rule::convert::
  - cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- class_spell_levels::
  - (cd apps/desktop && npm test -- src/characterHub/addSpellAffordanceModel.test.ts src/characterHub/spellDialogModel.test.ts src/characterHub/spellPickerOffering.test.ts src/characterHub/spellsTabModel.test.ts)
- **Must not touch:** the converter version, unless a gate demands it; any record kind but class; `known_spell_lines`; apps/desktop/src-tauri/src/character_hub.rs; a data file by hand.
- **Notes:** First card of the converter lane (E2.1, E3.1, E3.2: one at a time, each writes the whole tree). Needs the pinned PCGen data: `$PCGEN_CORPUS_ROOT` (scripts/pcgen-oracle-pin.env). The fallback and its limit are in decisions.md D-8: the derived rule, only if the written diff reaches past class records and stamps, or at checkpoint 0. The rogue is in the false list because of CODEX-385 (a plain Rogue reads as a caster). Scout record: docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-p3-p5-spells-app.md section 2.

#### E2.2 Creation: a clear message for a caster that prepares from its whole list (P3)

- **Serves:** P3, ruling 13. **Size:** small. **Tier:** opus. **Group:** fix-P.
- **Waits for:** E1.2, E2.1. **Never at the same time as:** E3.3, E3.4.
- **Done when:**
  1. The Spells box of the form shows the message as soon as the class is chosen, with no need to open the dialog. Draft text: "A druid can prepare any spell on the druid list. There is nothing to choose now. All of them are listed on the character's Spells tab and on the printed sheet." Then the spells per day.
  2. For such a class the dialog's notice does not hold "knows no spells" and does not name innate abilities when there are none.
  3. The same holds for cleric, adept, ranger at class level 4, and ranger at class level 1 (where the text says that the class casts no spells at this level yet).
  4. A wizard and a sorcerer get the same picker as before (their existing model tests stay green, unchanged).
  5. The hand-written set is gone: `grep -rn WHOLE_LIST_CASTERS apps/desktop/src` prints nothing. The model takes the answer from `knowsWholeList`.
  6. Screen: one screenshot of the built app's create form with druid chosen, taken with the run-desktop driver (`apps/desktop/.claude/skills/run-desktop/driver.sh`, commands `launch`, `click`, `screenshot`). It shows the message. Its path, outside the repo, is in the receipt. The lead gives the screen turn while E4.1 is not Done. The screen row is E7.1's.
- **Owned files:**
  - `apps/desktop/src/characterHub/spellDialogModel.ts`
  - `apps/desktop/src/characterHub/spellDialogModel.test.ts`
  - `apps/desktop/src/characterHub/CreateCharacterForm.tsx`
- **Tests:**
  - python3 scripts/affected_tests.py --base origin/tranche-52 (run what it prints through scripts/run_tests.sh; the output goes in the receipt)
  - (cd apps/desktop && npm test -- src/characterHub/createLayout.test.ts src/characterHub/spellDialogModel.test.ts src/characterHub/spellPickerOffering.test.ts)
  - (cd apps/desktop && npm run typecheck)
- **Must not touch:** the quotas; `draft_spell_options`; the transfer dialog for feats and gear; apps/desktop/src-tauri/src/character_hub.rs.
- **Notes:** Third holder of the form; it owns the Spells part only. E3.3 also waits for the form: the lead gives the form to E2.2 first when both are ready.

#### E2.3 Spells tab: every known spell of a whole-list caster, with its description (P5)

- **Serves:** P5, ruling 13. **Size:** medium. **Tier:** opus. **Group:** fix-P.
- **Waits for:** E1.2, E2.1. **Never at the same time as:** E3.3, E3.4.
- **Done when:**
  1. Model, red first, on a small hand list: for a class with `knowsWholeList` the tab lists every spell of the class list at each spell level whose per-day row is above 0, each with school, level, components and description.
  2. A listed spell carries no "Prepared" or "Known" word and no "Forget" button. Nothing is marked for the day in the app.
  3. A held pick that is on the list shows once. A held pick that is off the list stays visible with "Forget".
  4. The tab asks the class list of every class that has a per-day row: a Fighter 1 / Druid 1 shows the druid list.
  5. Rust test on `build_class_spell_levels`: the number of `class:druid` entries at levels 0 to 6 equals the count the engine function gives; the test reads the count, it does not hold a number.
  6. No name on the tab starts with `Codex-Named Unit`.
  7. The list opens as decisions.md O-1 says (the pick: all text open, one folding section per spell level, the Level and School filters on top).
  8. A wizard's and a sorcerer's tab are unchanged. The derived list is never written into the saved character.
  9. The druid sample is imported once by hand and the tab is read: the count per level goes in the receipt with its command.
  10. Descriptions on the real list. A Rust test in `class_spell_levels.rs` joins the `class:druid` entries at levels 0 to 6 to the served spell catalog (`build_spell_catalog()` in `apps/desktop/src-tauri/src/spell_catalog.rs`) by spell key, and lists every entry with no catalog row or an empty description. The list is empty; or each name is in the receipt with its cause, the test holds exactly those names, and the tab says "No description in the app's data" for such a spell in place of a blank.
- **Owned files:**
  - `apps/desktop/src/characterHub/spellsTabModel.ts`
  - `apps/desktop/src/characterHub/spellsTabModel.test.ts`
  - `apps/desktop/src/characterHub/CharacterSheet.tsx`
  - `docs/architecture/desktop-app.md`
  - `apps/desktop/src-tauri/src/class_spell_levels.rs` (its test module only)
- **Tests:**
  - python3 scripts/affected_tests.py --base origin/tranche-52 (run what it prints through scripts/run_tests.sh; the output goes in the receipt)
  - (cd apps/desktop && npm test -- src/characterHub/spellsTabModel.test.ts src/characterHub/spellPickerOffering.test.ts src/characterHub/sheetTabs.test.ts src/characterHub/sheetLayout.test.ts)
  - cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- class_spell_levels::
  - (cd apps/desktop && npm run typecheck)
- **Must not touch:** the saved character; `addSpellSelection`; the print; apps/desktop/src/characterHub/spellRoutingModel.ts; apps/desktop/scripts/ui-smoke/spec.json (the druid row is E7.1's).
- **Notes:** In CharacterSheet.tsx it owns `SpellsTab` only. In class_spell_levels.rs it adds tests only, after E2.1. By the scout's reading 473 of the 474 have a text in the source table; the texts as served were not checked (scout record docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-p3-p5-spells-app.md, "Does not cover"). Expected for a class level 11 druid: 474 spells at levels 0 to 6 (`python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/count_class_list.py druid 6`, run at package build). Not measured: how fast the tab is with that many rows; the card measures it and writes the time in the receipt. "Add Spell" on such a caster shows only when the override is on.

#### E2.4 Print: each known spell on its own line with its boxes (P4)

- **Serves:** P4, ruling 13. **Size:** medium. **Tier:** opus. **Group:** fix-P.
- **Waits for:** E2.1. **Never at the same time as:** no card.
- **Done when:**
  1. Tests in `print_pf_blocks.rs`, red first. Druid, class level 11: one `spell` row for each entry of `class_spell_list_entries("class:druid")` at levels 0 to 6 (the test reads the count). Each row of spell level 1 or more has the number of boxes that decisions.md O-3 says (the pick: the per-day count of that level); a level 0 row has 1.
  2. Wizard: boxes on each book spell of a castable level, none above it. Sorcerer: boxes on each known spell.
  3. The row of boxes per spell level follows decisions.md O-4 (the pick: gone for a caster that prepares, kept for a caster with spells known).
  4. A held spell that is not on the class list prints without the false note "no spell list for this class" when the class has a list.
  5. No printed name starts with `Codex-Named Unit`. The PDF has no Typst warning on A4 and on US Letter.
  6. The whole list is never put into `spells_selected`. The Spellbook section stays as it is.
  7. The druid sample's sheet is rendered once by hand and looked at. Its page count goes in the receipt, in place of the scout's estimate of 4 to 6 pages.
- **Owned files:**
  - `apps/desktop/src-tauri/src/print/blocks/spells.rs`
  - `apps/desktop/src-tauri/resources/print/looks/spells.typ`
  - `apps/desktop/src-tauri/src/print/blocks/print_pf_blocks.rs`
  - `apps/desktop/src-tauri/src/print/golden/print_golden.json`
  - `docs/architecture/desktop-app.md`
- **Tests:**
  - python3 scripts/affected_tests.py --base origin/tranche-52 (run what it prints through scripts/run_tests.sh; the output goes in the receipt)
  - cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- print::blocks::print_pf_blocks:: print::blocks::spells:: (the card's own tests by name; the other slow print tests stay with the PR check)
  - cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- print::print_golden:: (only if a heading or a page count moves)
- **Must not touch:** apps/desktop/src-tauri/resources/print/frame.typ; the Spellbook look; the Starfinder layout and the third built-in system's layout; apps/desktop/src/characterHub/CharacterSheet.tsx; the save format.
- **Notes:** It replaces STC-45 D-19 (boxes per level) by ruling 13 (decisions.md D-11). Layout: boxes, then name and component codes, 9 pt, two columns, under a small heading per spell level that repeats after a page break; built as a Typst table. It runs beside E2.2 and E2.3. Scout record: docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-p4-spells-print.md.

### E3: Pathfinder cards that waited: gates, the luck pool, chooser feats, the gnome's skill

#### E3.1 Converter: a count over fewer items than it asks for becomes a rule a player can meet, or a limit that works (CODEX-517)

- **Serves:** CODEX-517. **Size:** medium. **Tier:** opus. **Group:** fix-other.
- **Waits for:** E2.1. **Never at the same time as:** E3.2.
- **Done when:**
  1. The walk prints `0 gates` on both trees: `python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/walk.py data/sheet_rules | head -1` and the same with `data/starfinder-1e`. At package build it printed 51 gates in 23 files, and 1 gate in 1 file.
  2. `cargo run --locked --release -p codex-ingest --bin sheet_rule_convert -- --check` exits 0, and so does the same with `--system starfinder-1e`.
  3. The diff of `data/` changes only gates, in the 23 files and the 1 Starfinder file. Every other changed file is named in the receipt with its reason.
  4. The change is in the converter and only where the count is above the number of items. The five readings of decisions.md D-15 each have a unit test in `prereq.rs`, red first.
  5. Live tests: Kobold Style is open to a character with Combat Expertise; Loremaster's feat part is met by 3 metamagic feats and not by 2; Protector's Strike is open to a plain paladin; a fourth Extra Stamina is refused, the third is not, and the third still prints; Favored Terrain (Cold) moves at mastery 5.
  6. The text a player reads for a count over a type is checked by eye and quoted in the receipt.
- **Owned files:**
  - `crates/codex-ingest/src/pcgen_import/sheet_rule/prereq.rs`
  - `crates/codex-ingest/src/pcgen_import/sheet_rule/convert.rs`
  - `data/sheet_rules/**` (written by the converter only)
  - `data/starfinder-1e/sheet_rules/**` (written by the converter only)
  - `tests/fixtures/desktop_wire/level-up-fighter6-wire.json`
  - `tests/fixtures/desktop_wire/class-roster-wire.json`
  - `tests/fixtures/class_census/**`
  - `src/rules_core/feat_prereqs.rs` (one pinned count and one test; lead's grant, decisions.md D-44)
  - `src/rules_core/sheet_rule.rs` (held_record_gate and two tests; lead's grant, decisions.md D-44)
- **Tests:**
  - python3 scripts/affected_tests.py --base origin/tranche-52 (run what it prints through scripts/run_tests.sh; the output goes in the receipt)
  - cargo test -p codex-ingest --lib -- pcgen_import::sheet_rule::
  - cargo test -p codex-ingest --test sheet_rule_convert_gate (slow: by name only if the picker leaves it to the PR check)
- **Must not touch:** the `AtLeast` reader in src/rules_core/sheet_rule.rs; a gate whose count is at or below its item count (63 gates in 56 files: `python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/walk_wider.py data/sheet_rules | head -1`); the PCGen checkout; a data file by hand.
- **Notes:** Second card of the converter lane. The repeat limit uses `HeldCount`, because `Holds{Rule,count}` ignores its count. Extra Stamina follows decisions.md O-6 (the pick: the text, up to three times). The Starfinder tree is stale today by the scout's reading; this card writes it fresh. Scout record: docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-codex-516-517.md.

#### E3.2 A sleuth's luck points print, and count in the combined pool (CODEX-516)

- **Serves:** CODEX-516. **Size:** medium. **Tier:** opus. **Group:** fix-other.
- **Waits for:** E3.1. **Never at the same time as:** no card.
- **Done when:**
  1. Live-package test, red first: Investigator 1 with the Sleuth archetype, Charisma 16, shows one luck figure of 3; with Charisma 8 it shows 1.
  2. The same character with Gunslinger 1 and Wisdom 14 shows one "Grit, Panache & Luck" line of 3 + 2 and no separate grit or luck figure.
  3. The existing swashbuckler and gunslinger readings do not change (the test `the_live_combined_pool_line_sums_...` in `src/rules_core/sheet_rule.rs` stays green, extended).
  4. The correction is a table in the converter, applied when the source file is loaded, so the define index and the tag index see it. `sheet_rule_convert -- --check` exits 0 after the write.
  5. Every pinned count that moves is named in the receipt with its old and new value and its command.
- **Owned files:**
  - `crates/codex-ingest/src/pcgen_import/sheet_rule/convert.rs`
  - `crates/codex-ingest/src/pcgen_import/sheet_rule/closure.rs`
  - `src/rules_core/sheet_rule.rs`
  - `data/sheet_rules/**` (written by the converter only)
  - `scripts/oracle_harness/var_names.json`
  - `scripts/book_counts.py`
  - `crates/codex-ingest/tests/sheet_rule_convert_gate.rs`
  - `docs/work-inventory.json`
- **Tests:**
  - python3 scripts/affected_tests.py --base origin/tranche-52 (run what it prints through scripts/run_tests.sh; the output goes in the receipt)
  - cargo test -p codex --lib -- rules_core::sheet_rule::
  - cargo test -p codex-ingest --lib -- pcgen_import::sheet_rule::
- **Must not touch:** the grit and panache figures; src/rules_core/pilot_compute/; the gates of E3.1; data/corpus; a data file by hand.
- **Notes:** Third card of the converter lane. The way is decisions.md D-17: a separate display record for the luck points, as grit and panache have. PCGen prints no luck number, so a later imported sleuth needs a ruled row. Screen and print need no code by the scout's reading; the card reads the line on both and says so.

#### E3.3 Every chooser feat names a real target and can be taken at creation (intake row 5.10)

- **Serves:** intake row 5.10. **Size:** medium. **Tier:** opus. **Group:** fix-other.
- **Waits for:** E1.2. **Never at the same time as:** E1.1, E2.2, E2.3, E3.4, E3.5.
- **Done when:**
  1. Red first: Skill Focus, Spell Focus, Greater Spell Focus, Master Craftsman and Expanded Knowledge with no target, or with a target that is not on their list, are refused at creation, on the sheet and at level-up.
  2. The create form asks for the skill or the school under Feats, as it does for a weapon. Such a feat is no longer marked "choose on the sheet after creation".
  3. A saved character that already holds Skill Focus with no target still loads and saves other changes. The import still writes its picks past the guard.
  4. The two tests that hold the old rule are changed, not deleted: `grep -n 'a_skill_chooser_feat_with_no_target_still_saves' apps/desktop/src-tauri/src/character_hub.rs`.
- **Owned files:**
  - `apps/desktop/src-tauri/src/feat_catalog.rs`
  - `apps/desktop/src-tauri/src/character_hub.rs`
  - `apps/desktop/src/characterHub/manageItems.ts`
  - `apps/desktop/src/characterHub/manageItems.test.ts`
  - `apps/desktop/src/characterHub/featTargetOptions.ts`
  - `apps/desktop/src/characterHub/featTargetOptions.test.ts`
  - `apps/desktop/src/characterHub/CreateCharacterForm.tsx`
  - `apps/desktop/src/characterHub/CharacterSheet.tsx`
- **Tests:**
  - python3 scripts/affected_tests.py --base origin/tranche-52 (run what it prints through scripts/run_tests.sh; the output goes in the receipt)
  - cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- feat_catalog:: character_hub::tests::a_skill_chooser
  - (cd apps/desktop && npm test -- src/characterHub/featTargetOptions.test.ts src/characterHub/manageItems.test.ts src/characterHub/createLayout.test.ts)
  - (cd apps/desktop && npm run typecheck)
- **Must not touch:** the feat numbers in src/rules_core/feat_effects.rs; the Spells part of the form; `SpellsTab`.
- **Notes:** In character_hub.rs it owns the two call sites of `weapon_target_refusal` and the tests that pin the guard. In the form it owns the Feats part; in CharacterSheet.tsx the feat target step. E3.4 follows it on the form, the sheet file and featTargetOptions.ts. It takes the form after E2.2 when both are ready, and CharacterSheet.tsx after E2.3 when both are ready. The engine knows 15 chooser feats: `awk '/pub const CHOOSER_FEAT_CONTRACTS/,/^];/' src/rules_core/feat_effects.rs | grep -c 'feat_key:'`.

#### E3.4 A weapon feat that follows another feat lists the weapons that feat holds (intake row 5.10)

- **Serves:** intake row 5.10. **Size:** small. **Tier:** opus. **Group:** fix-other.
- **Waits for:** E3.3. **Never at the same time as:** E1.1, E2.2, E2.3, E3.5.
- **Done when:**
  1. Red first: with Weapon Focus (Estoc) held, Weapon Specialization and Greater Weapon Focus list Estoc, and list no weapon the character has no Weapon Focus in.
  2. Greater Weapon Specialization lists the weapons of the character's Weapon Specialization picks.
  3. Creation, the sheet and level-up use the same list: the request of `listWeaponTargetsForFeat` carries the picks of the feat that is followed, and the create form and the sheet send them (today it carries only the Exotic Weapon Proficiency picks: `grep -n exoticPicks apps/desktop/src/boundary/listWeaponTargets.ts`). A pick outside the list is refused on save.
- **Owned files:**
  - `apps/desktop/src-tauri/src/feat_catalog.rs`
  - `apps/desktop/src-tauri/src/character_hub.rs`
  - `apps/desktop/src/boundary/listWeaponTargets.ts`
  - `apps/desktop/src/characterHub/featTargetOptions.ts`
  - `apps/desktop/src/characterHub/featTargetOptions.test.ts`
  - `apps/desktop/src/characterHub/CreateCharacterForm.tsx`
  - `apps/desktop/src/characterHub/CharacterSheet.tsx`
- **Tests:**
  - python3 scripts/affected_tests.py --base origin/tranche-52 (run what it prints through scripts/run_tests.sh; the output goes in the receipt)
  - cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- feat_catalog::
  - (cd apps/desktop && npm test -- src/characterHub/featTargetOptions.test.ts src/characterHub/createLayout.test.ts)
  - (cd apps/desktop && npm run typecheck)
- **Must not touch:** Improved Critical, Martial Weapon Proficiency, Rapid Reload and Improved Natural Attack (later_package).
- **Notes:** Same agent as E3.3 if it is free. The list now needs the character's picks, so the call sites in character_hub.rs change again, and so does the request from the front end. It takes the form, CharacterSheet.tsx and featTargetOptions.ts after E3.3; in the form and the sheet it owns only the weapon list request of the feat target step.

#### E3.5 A gnome's chosen Knowledge skill gets its +2, and the import reads the line (intake row 5.8)

- **Serves:** intake row 5.8. **Size:** medium. **Tier:** opus. **Group:** fix-other.
- **Waits for:** nothing. **Never at the same time as:** E3.3, E3.4.
- **Done when:**
  1. Step 1, a probe, written in the receipt: on a saved gnome with the Academician trait, which parts does Knowledge (engineering) show? Is there a place to name the skill?
  2. Red first, on a made fixture (not an operator sample): importing a gnome file with the line `Gnome Knowledge Selection`, applied to Knowledge (Engineering), leaves no "kept as custom feat" line for it.
  3. Knowledge (engineering) shows +2 with its source named, on the sheet and on the print. Another Knowledge skill does not move.
  4. The difference to PCGen, which prints no +2 here, is one ruled row (decisions.md O-7; the pick: follow the book).
  5. If the probe finds that a new pick screen must be built, the card ends `partial`: the import half is done and the rest is named by cause in the receipt.
- **Owned files:**
  - `crates/codex-ingest/src/pcg_import/map.rs`
  - `apps/desktop/src-tauri/src/race_trait_picker.rs`
  - `docs/architecture/pcg-import.md`
  - `src/rules_core/pilot_compute/feat_skill_bonus_sheet_rules.rs`
  - `apps/desktop/src-tauri/src/character_hub.rs`
  - `crates/codex-ingest/tests/pcg_import_gnome_knowledge.rs` (new)
- **Tests:**
  - python3 scripts/affected_tests.py --base origin/tranche-52 (run what it prints through scripts/run_tests.sh; the output goes in the receipt)
  - cargo test -p codex-ingest --lib -- pcg_import::map:: pcg_import::fixtures_tests::
  - cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- race_trait_picker::
- **Must not touch:** converted data by hand; the operator samples.
- **Notes:** It waits for nothing and starts with map.rs, beside E1.1: its owned files do not hold character_hub.rs. If the probe shows that it must change `resolve_alternate_trait_choices` in character_hub.rs, it takes that file in the gap after E1.1 and before E3.3; the lead gives the turn, and until then the card does not open that file for writing (dispatch prefix, step 5). The name of the new test file is by role, with no package or card id in it. The same shape may exist for the default gnome trait (a +2 on one Craft or Profession); that is in later_package.

### E4: Tools a session needs to run alone

#### E4.1 A launched app belongs to one agent, and the launch limit does not count the build (CODEX-521, cold build, CODEX-389)

- **Serves:** CODEX-521, cold-build launch limit, CODEX-389. **Size:** medium. **Tier:** opus. **Group:** tools.
- **Waits for:** nothing. **Never at the same time as:** no card.
- **Done when:**
  1. Red first against today's file (`RUN_DESKTOP_DRIVER=<old copy>`): two agent names that hash to one display today get two displays and two ports. The pair: `for a in stc51-e8-1f stc51-e8-1p; do echo $a $(( 60 + $(cksum <<<"$a" | cut -d' ' -f1) % 30 )); done` prints 88 twice.
  2. A launch or a stop of the second agent leaves the first agent's app and X server alive.
  3. `_app_pid` for an agent with no state file prints nothing while another agent's app runs. `launchWindowWait.test.mjs` passes while a cargo test runs on the host (CODEX-389).
  4. The display is claimed at launch (`Xvfb -displayfd`) and written to the agent's state file; the dev port follows it.
  5. A stand-in build that runs longer than `RUN_DESKTOP_LAUNCH_TIMEOUT` and then starts the app ends with `Ready.`; a build that ends with no app still fails with the timeout text; a build longer than the outer limit fails and says "build".
  6. One real screen run of one row in a fresh build folder, with no timeout variable set: the row is not `not-run`.
- **Owned files:**
  - `apps/desktop/.claude/skills/run-desktop/driver.sh`
  - `apps/desktop/.claude/skills/run-desktop/SKILL.md`
  - `scripts/tests/test_run_desktop_driver.sh`
  - `apps/desktop/scripts/ui-smoke/lib/launchWindowWait.test.mjs`
  - `docs/architecture/getting-started.md`
- **Tests:**
  - python3 scripts/affected_tests.py --base origin/tranche-52 (run what it prints through scripts/run_tests.sh; the output goes in the receipt)
  - bash scripts/tests/test_run_desktop_driver.sh
  - (cd apps/desktop && npm test -- scripts/ui-smoke/lib/appDataIsolation.test.mjs scripts/ui-smoke/lib/launchWindowWait.test.mjs) (the picker does not name the second file: run it by hand)
  - bash scripts/verify.sh --local --only driver-selftest
- **Must not touch:** the isolated data root rules (`resolve_data_env`); apps/desktop/scripts/ui-smoke/run.mjs; apps/desktop/scripts/ui-smoke/spec.json.
- **Notes:** One card for both, because launch, stop and the tests are one function in one file. Land it before two cards run screen rows at one time. 9 logged firings of the launch limit: `cat docs/retro/events/*.jsonl | grep -cE '"recurrence_key": "(ui-smoke-cold-build-launch-timeout|cold-build-launch-timeout|screen-test-launch-timeout)"'`. Does not cover: two agents with the same name.

#### E4.2 The ruled-rows tool and the ledgers agree, and a test keeps them so (CODEX-525)

- **Serves:** CODEX-525. **Size:** small. **Tier:** sonnet. **Group:** tools.
- **Waits for:** nothing. **Never at the same time as:** no card.
- **Done when:**
  1. `python3 scripts/oracle_harness/pcg_import_parity/ruled_rows.py --check` exits 0. At package build it exits 1 with `stale: explained_desktop.tsv`.
  2. `git diff --stat` shows no change in `explained.tsv` or `explained_desktop.tsv`.
  3. A new test in `test_ruled_rows.py` runs `main(["--check"])` on the committed files: red before, green after.
  4. `python3 -m unittest scripts/oracle_harness/pcg_import_parity/test_ruled_rows.py` works from the repo root.
  5. The two rows move from `ruled` to `fix` with a decision text that says why: both bonuses are competence bonuses and do not stack.
- **Owned files:**
  - `scripts/oracle_harness/pcg_import_parity/ruled_rows.tsv`
  - `scripts/oracle_harness/pcg_import_parity/test_ruled_rows.py`
- **Tests:**
  - python3 scripts/affected_tests.py --base origin/tranche-52 (run what it prints through scripts/run_tests.sh; the output goes in the receipt)
  - python3 -m unittest scripts/oracle_harness/pcg_import_parity/test_ruled_rows.py
  - python3 scripts/oracle_harness/pcg_import_parity/ruled_rows.py --check (the Rust gates read the ledgers, which stay byte-equal: they are left to the PR check, and the receipt says so)
- **Must not touch:** any other rulings row; the two ledgers; docs/stc/stc-47-pcgen-import/.
- **Notes:** No operator ruling is overturned: the ruling covers 2 other rows, which stay (decisions.md D-24).

#### E4.3 The PR check runs every Python script test, and the Starfinder tree's freshness (CODEX-178, intake rows 5.13 and 5.15)

- **Serves:** CODEX-178, intake row 5.13, intake row 5.15. **Size:** medium. **Tier:** opus. **Group:** tools.
- **Waits for:** E4.2, E3.1. **Never at the same time as:** E5.2.
- **Done when:**
  1. First step: the set runs once through the door and each failure is listed with its cause. Each is fixed, or the test is deleted with its inventory row when its subject is gone. A red test in a file another card owns is filed, not fixed here.
  2. A new job `script-tests` in `pr-tests.yml` runs `python3 -m unittest scripts/tests/test_*.py` and the tests of `scripts/oracle_harness/pcg_import_parity`; `report` needs it. `test_pr_tests_workflow.py` asserts the job, its command and the report rule.
  3. The desktop test step has `--no-fail-fast`.
  4. A step runs `sheet_rule_convert -- --system starfinder-1e --check` in a job that already builds the workspace.
  5. Proof on the package's pull request: the job shows `Ran N tests ... OK` with N printed. One scratch commit with a failing script test turns the check red, and is then reverted.
- **Owned files:**
  - `.github/workflows/pr-tests.yml`
  - `scripts/tests/test_pr_tests_workflow.py`
  - `scripts/tests/test_*.py` (each red test file found, by claim; never `scripts/tests/test_owner_map.py`, which is E5.1's and E5.2's)
  - `scripts/spell_surface_census.py` (the found card CODEX-567: one search pattern)
- **Tests:**
  - python3 scripts/affected_tests.py --base origin/tranche-52 (run what it prints through scripts/run_tests.sh; the output goes in the receipt)
  - python3 -m unittest scripts/tests/test_fast_linker.py scripts/tests/test_local_test_profile.py scripts/tests/test_pr_tests_workflow.py
  - RUN_TESTS_WIDE_REASON='E4.3 lists the red script tests once' scripts/run_tests.sh -- python3 -m unittest scripts/tests/test_*.py
- **Must not touch:** scripts/verify.sh; the 6 shell self-tests (decisions.md D-25).
- **Notes:** Last holder of pr-tests.yml: it lands after E5.2, or alone if E5.2 is dropped at a checkpoint. 113 script test files, 93 of them in no verify.sh stage (commands in epic-breakdown.md section 2). How many are red today is not known. The red-on-a-scratch-commit proof needs the package pull request, so it is done with E7.3; until then the card is `partial` with that one item named.

### E5: The owner map, the write-scope check and the split plan

#### E5.1 The owner map: every tracked file has a part

- **Serves:** ruling 1, ruling 4. **Size:** medium. **Tier:** opus. **Group:** planning.
- **Waits for:** nothing. **Never at the same time as:** no card.
- **Done when:**
  1. `python3 scripts/owner_map.py validate` exits 0 on the tree, and exits 1 on a tracked file with no rule, on a glob that matches no file, and on a file of the picker's `BROAD` table that sits in a part with no written exception. The unit test plants one case of each, red first.
  2. `count` prints files per part and a total equal to `git ls-files | wc -l`. `place <file>...` prints the owner of each file.
  3. A listing names the files placed only by a catch-all rule, so a new file of another system is seen.
  4. The map holds the parts of decisions.md D-27. A `{name}` in a glob is one path segment, so a new book needs no edit.
  5. The map does not spell the folder word of the third built-in system (decisions.md D-27); the name guard passes on the diff.
- **Owned files:**
  - `docs/testing/test-inventory.tsv`
  - `docs/testing/test-inventory.md`
  - `scripts/owner_map.py` (new)
  - `scripts/owner-map.toml` (new)
  - `scripts/tests/test_owner_map.py` (new)
- **Tests:**
  - python3 scripts/affected_tests.py --base origin/tranche-52 (run what it prints through scripts/run_tests.sh; the output goes in the receipt)
  - python3 -m unittest scripts/tests/test_owner_map.py
  - python3 scripts/test_inventory.py render && python3 scripts/test_inventory.py check
- **Must not touch:** any shipping code; scripts/affected_tests.py (import `changed_files` and `BROAD`, do not copy them).
- **Notes:** Start from the draft in docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/owner-map-draft/. The draft placed all 254,923 tracked files (`git ls-files | wc -l`, run at package build) with 0 files left over; the card proves it again with its own `count`.

#### E5.2 The write-scope check stops a session that writes outside its part

- **Serves:** ruling 1, ruling 4. **Size:** small. **Tier:** opus. **Group:** planning.
- **Waits for:** E5.1. **Never at the same time as:** E4.3.
- **Done when:**
  1. `python3 scripts/owner_map.py check --part <part> --base <ref>` reads commits, uncommitted and untracked files. Exit 0 inside the part; exit 1 with one line per foreign file and its owner; exit 2 on bad input or an unknown part.
  2. Red first: a planted diff with one foreign file exits 1 and names it; a rename out of a foreign part exits 1; the same diff inside the part exits 0.
  3. Always allowed: the session's own package folder (`--package`) and its own retro event file. Not all of `docs/stc/`.
  4. The map is read from the base commit, so a session cannot widen its own part. If the base has no map, the check reads the tree and says so.
  5. The `changes` job of `pr-tests.yml` runs the check from a line `Write-scope: <parts>` in the pull request body; `Write-scope: lead <reason>` passes for a join or a package pull request; no line fails and says what to add. The job reads the body fresh at run time (`gh api "repos/$GITHUB_REPOSITORY/pulls/$PR" --jq .body`, as the job already reads the file list), not from the event payload: an edit of the body starts no run (the workflow has no `types:` line, so GitHub's default types apply), and a re-run of the job then sees the new line. The body reaches the script by an environment variable only. `test_pr_tests_workflow.py` covers no line, a wrong part, `lead`, and that the body comes from the `gh api` call.
  6. AGENTS.md (the dispatch section), `docs/architecture/testing.md` and the in-repo workflow template name the check.
- **Owned files:**
  - `scripts/owner_map.py`
  - `scripts/tests/test_owner_map.py`
  - `.github/workflows/pr-tests.yml`
  - `scripts/tests/test_pr_tests_workflow.py`
  - `AGENTS.md`
  - `docs/architecture/testing.md`
  - `docs/governance/workflow-instruction-template.md`
- **Tests:**
  - python3 scripts/affected_tests.py --base origin/tranche-52 (run what it prints through scripts/run_tests.sh; the output goes in the receipt)
  - python3 -m unittest scripts/tests/test_owner_map.py scripts/tests/test_pr_tests_workflow.py scripts/tests/test_affected_tests.py
- **Must not touch:** a git hook (decisions.md D-28); the other jobs of pr-tests.yml.
- **Notes:** First holder of pr-tests.yml; E4.3 follows. From its merge on, every pull request into develop needs the line, this package's own included.

#### E5.3 The split plan, and the parts page a fresh session starts from

- **Serves:** ruling 1, ruling 4, intake row 5.15, intake row 5.9. **Size:** medium. **Tier:** opus. **Group:** planning.
- **Waits for:** E5.1. **Never at the same time as:** no card.
- **Done when:**
  1. `docs/architecture/parts.md` says, for a fresh session: what a part is, the table of parts from the map, how to start, which checks to run, who owns shared files, and how work comes together.
  2. Every part has an owner rule, a check command that runs without the host, and a start text.
  3. `docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_5/split-plan.md` decides the points of decisions.md D-30: the lines of the first day of STC-53; engine and screens as one line or two; how a part asks for a shared change; the order of the folder move against the map; the plan for a run of 6 days and 1 closing day (D-30 point 6), with what each line delivers by day 6 and what the operator does on day 7. Each point that waits for the operator (O-8, O-9, O-10) is written for the pick and marked.
  4. The plan lists the opening cards of STC-53 from `later_package`: the lists every session edits, the test module of character_hub.rs, the join script.
  5. `python3 scripts/check_doc_links.py` passes.
- **Owned files:**
  - `docs/architecture/parts.md` (new)
  - `docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_5/split-plan.md` (new)
- **Tests:**
  - python3 scripts/affected_tests.py --base origin/tranche-52 (run what it prints through scripts/run_tests.sh; the output goes in the receipt)
  - python3 scripts/check_doc_links.py
- **Must not touch:** any code; a folder move.
- **Notes:** Docs only. Facts to start from: docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-owner-map-and-scope-check.md sections 1, 2 and 7.

#### E5.4 A fresh cloud session starts from the parts page and passes the scope check, once

- **Serves:** ruling 4. **Size:** medium. **Tier:** opus. **Group:** planning.
- **Waits for:** E4.1, E5.2, E5.3. **Never at the same time as:** no card.
- **Done when:**
  1. One fresh cloud session, started from `docs/architecture/parts.md` alone, builds its part, runs its part's checks, pushes a branch and passes `owner_map.py check`. The receipt holds the session's own output lines and its times.
  2. The setup the session needed is a script in the repo (the linker, the desktop libraries), not a step told by hand.
  3. Each gap the run met is listed by cause: fixed here, or named for STC-53.
- **Owned files:**
  - `docs/architecture/getting-started.md`
  - `docs/architecture/parts.md`
  - `scripts/cloud_setup.sh` (new)
- **Tests:**
  - python3 scripts/affected_tests.py --base origin/tranche-52 (run what it prints through scripts/run_tests.sh; the output goes in the receipt)
- **Must not touch:** .cargo/config.toml (the picker widens to the whole set for it).
- **Notes:** The lead starts the cloud session; the card's agent prepares and reads. Known gaps before the run: the pinned PCGen fetch holds no data of the parked systems; no Vault, no YouTrack, no operator samples and no global skills in the cloud. Last card of E5 and the first to fall at a checkpoint. It waits for E4.1 because both write docs/architecture/getting-started.md, E4.1 first.

### E6: The one rule-data language, the pack design and the run record

#### E6.1 Count what the pack language cannot say, on three samples, in both directions

- **Serves:** ruling 7. **Size:** medium. **Tier:** opus. **Group:** planning.
- **Waits for:** nothing. **Never at the same time as:** no card.
- **Done when:**
  1. `rule-kinds.tsv` has one row per kind of the sheet-rule language (210 kinds in 25 enums: `python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/kinds.py schema | tail -1`), plus one row per gap class of the third sample that no kind covers. Each row has exactly one verdict: `yes`, `change` or `no`.
  2. The other direction is counted too: one row per shape of the pack language, with "can the sheet-rule language say it".
  3. `python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_6/rule_kind_count.py --check` exits 0: every kind has one verdict row, every `yes` names a place in the pack schema or engine, every `change` names a change of the list, and the use counts equal a fresh walk. `--selftest` shows that it fails when one row is deleted.
  4. 10 `yes` rows picked at random with a fixed seed each have a small example that `codex-pack-check` accepts.
  5. The three samples: the small Pathfinder book `qadira_gateway_to_the_east`; all ten parked systems by script, and `gaslight` by hand (30 records, fixed seed); the existing pack repo's own gap list.
  6. `language-count.md` holds the summary tables and a "Does not cover" part. No record name of the third sample is in either file: counts and function words only.
- **Owned files:**
  - `docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_6/rule-kinds.tsv` (new)
  - `docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_6/language-count.md` (new)
  - `docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_6/rule_kind_count.py` (new)
- **Tests:**
  - python3 scripts/affected_tests.py --base origin/tranche-52 (run what it prints through scripts/run_tests.sh; the output goes in the receipt)
  - python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_6/rule_kind_count.py --check
  - python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_6/rule_kind_count.py --selftest
- **Must not touch:** src/rules_core/sheet_rule.rs; docs/packs/; crates/; any data folder; the other repo.
- **Notes:** New files only, so it runs beside every card. It needs the host: the third sample is private and on this host. Start from kinds.py, heads.py and cover.py in docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/. The scout's draft verdicts cover 108 of the 210 kinds and are not proven (`python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/cover.py data/sheet_rules/qadira_gateway_to_the_east | head -1` prints the draft: 63 yes of 108 judged).

#### E6.2 The decision page for the one rule-data language

- **Serves:** ruling 7. **Size:** small. **Tier:** opus. **Group:** planning.
- **Waits for:** E6.1. **Never at the same time as:** no card.
- **Done when:**
  1. `one-language.md` shows the two ways side by side: the pack language plus its changes, and the sheet-rule language plus its changes.
  2. It applies the rule fixed in decisions.md D-32 before the count ran, and names the language the rule picks.
  3. It says what happens to the Pathfinder rules under each `no` row that covers more than 5 % of the rules.
  4. The pick is the operator's (decisions.md O-11): the card comments the page and the question on its YouTrack card with the tag `needs-todd`, and adds one entry to `decisions.md`.
- **Owned files:**
  - `docs/stc/stc-52-pathfinder-fixes-and-system-parts/decisions.md`
  - `docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_6/one-language.md` (new)
- **Tests:**
  - python3 scripts/affected_tests.py --base origin/tranche-52 (run what it prints through scripts/run_tests.sh; the output goes in the receipt)
- **Notes:** decisions.md has one writer at a time: the lead gives the turn.

#### E6.3 One design for pack sameness levels 2 and 3 and the engine split

- **Serves:** ruling 6, intake rows 5.1 to 5.4, intake row 5.9, STC-46 items L-1 to L-4. **Size:** medium. **Tier:** opus. **Group:** planning.
- **Waits for:** E6.2, E5.3. **Never at the same time as:** no card.
- **Done when:**
  1. `pack-design.md` gives each of the 13 rows of `docs/stc/stc-51-ui-testing-fixes/pack-differences.md` a target state, an order and an owner part (`grep -c '^| [0-9]' docs/stc/stc-51-ui-testing-fixes/pack-differences.md` prints 13).
  2. It decides: the neutral sheet result behind the adapter; one save store or one list over two stores, with the migration; which pack commands become the core commands; campaigns; one build screen, sheet view and print path; the build order and which line owns each card.
  3. It answers intake row 5.9: do the two other built-in systems count as packs.
  4. It is written for the language that E6.2's rule picks, and marks each part that changes if the operator picks the other.
  5. It lists its facts with commands: a field table of the two save formats, and the adapter methods against what each system does today.
  6. The move of the existing core into the pack system: the page places the items L-1 to L-4 of `docs/stc/stc-46-rule-packs/forward-scope-register.md` (section 3, "Planned deferrals") in an order for STC-53, and says what Pathfinder first edition as a bundled pack needs: the data, the engine parts that are written for Pathfinder, the folder move, and which line does each step.
- **Owned files:**
  - `docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_6/pack-design.md` (new)
- **Tests:**
  - python3 scripts/affected_tests.py --base origin/tranche-52 (run what it prints through scripts/run_tests.sh; the output goes in the receipt)
  - python3 scripts/check_doc_links.py
- **Must not touch:** any code (ruling 6: built in STC-53).
- **Notes:** Docs only. A pack never holds a program (the lead's rule in the intake). The operator's goal in the intake: "We also have a plan to move even the existing core into the pack system".

#### E6.4 The run record: a player part a program can read, checked in both gates (ruling 10)

- **Serves:** ruling 10. **Size:** small. **Tier:** sonnet. **Group:** planning.
- **Waits for:** nothing. **Never at the same time as:** no card.
- **Done when:**
  1. Red first: the validator's suite holds new cases for the player part and they fail before the change.
  2. The validator wants one section `## What changed for a player` with one fenced block `json player-changes`: a list of objects with exactly the keys `system`, `since` and `text` (decisions.md D-34). An empty list passes; a missing section fails.
  3. The ids of the built-in systems are read from `src/rules_core/game_system.rs` at run time; the checker spells none of them. The name guard passes on the diff.
  4. The validator exits 0 on the STC-51 notes with the block, and not 0 on the same file with the block removed. Each player line of the block is checked against its source line in that file.
  5. `release-tooling-tests.yml` runs `scripts/tranche/tests`.
  6. The test's inventory row says what it now checks; `test_inventory.py check` passes.
- **Owned files:**
  - `scripts/tranche/validate-tranche-notes.py`
  - `scripts/tranche/tests/test_validate_tranche_notes.py`
  - `.github/workflows/release-tooling-tests.yml`
  - `docs/stc/stc-51-ui-testing-fixes/release-notes.md`
  - `docs/architecture/release-pipeline.md`
  - `docs/architecture/testing.md`
  - `docs/testing/test-inventory.tsv`
  - `docs/testing/test-inventory.md`
- **Tests:**
  - python3 scripts/affected_tests.py --base origin/tranche-52 (run what it prints through scripts/run_tests.sh; the output goes in the receipt)
  - python3 -m unittest scripts/tranche/tests/test_validate_tranche_notes.py scripts/tests/test_test_inventory.py
  - python3 scripts/tranche/validate-tranche-notes.py --release-notes-path docs/stc/stc-51-ui-testing-fixes/release-notes.md
  - python3 scripts/test_inventory.py render && python3 scripts/test_inventory.py check
- **Must not touch:** the three other lists of the seven headings; the STC-51 package beyond its release notes; docs/stc/current-release.json.
- **Notes:** The tried diff is docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/run-record.diff; in it the third id is a stand-in, which the card replaces by the read from game_system.rs. The checker and the STC-51 block land in one commit, or the release-notes check is red. Adding a block to the notes of a closed package is the one change to it (decisions.md D-34, O-12).

#### E6.5 The template and skill changes, prepared as a diff for the operator

- **Serves:** ruling 10, intake row 5.15, intake item 8. **Size:** small. **Tier:** sonnet. **Group:** planning.
- **Waits for:** E6.4, E5.2. **Never at the same time as:** no card.
- **Done when:**
  1. `skills.diff` holds the exact change to the three files outside the repo: the player part of the release notes, the order "release notes before the merge request", the rule "a card is Open when made and Done at merge", and the write-scope check in the dispatch prefix.
  2. The card comments the diff's path and the question on its YouTrack card with the tag `needs-todd` (decisions.md O-13). Applying the diff is a planned step that waits for the operator's yes; the card does not write outside the repo.
  3. After a yes, the lead saves the three old files, applies the diff, and the greps of the scout record print 1 or more.
- **Owned files:**
  - `docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_6/skills.diff` (new)
- **Tests:**
  - python3 scripts/affected_tests.py --base origin/tranche-52 (run what it prints through scripts/run_tests.sh; the output goes in the receipt)
- **Must not touch:** ~/.claude/skills (until the operator says yes); the homelab copy of the skills.
- **Notes:** Start from the three skill hunks of docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/run-record.diff.

### E7: Closure

#### E7.1 Closure: screen-test rows for every changed screen, run once

- **Serves:** P1, P2, P3, P5, intake row 5.10. **Size:** medium. **Tier:** opus. **Group:** closure.
- **Waits for:** E1.1, E1.2, E2.2, E2.3, E2.4, E3.1, E3.2, E3.3, E3.4, E3.5, E4.1. **Never at the same time as:** no card.
- **Done when:**
  1. Every row that clicks "Create character" in a Pathfinder flow, and every row that stands on one, is changed for the sheet that now opens. The rows of the two other systems stay as they are.
  2. Row `create-character-render` forbids "Races not offered".
  3. One new row: a druid's Spells tab lists spells under its level headings.
  4. One ui-smoke run on the final code: every changed or new row is green. Final code means that every card of E1, E2 and E3, and E4.1, is merged or was moved by the operator's answer; the receipt holds `git log -1 --format=%h origin/tranche-52` of the run. A fix card that lands after the run makes the rows of its screen run again. The run's result file is in the receipt. The inventory is rendered again.
  5. If E3.3 is Done: one row takes a skill feat at creation.
  6. One new row for P3: at creation, with druid chosen as the class, the Spells box holds the message of E2.2, and the row forbids the text "knows no spells".
- **Owned files:**
  - `apps/desktop/scripts/ui-smoke/spec.json`
  - `docs/testing/ui-smoke-inventory.md`
- **Tests:**
  - python3 scripts/affected_tests.py --base origin/tranche-52 (run what it prints through scripts/run_tests.sh; the output goes in the receipt)
  - (cd apps/desktop && npm test -- scripts/ui-smoke/lib/resultsSkeleton.test.mjs src/testSupport/uiSmokeProbe.test.ts src/testSupport/uiSmokeSpecSchema.test.ts)
  - the ui-smoke run of the changed rows (apps/desktop/scripts/ui-smoke; in the background, with `RUN_DESKTOP_LAUNCH_TIMEOUT=3600` if E4.1 is not Done (it is in the waits; the lead takes it out only at checkpoint C2 or when a checkpoint moved it))
- **Must not touch:** shipping code: a row that shows a defect is filed as a found card.
- **Notes:** The only card that writes spec.json. This is the one long local run of the package: no workflow runs the screen tests (AGENTS.md rule 10). It waits for every fix card (E1, E2, E3) and for E4.1, whose driver it runs. At checkpoint C2 the lead takes out of its waits every card that is not Done and is not a P card (workflow-instruction.md section 10).

#### E7.2 Closure: the docs, the release notes and the version say what the code now does

- **Serves:** ruling 10, intake item 8. **Size:** small. **Tier:** sonnet. **Group:** closure.
- **Waits for:** E4.2, E4.3, E5.1, E5.2, E5.3, E5.4, E6.1, E6.2, E6.3, E6.4, E6.5, E7.1. **Never at the same time as:** no card.
- **Done when:**
  1. `release-notes.md` of this package holds the seven sections; if E6.4 is Done it also holds `## What changed for a player`, and the validator's last line is in the receipt.
  2. The version surfaces read `0.52.0` (decisions.md D-38): `git grep -l '0\.51\.0' -- . ':!docs'` prints nothing. `docs/stc/current-release.json` names this package.
  3. The architecture docs agree with the code for every card that is Done; each card's own docs lines are checked, not written again.
  4. `later_package` of the card plan is complete: every card that moved at a checkpoint is in it.
- **Owned files:**
  - `docs/stc/current-release.json`
  - `apps/desktop/src-tauri/tauri.conf.json`
  - `apps/desktop/package.json`
  - `apps/desktop/package-lock.json`
  - `apps/desktop/src-tauri/Cargo.toml`
  - `apps/desktop/src-tauri/Cargo.lock`
  - `apps/desktop/src/**/*.ts` (only the files that `git grep -l '0\.51\.0' -- . ':!docs'` lists: the tests that pin the version and the helper `apps/desktop/src/testSupport/makeSurface.ts`)
  - `docs/stc/stc-52-pathfinder-fixes-and-system-parts/README.md`
  - `docs/stc/stc-52-pathfinder-fixes-and-system-parts/progress.md`
  - `docs/stc/stc-52-pathfinder-fixes-and-system-parts/release-notes.md` (new)
- **Tests:**
  - python3 scripts/affected_tests.py --base origin/tranche-52 (run what it prints through scripts/run_tests.sh; the output goes in the receipt)
  - python3 scripts/tranche/validate-tranche-notes.py --release-notes-path docs/stc/stc-52-pathfinder-fixes-and-system-parts/release-notes.md
  - python3 scripts/check_doc_links.py
- **Notes:** The lock file of the desktop crate is a file most tests read, so the picker answers FULL for it. The PR check is that full run; the card runs the tests that pin the version and says so in the receipt. It waits for every card of E4, E5 and E6 that is still in the plan: the release notes and the docs are written after the last of them. A card that a checkpoint or the planning cut-off moved is taken out of these waits by the lead in the same step (workflow-instruction.md section 10). E4.3's wait is met by its planned `partial`: every item but item 5 holds and is merged.

#### E7.3 Closure: board, branch sweep, pull request into develop, build watch

- **Serves:** CODEX-516, CODEX-517, CODEX-521, CODEX-525, CODEX-178, CODEX-436. **Size:** small. **Tier:** sonnet. **Group:** closure.
- **Waits for:** E7.2. **Never at the same time as:** no card.
- **Done when:**
  1. The board shows only `Done` and `Verified`, or a card that moved carries the tag `STC-53-intake` and is off the Epic and the board.
  2. Local and remote `stc52/*` branches and their worktrees are gone, each checked by content before it is deleted. Each card's `CARGO_TARGET_DIR` is deleted.
  3. The pull request `tranche-52 -> develop` has the line `Write-scope: lead <reason>` if E5.2 is Done, its check is green, and it is merged with `scripts/merge_pr.sh`.
  4. The build after the merge (`publish-tester-release.yml`) is green. Each intake card's comment names the alpha that holds its fix (`gh release list --limit 1`).
  5. CODEX-436 gets a comment with the measured time of the root job and its command (decisions.md D-26).
  6. The retrospective `docs/retro/stc-52-pathfinder-fixes-and-system-parts-retrospective.md` exists and is cited from `references/README.md`.
  7. E4.3's item 5 is proven on this pull request, and E4.3's receipt says `complete`, before the merge. No card of the plan is open at the merge: each is Done, or moved with the tag `STC-53-intake`.
- **Owned files:**
  - `docs/stc/stc-52-pathfinder-fixes-and-system-parts/progress.md`
  - `docs/stc/stc-52-pathfinder-fixes-and-system-parts/HANDOFF.md`
  - `docs/retro/stc-52-pathfinder-fixes-and-system-parts-retrospective.md` (new)
- **Tests:**
  - python3 scripts/affected_tests.py --base origin/tranche-52 (run what it prints through scripts/run_tests.sh; the output goes in the receipt)
- **Must not touch:** a release check before the pull request; a local run of what the PR check runs; a graph refresh (decisions.md D-37).
- **Notes:** The lead merges; the operator gates `test` and `main`. E4.3's proof on the pull request is done here.

## 5. What goes to STC-53

The list is the key `later_package` of `artifacts/cycle_0/card-plan.json`; its readable form is
`forward-scope-register.md`, "Candidates". The items with no card, and why, are the key `items_without_card`.

## 6. Does not cover

- No card of this page was run. Each "done when" is a plan.
- The collisions were found by comparing the owned files of the cards, and by the scouts' reading. The compare reads
  exact paths: a glob such as E4.3's is not matched against another card's file. A card that finds
  it must edit a file it does not own stops and asks the lead for the turn; it does not edit it.
- The picker searches by name and can miss a test. Each card adds the tests it knows read its change.
- The line numbers in the scout records are of `6e652fbbff3`; they move as cards land.
