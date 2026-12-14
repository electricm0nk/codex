---
canonical: true
owner: operator
bundle_id: STC-47
slug: pcgen-import
canonical_branch: tranche-47
artifact_type: scope-draft
date: 2026-12-06
status: authored, not accepted, not launched — launch waits for the operator's go in progress.md "## Operator replies"
---

# STC-47 Scope Draft — The PCGen Import

## §1 Intent

A PCGen character file imports into Codex and prints the same numbers PCGen prints, or a number the operator ruled
on. The import does not fail on a file of the test set that PCGen loads: what the engine refuses is left out and
listed under "Import Errors". Beside the import, the first three monster classes become playable, with the monster
race and racial hit dice they stand on, and the last Starfinder picks the player cannot make become picks. The work is
STC-45's Epic 4 and its Starfinder rest, moved here by the operator on 2026-12-05
(`../stc-45-abilities-feedback/decisions.md §15`). Source: `../stc-47-intake.md`, items 8, 9 and 10, with the rulings
of 2026-12-06 written in those items and quoted in `decisions.md §1` and `§2`.

## §2 Measured baseline (2026-12-06, `tranche-47` at `b7de7a56a5`, which holds `origin/develop` `354fa5e310`)

Every command runs from the repo root. `S` is `docs/stc/stc-45-abilities-feedback`. `OWN` is the owner count:
`awk -F'\t' 'NR==FNR{c[$1]=$2;next} FNR>1{n[c[$5]]++} END{for(k in n) print n[k], k}' $S/artifacts/epic_1/e1.7/mechanisms.tsv $S/artifacts/epic_1/difference-table.tsv`.

| Figure | Value | Command |
|---|---|---|
| Differences between the import and PCGen (the committed ceiling) | 10,735 rows: 9,352 on the sheet list, 1,383 on the import list | `cat tests/fixtures/pcg_characters/difference-count.txt`; per list `awk 'END{print FILENAME, NR-1}' tests/fixtures/pcg_characters/differences-sheet.tsv` and the same on `differences-import.tsv` |
| Of those, rows that wait on a ruling or on the two refused files | 548 of 10,735: 107 rule rows (card E4.13n; 112 at E1.7, E3.15 removed 5) and 441 rows of the two refused files (381 `pf_goldielocks`, 60 `sf_mechanic_drone`) | `OWN`, rows `E4.13n` and `E4.13l` |
| Of those, rows whose owner is a closed STC-45 card | 489 of 10,735 (E3.13 177, E8.5 153, E8.10 111, E3.9 40, E3.4 8), in 8 mechanisms | `OWN`, rows `E3.*` and `E8.*` |
| Mechanisms in the table | 72 | `awk -F'\t' 'NR>1{c[$5]++} END{for(k in c)n++; print n}' $S/artifacts/epic_1/difference-table.tsv` |
| Builds the comparison holds | 62: 55 committed characters and PCGen's 7 sample characters | `awk -F'\t' 'NR>1{b[$1]=1} END{for(k in b){n++; if(k ~ /^(pf\|sf)_/)s++}; print n, s}' tests/fixtures/pcg_characters/differences-import.tsv`; `ls tests/fixtures/pcg_characters/*/*.pcg \| awk 'END{print NR}'` |
| Local sample files (outside the repo) | 38 | `find "$CODEX_SAMPLE_DIR" -name '*.pcg' \| awk 'END{print NR}'` |
| Import cards moved from STC-45 | 28 (E4.1 – E4.13, E4.13a – E4.13n, E4.MC; E4.MC is one of the 28) | `awk '/^### E4\./{n++}END{print n}' $S/epic-breakdown.md` |
| Scout plans for those cards | 26 of 28 (none for E4.13 and E4.MC) | `ls $S/artifacts/epic_4/scout \| awk 'END{print NR}'` |
| Open Starfinder census rows | 27 of 219 choice rows (192 `ok`; 285 rows in all): 10 skill ranks, 15 never offered, 1 other, 1 ability increase. 16 of the 27 name the drone | `awk -F'\t' 'NR>1{n[$9]++}END{for(k in n)print n[k],k}' $S/artifacts/epic_6/sf-choice-census.tsv` |
| Tabled casters the hub test proves | 7 of 10 (E2.12's ten); the three that wait are this package's | `awk '/fn a_spell_past_the_known_count_of_a_tabled_caster/{f=1} f&&/^            \("[a-z_]+", "[a-z_]+", (None\|Some)/{n++} f&&/\] \{/{if(n)exit} END{print n}' apps/desktop/src-tauri/src/pf1_adapter.rs` |
| "retire in 0.47" lines in the scripts | 16 lines in 4 files | `grep -rn -i "retire in 0.47" --include=*.py --include=*.json scripts \| awk 'END{print NR}'`; files: `git grep -l -i "retire in 0.47" -- scripts '*.json' \| awk 'END{print NR}'` |
| Live lines that name a passed or wrong retirement version (DoD row 9's set) | 22 lines in 7 files | `git grep -n -i -E 'retire in 0\.4[67]\|0\.47 stops\|until 0\.47' -- . ':!docs/stc' ':!docs/retro' \| awk 'END{print NR}'`; files: the same with `-l` |
| Added lines of this branch that hold a guarded name | 0 hits in 287 lines | `git log -p origin/develop..HEAD \| python3 -I scripts/name_term_guard.py --scan-stdin` |

Not measured: how many monster and kit classes, and how many races with racial hit dice, the pinned PCGen data
holds (card E0.1); how many traits the test set names that our data lacks (card E0.2); how many rows the wider
comparison of card E0.4 adds; any time per card (card E0.P).

## §3 Epics

58 cards. `decisions.md §4` gives the reason for each card that STC-45 did not hold.

| Epic | What it delivers | Cards |
|---|---|---|
| C | Launch and version chores: version 0.47.0 on every surface; every live note that names a passed retirement version says 0.48 | C0, C1 |
| E0 | Instruments: the monster class, kit class and racial-hit-dice count; the missing-trait count; the comparison widened to three shapes it skips today; the difference table re-derived at the base with an owner card for every row; the run plan | E0.1 – E0.4, E0.P, E0.MC |
| E4 | The import: STC-45's Epic 4, IDs kept so the scout plans still match, with the rulings of 2026-12-06 applied. 36 cards: the 28 moved, with E4.13l split in two (both refused files are made to work), E4.13n split in five (three fixes, one data add, six `ruled` rows), and three new cards for the 489 rows no open card owned | E4.1 – E4.12, E4.13, E4.13a – E4.13k, E4.13l1, E4.13l2, E4.13m, E4.13n1 – E4.13n5, E4.13o – E4.13q, E4.MC |
| E5 | Monster classes: a monster race is a race and its racial hit dice are class levels; Guardian Naga and Spirit Naga levels on a naga; Sorcerer/Cleric (Arcane) from its host race, printed; the dragon age kit and racial traits that `pf_goldielocks` needs | E5.1 – E5.4, E5.MC |
| E6 | Starfinder picks: the drone's picks offered, saved and changed; an ability increase changed after the level-up; skill ranks asked at creation and edited on the sheet, the maximum checked in the backend | E6.4a, E6.4b, E6.5, E6.MC |
| E7 | Closure: the scan, the retrospective and the sweep; release notes and pointer; architecture docs; graphify last; PR, merge and the publish watch | E7.1 – E7.5 |

Where the epics meet:
- **E5 and E4.13l1.** `pf_goldielocks` needs Sorcerer/Cleric (Arcane), the Dragon racial class at 30 levels (8 from
  the race, 22 from the age kit) and the Gold Dragon race with its racial traits. E5.4 builds them; E4.13l1 then
  clears the file's 381 rows. Evidence: `scripts/oracle_harness/pcg_import_parity/exports/pf_goldielocks.txt`
  (its `CLASS` lines) and `tests/fixtures/pcg_characters/differences-import.tsv` (the `pf_goldielocks race` row).
- **E6.4a and E4.13l2.** `sf_mechanic_drone` needs the drone's picks to have save keys. E6.4a sets them; E4.13l2
  then makes the import take a drone companion file and clears the file's 60 rows. This reverses a rule made by
  design in SD-42 (`decisions.md §3` D-7; the operator ruled "Onto its mechanic" on 2026-12-06, `§7.3`).
- **E4.13c and E4.13n1** both change the attack line. E4.13c runs first.
- **E4.13n2** (one skill per specialty) changes the saved skill shape. It carries an old-save test and runs before
  E4.13b.
- **E6.5 and the battleflower archetypes.** Ten archetypes are gated on 2 ranks in Profession (Dancer), so none can
  be taken at creation today (`$S/artifacts/epic_6/E6.4_cycle_receipt.md`, attempt 6, "Discovered cards"). E6.5's
  acceptance holds a test that gives the ranks at creation and takes one of them.

## §4 Definition of Done

STC-47 is done only when every row below holds on `tranche-47` **and every card is `complete`** (row 13). Every row
has one gate command in `acceptance-and-verification.md` and named closing cards (`decisions.md §6`). Rows 1 – 6 are
STC-45's rows 7 – 12, moved with the changes listed in `decisions.md §4.6`. A check marked *new* does not exist yet;
the card named makes it, and acceptance may not use a weaker one.

1. **The comparison's difference count is 0** for every build of the committed set (62 builds, §2), every printed
   value compared except three shapes, fixed here (PCGen prose; a value PCGen does not export; the operator's own
   file, which is counted and printed). Any other shape E0.4 finds not compared is a new card under E4.13 or a
   `blocked-escalated` entry asking the operator for a ruling; it is never added to this list by a receipt. The
   count is a measurement only when, at one commit, the committed number reads 0 **and** both comparison tests pass.
   A rule difference stays only as a `ruled` row of `explained.tsv` or `explained_desktop.tsv`, and only for the seven
   rulings Q-E1.7-2, -4, -6, -8, -9, -10 and Q-5c (Q-5c ruled 2026-12-06, `decisions.md §2.11`); each row's decision
   cell names its Q id and its section of `decisions.md §2`. The count of traits the test set names that our data lacks is committed, each with its source
   book and whether we hold that book (*new*, card E0.2).
2. **Every file of the committed set imports with an empty "Import Errors" section**, `pf_goldielocks` and
   `sf_mechanic_drone` included (*new* test, card E4.4). For the 38 local samples, the import succeeds and every
   listed error has a card that is `complete` or is a book that STC-48 item 2 owns, by a table in E4.MC's receipt.
3. **No import ends in "Import failed"** for a file of the named sets: the 62 builds of the committed set, and the 38
   local samples when `CODEX_SAMPLE_DIR` is set. Files outside these sets are not covered. What is left out is listed
   under "Import Errors", one line per thing; the user can approve one report through `send_report`; a build with no
   key says so (*new* tests, cards E4.4 and E4.5).
4. **Languages, biography and notes** from a `.pcg` land in `bio.json`'s own fields; no "Languages" or "Biography"
   custom feat is made.
5. **Adventurer's Armory 2 and Melee Tactics Toolbox** are in our data with a licence classification; the
   Spider-silk Bodysuit and the Estoc resolve; the book census is committed with its per-book counts
   (`scripts/book_onboarding_check.py` is *new*, card E4.10).
6. **The starter character of card E4.12** (a drow two-weapon ranger, under its own name: the operator ruled Q-1
   "Keep the name" on 2026-12-06, `decisions.md §7.1`; the name stands in no file outside the D-24 list) is built in PCGen, imports, is a starter character that "Restore starter characters"
   restores, and its custom entries are listed with their notes. The exception is written in
   `docs/governance/ogl-pi-blacklist.md`.
7. **The three monster classes are playable and print.** The hub test's loop holds 10 of 10 tabled casters, Guardian
   Naga, Spirit Naga and Sorcerer/Cleric (Arcane) among them, and passes; one print test per class shows its spell
   rows. The count of the other monster classes, kit classes and races with racial hit dice is committed, and a
   re-run of its command agrees (*new*, card E0.1).
8. **The Starfinder census, made again into this package's `artifacts/epic_6/`, holds no gap row:** 0 rows whose
   verdict is outside `ok`, `creation fact`, `granted`, `not a class, theme, race or archetype choice` and
   `no record grants it`. That covers `cannot pick`, `cannot change`, `gate not enforced` and `count not enforced`
   (27 rows today, §2). `GAP_CARDS` holds no line, so a gap that returns fails the census test. Today that test
   proves only that each gap names a card.
9. **No live line outside `docs/stc/` and `docs/retro/` names 0.46 or 0.47 as a retirement version** (22 lines
   today, §2); they say 0.48. The closed packages' files and this package's own history keep the old words. The
   upgrade path for installed apps is unchanged: the six legacy wire values are still listed and still accepted.
10. **Nothing that exists breaks:** the full verify (`scripts/verify.sh --release`) is green and every
    `test result: FAILED` line is attributed to its suite by name; the UI smoke rows this package adds pass (the
    Import Errors section, the report prompt, the restored starter character, Starfinder skill ranks at creation and
    on the sheet); the `linux-build-check` workflow is green on the pull request. That workflow is the only place the
    app is built; `verify.sh` runs neither it nor the UI smoke.
11. **New work keeps the name rules.** No added line of `origin/develop..origin/tranche-47` holds a guarded name or
    a token shape. A new test or fixture is named by what it guards and has its row in
    `docs/testing/test-inventory.tsv`; the package-name guard and the test inventory check pass.
12. **The sweep is done and graphify ran last.** No STC-47 lane branch or lane worktree is left, local or remote,
    and the `stc-47-intake` branch and worktree are gone; graphify ran on a clean tree equal to `origin/tranche-47`,
    and the receipt names that commit.
13. **Every row above holds on `tranche-47` and every card of the board is `complete`.** A filed blocker, `partial`,
    `declined` or `blocked-escalated` is not `complete`.

## §5 Out of scope

| Item | Where it went | Revisit when; who checks; cost until then |
|---|---|---|
| The 121 first-party PF1e books we lack, of 158 book rows (`awk -F'\t' 'NR>1 && $1=="paizo"{p++; if($4=="none")u++} END{print p,u}' $S/artifacts/epic_0/book-census.tsv`) | `../stc-48-intake.md` item 2 | When the operator opens STC-48. E7.1's scan lists STC-48 as not opened and carries the 121 as an open item. Cost: those books stay missing, which the operator called "a huge bug" on 2026-12-03 |
| Removing the `release_notes_path` label and the other legacy wire values | `../stc-48-intake.md` items 1 and 3 | When the testers are on 0.45 or newer (operator, 2026-12-06: not met). STC-48 checks it before its card runs |
| Pathfinder books of other publishers | their own private repo, as add-on packs (`../stc-47-intake.md` item 2; operator ruling) | Not this repo's work |
| Monster classes, kit classes and monster races past the ones named in §3 | a later package | When card E0.1's count is committed, the operator sizes a package from it at this package's closure. E7.1 files the item, with the count and its command, in `../stc-48-intake.md`. Cost: those classes are not playable |
| The Pathfinder folder move | STC-46 deferral L-2 (`../stc-46-rule-packs/forward-scope-register.md §3`) | After L-1, or when STC-47 closes, whichever is later. The lead records the close date at `workflow-instruction.md §11` step 9, after E7.5's publish is green and G-12 and G-13 pass (`forward-scope-register.md` F-4) |
| Rule packs | STC-46 | — |
| The choice gaps of Pack B's game | Pack B's repo. The cards were sent on 2026-12-04; receipt by that session is **not confirmed** (`../stc-47-intake.md` item 7) | The item stays open in `forward-scope-register.md` until the receipt is confirmed. E7.1 checks |

## §6 Size, runs and the other package

**Size.** 58 cards (C 2 + E0 6 + E4 36 + E5 5 + E6 4 + E7 5), counted from the §3 table. The same count comes from
the board: `awk -F'|' '$2 ~ /^ (C|E)[0-9]/' docs/stc/stc-47-pcgen-import/kanban.md | awk 'END{print NR}'`. The scope
draft of `b7de7a56a5` said "about 40"; its sum was 42 and left out E7.

**Runs.** A: C, E0. B: E4.1 – E4.12, E5, E6, and the four E4.13 cards that wait on no Run C card (E4.13a, n2, n3,
n4). C: the rest of E4.13, then E4.MC. D: E7. E0.P writes the run plan with a measured projection and prices the
E4.13 cards by rows, not as one cycle each; no run passes 7 days without a re-plan.

**How it runs** (`decisions.md §5`). The lead runs with ultracode on and dispatches every wave as a Workflow script.
Cards in different lanes run at the same time, each lane in its own worktree with its own build folder. The limits
are the tokens and the build slots, not the agent count: at most 3 cargo processes on the box, shared with STC-46,
plus one run on each of `test-01` and `test-02`, through `scripts/run_tests.sh`. Read-only work is never the limit.

**The other package.** STC-46 runs in parallel. Its Run 0 is in `develop`
(`git merge-base --is-ancestor 1d418a5b46 origin/develop` exits 0). As of `origin/tranche-46` `dcaff8e28b` it has
written no file under `data/` and no Pathfinder module
(`git diff --name-only origin/develop...origin/tranche-46 | awk '/^data\//{n++} END{print n+0}'` prints 0, of 185
changed paths). It plans edits to `apps/desktop/src-tauri/src/print/**` and `src/saved_character/mod.rs` in its
later runs. The two packages share these files; the second package to merge into `develop` rebases them, and a
generated file is made again, never merged by hand (`decisions.md §8` has the rule for each):

- the `generate_handler!` list in `apps/desktop/src-tauri/src/main.rs`;
- `docs/testing/test-inventory.tsv` and its rendered `test-inventory.md`; `scripts/slow-tier.tsv`;
- `apps/desktop/scripts/ui-smoke/spec.json` and its rendered `docs/testing/ui-smoke-inventory.md`;
- `apps/desktop/src-tauri/src/print/**`: STC-47 edits the Pathfinder blocks; STC-46 adds one pack layout entry;
- `apps/desktop/src-tauri/Cargo.toml` and `Cargo.lock`: STC-46 adds crates; STC-47 changes the version line;
- `docs/stc/current-release.json`: the package that merges last sets it; 0.47 never goes back to 0.46;
- the gate files `scripts/verify.sh`, `scripts/verify-baselines.env` and `.github/workflows/**`;
- the pages of `docs/architecture/` both closures touch.

`print/**` and `spec.json` are not in STC-46's own shared list (`../stc-46-rule-packs/epic-breakdown.md §0`), and
STC-46 treats a write there as a stop. C0 does not pass until that list names them (`decisions.md §8`).

## §7 Acceptance

The operator instructed on 2026-12-06 that the package be built from this draft. That is not the go to launch.
**Launch still waits for the operator's go, recorded in `progress.md ## Operator replies`.** With it the operator
either accepts `decisions.md §3` (the lead defaults) or names the ones to change. The questions of `§7` were
answered on 2026-12-06; those answers are rulings, not the go. **No go = no launch.**
