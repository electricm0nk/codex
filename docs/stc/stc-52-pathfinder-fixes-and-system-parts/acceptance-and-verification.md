---
title: STC-52 — acceptance and verification
artifact_type: acceptance-and-verification
bundle_id: STC-52
date: 2027-01-01
---

# STC-52 — acceptance and verification

A card is accepted when its "done when" list (`epic-breakdown.md`, section 4) holds and the evidence below is in its
receipt. The table gives, per card, the one acceptance test that decides and the exact commands. It does not replace
the "done when" list.

Rules for every row:

- The first test step of every card is `python3 scripts/affected_tests.py --base origin/tranche-52`. Its output goes
  in the receipt. The card runs what it prints, and the commands of its row, through the door.
- A code card shows red first: the new test fails for the stated reason before the fix.
- "Screen" means a screenshot or a screen-test row in the receipt. "Paper" means the printed PDF page in the
  receipt.
- Every receipt says what its check does not cover (`AGENTS.md` rule 7).
- No command of this page was run at package build. They are the commands of the card plan, read against the repo
  by `python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/plan_check.py check`.

Short forms used in the table, each one exact command:

- **DESK `<filter>`** =
  `scripts/run_tests.sh -- cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- <filter>`
- **INGEST `<filter>`** = `scripts/run_tests.sh -- cargo test --locked -p codex-ingest --lib -- <filter>`
- **FRONT `<files>`** =
  `scripts/run_tests.sh -- bash -c 'cd apps/desktop && (test -d node_modules || npm ci --silent) && npm test -- <files>'`
- **TYPES** = `scripts/run_tests.sh -- bash -c 'cd apps/desktop && (test -d node_modules || npm ci --silent) && npm run typecheck'`
- A new worktree has no `apps/desktop/node_modules` (`ls -d apps/desktop/node_modules` fails in a fresh tree). FRONT
  and TYPES install first. A front-end command that fails before the install is not a red test.
- **CONVERT `<args>`** =
  `scripts/run_tests.sh -- cargo run --locked --release -p codex-ingest --bin sheet_rule_convert -- <args>`
- **WALK `<tree>`** =
  `python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/walk.py <tree> | head -1`
- `hub/` = `src/characterHub/` inside `apps/desktop`.

## 1. Per card

| Card | Accepted when | Evidence |
|---|---|---|
| E1.1 | in a healthy checkout the roster's `diagnostics` is empty and `withheld` names every creature not offered; an empty list draws no "Races not offered" block, and one real fault line still draws it | DESK `character_hub::tests::creation_roster character_hub::tests::every_offered_monster character_hub::tests::every_monster_table`; the second filter once more with `--nocapture` for the number of withheld creatures; FRONT `hub/createLayout.test.ts hub/raceCreationCoverage.test.ts hub/raceRoster.test.ts hub/rosterErrorMessage.test.ts`; TYPES |
| E1.2 | after a Pathfinder create the sheet of the new character is open; a refused create stays on the form; a failed open says "saved" and Create stays disabled for that draft | FRONT `hub/hubNavigation.test.ts hub/createLayout.test.ts hub/buildCreateCharacterOutcomeSurface.test.ts`; then the whole frontend set once, because the picker has no rule for the page file: `RUN_TESTS_WIDE_REASON='E1.2: the picker widens for CharacterHubPage.tsx' scripts/run_tests.sh -- bash -c 'cd apps/desktop && npm test'`; TYPES; screen: the sheet after Create (the rows follow in E7.1) |
| E2.1 | `list_class_spell_levels` answers `knowsWholeList` true for cleric, druid, paladin, ranger, warpriest, shaman, antipaladin and adept, and false for wizard, sorcerer, magus, witch, hunter, fighter and rogue; the tree equals a fresh conversion | INGEST `pcgen_import::sheet_rule::convert::`; CONVERT `--write`, then CONVERT `--check` exits 0; `git diff --stat origin/tranche-52 -- data/` in the receipt, each file that is not a class record or a stamp named with its reason; DESK `class_spell_levels::`; FRONT `hub/addSpellAffordanceModel.test.ts hub/spellDialogModel.test.ts hub/spellPickerOffering.test.ts hub/spellsTabModel.test.ts` |
| E2.2 | the Spells box shows the message as soon as a whole-list class is chosen; the notice holds no "knows no spells"; a wizard and a sorcerer keep their picker; the hand-written set is gone | FRONT `hub/createLayout.test.ts hub/spellDialogModel.test.ts hub/spellPickerOffering.test.ts`; TYPES; `grep -rn WHOLE_LIST_CASTERS apps/desktop/src` prints nothing; screen: one screenshot of the built app's form with a druid chosen, taken with the run-desktop driver, its path in the receipt (the card's last done-when item); the screen row is E7.1's |
| E2.3 | the tab lists every spell of the class list at each castable level, with description, no "Prepared" or "Known" word and no "Forget" on a listed spell; a held pick off the list stays; no name starts with `Codex-Named Unit`; no druid spell at levels 0 to 6 has an empty description as served, or each such spell is named and the tab says that the text is missing | FRONT `hub/spellsTabModel.test.ts hub/spellPickerOffering.test.ts hub/sheetTabs.test.ts hub/sheetLayout.test.ts`; DESK `class_spell_levels::` (it holds the count test and the test that joins the druid list to the served spell catalog and lists empty descriptions); TYPES; the druid sample imported once on the host and the tab read: the count per level in the receipt, beside `python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/count_class_list.py druid 6`; the time the tab needs to open, with how it was measured; screen: the druid's Spells tab |
| E2.4 | each known spell prints on its own line with its boxes; the row count equals the class list at castable levels (the test reads the count); no Typst warning on A4 and US Letter | DESK `print::blocks::print_pf_blocks:: print::blocks::spells::`; DESK `print::print_golden::` only if a heading or a page count moves; paper: the druid sample's sheet rendered once on the host, its page count in the receipt in place of the estimate |
| E3.1 | the walk prints `0 gates` on both trees; both trees equal a fresh conversion; the data diff changes only gates | WALK `data/sheet_rules` and WALK `data/starfinder-1e`, each printing `0 gates`; INGEST `pcgen_import::sheet_rule::`; CONVERT `--write` and CONVERT `--system starfinder-1e --write`, then CONVERT `--check` and CONVERT `--system starfinder-1e --check` exit 0; the five live tests of the card by name; `git diff --stat origin/tranche-52 -- data/` in the receipt; the text a player reads for a count over a type, quoted |
| E3.2 | Investigator 1 with the Sleuth archetype and Charisma 16 shows one luck figure of 3; with Gunslinger 1 and Wisdom 14 one combined line of 3 + 2; the grit and panache readings do not move | `scripts/run_tests.sh -- cargo test --locked -p codex --lib -- rules_core::sheet_rule::`; INGEST `pcgen_import::sheet_rule::`; CONVERT `--write`, then CONVERT `--check` exits 0; every pinned count that moved, with old value, new value and command; screen and paper: the luck line |
| E3.3 | Skill Focus, Spell Focus, Greater Spell Focus, Master Craftsman and Expanded Knowledge with no target, or a target off their list, are refused at creation, on the sheet and at level-up; an old save that holds Skill Focus with no target still loads | DESK `feat_catalog:: character_hub::tests::a_skill_chooser`; FRONT `hub/featTargetOptions.test.ts hub/manageItems.test.ts hub/createLayout.test.ts`; TYPES; screen: the create form asks for the skill |
| E3.4 | with Weapon Focus (Estoc) held, Weapon Specialization and Greater Weapon Focus list Estoc and no weapon without a Weapon Focus pick; a pick outside the list is refused on save; the create form and the sheet send the followed feat's picks | DESK `feat_catalog::`; FRONT `hub/featTargetOptions.test.ts hub/createLayout.test.ts`; TYPES |
| E3.5 | the probe is written in the receipt; a made gnome fixture with the knowledge line imports with no "kept as custom feat" line; Knowledge (engineering) shows +2 with its source; or the card ends `partial` with the import half done and the rest named by cause | INGEST `pcg_import::map:: pcg_import::fixtures_tests::`; `scripts/run_tests.sh -- cargo test --locked -p codex-ingest --test pcg_import_gnome_knowledge` (new); DESK `race_trait_picker::`; the ruled row for the difference to PCGen, named |
| E4.1 | two agent names that share a display today get two displays and two ports; a launch or stop of the second leaves the first alive; a build longer than the launch limit still ends with `Ready.` | `bash scripts/tests/test_run_desktop_driver.sh` (red first with `RUN_DESKTOP_DRIVER=<old copy>`); FRONT `scripts/ui-smoke/lib/appDataIsolation.test.mjs scripts/ui-smoke/lib/launchWindowWait.test.mjs`, the second also while a cargo test runs on the host; `bash scripts/verify.sh --local --only driver-selftest`; one real screen run of one row in a fresh build folder with no timeout variable set, its result file in the receipt |
| E4.2 | the tool's check exits 0 and the two ledgers do not change | `python3 scripts/oracle_harness/pcg_import_parity/ruled_rows.py --check` exits 0 (at package build: exit 1, `stale: explained_desktop.tsv`); `python3 -m unittest scripts/oracle_harness/pcg_import_parity/test_ruled_rows.py` from the repo root; `git diff --stat origin/tranche-52 -- scripts/oracle_harness/pcg_import_parity/explained.tsv scripts/oracle_harness/pcg_import_parity/explained_desktop.tsv` prints nothing |
| E4.3 | the PR check has a job `script-tests` that `report` needs; the desktop step has `--no-fail-fast`; a step checks the Starfinder tree; on the package pull request the job prints `Ran N tests ... OK`, and a scratch commit with one failing script test turns the check red | `RUN_TESTS_WIDE_REASON='E4.3 lists the red script tests once' scripts/run_tests.sh -- python3 -m unittest scripts/tests/test_*.py`, each failure listed with its cause; `python3 -m unittest scripts/tests/test_fast_linker.py scripts/tests/test_local_test_profile.py scripts/tests/test_pr_tests_workflow.py`; on the pull request: `gh pr checks <n>`; the last item is done with E7.3, and until then the card is `partial` with that one item named |
| E5.1 | `validate` exits 0 on the tree and 1 on each planted fault; `count` prints a total equal to the number of tracked files | `python3 -m unittest scripts/tests/test_owner_map.py`; `python3 scripts/owner_map.py validate`; `python3 scripts/owner_map.py count \| tail -1` beside `git ls-files \| wc -l`; the number of files placed only by a catch-all rule, with its command; the name guard on the diff; `python3 scripts/test_inventory.py render && python3 scripts/test_inventory.py check` |
| E5.2 | a planted diff with one foreign file exits 1 and names it; the same diff inside the part exits 0; the PR check fails with no `Write-scope:` line and passes with `lead` | `python3 -m unittest scripts/tests/test_owner_map.py scripts/tests/test_pr_tests_workflow.py scripts/tests/test_affected_tests.py`; one real call in the receipt: `python3 scripts/owner_map.py check --part tools --base origin/tranche-52` with its exit code |
| E5.3 | the parts page lets a fresh session start; every part has an owner rule, a check command that runs without the host, and a start text; the plan decides the points of D-30 | `python3 scripts/check_doc_links.py`; `python3 scripts/brief_check.py docs/architecture/parts.md` and the same on `artifacts/epic_5/split-plan.md`, each finding fixed or named |
| E5.4 | one fresh cloud session, started from the parts page alone, builds its part, runs its checks, pushes a branch and passes the scope check | the session's own output lines and its times in the receipt; `python3 scripts/owner_map.py check --part <its part> --base origin/develop` exits 0 on its branch; `bash scripts/cloud_setup.sh` ran there; each gap listed by cause |
| E6.1 | every kind has exactly one verdict row; the other direction is counted; 10 `yes` rows picked with a fixed seed each have an example the pack checker accepts | `python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_6/rule_kind_count.py --check` exits 0; the same with `--selftest`; the seed and the 10 examples in the receipt; the name guard on the diff |
| E6.2 | the page shows both ways, applies the rule of D-32 and names the language the rule picks; the question is on the card with `needs-todd` | `python3 scripts/check_doc_links.py`; `python3 scripts/brief_check.py docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_6/one-language.md` |
| E6.3 | each row of the pack-differences page has a target state, an order and an owner part; row 5.9 is answered | `grep -c '^\| [0-9]' docs/stc/stc-51-ui-testing-fixes/pack-differences.md` prints the number of rows to cover (13 at package build); `python3 scripts/check_doc_links.py` |
| E6.4 | the validator exits 0 on the STC-51 notes with the block and not 0 with the block removed; its test runs in a workflow | `python3 -m unittest scripts/tranche/tests/test_validate_tranche_notes.py scripts/tests/test_test_inventory.py`; `python3 scripts/tranche/validate-tranche-notes.py --release-notes-path docs/stc/stc-51-ui-testing-fixes/release-notes.md`, its last line in the receipt; the name guard on the diff; `python3 scripts/test_inventory.py render && python3 scripts/test_inventory.py check` |
| E6.5 | the diff holds the exact change to the three files; the question is on the card with `needs-todd`; nothing outside the repo is written | `git apply --stat docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_6/skills.diff` reads the diff; `git status --porcelain` shows only the diff file; after the operator's yes: the three `grep -c` lines of the scout record, part B5, each printing 1 or more |
| E7.1 | one screen run on the final code is green for every changed or new row, among them the row for P3 (druid chosen at creation: the message shows, "knows no spells" is forbidden); final code = every card of E1, E2 and E3 and E4.1 merged, with the commit of the run in the receipt | FRONT `scripts/ui-smoke/lib/resultsSkeleton.test.mjs src/testSupport/uiSmokeProbe.test.ts src/testSupport/uiSmokeSpecSchema.test.ts`; `RUN_TESTS_GUESTS= scripts/run_tests.sh -- bash -c 'cd apps/desktop && (test -d node_modules \|\| npm ci --silent) && RUN_DESKTOP_AGENT=stc52-e7-1 node scripts/ui-smoke/run.mjs --out $HOME/smoke-stc52-e7-1'`, in the background, with `RUN_DESKTOP_LAUNCH_TIMEOUT=3600` if E4.1 is not Done; the result file in the receipt |
| E7.2 | the notes hold the seven sections and the player part; the version reads `0.52.0`; the current-release file names this package | `python3 scripts/tranche/validate-tranche-notes.py --release-notes-path docs/stc/stc-52-pathfinder-fixes-and-system-parts/release-notes.md`, its last line in the receipt; `git grep -l '0\.51\.0' -- . ':!docs'` prints nothing; `python3 scripts/check_doc_links.py` |
| E7.3 | every card `Done` or moved; the pull request merged; the build green; each intake card names its alpha | `gh pr checks <n> --watch`; `scripts/merge_pr.sh <n>`; `gh run watch <build run id>`; `gh release list --limit 1`; `git branch -r --list 'origin/stc52/*'` prints nothing |

A figure in the column "Accepted when" that is a game value (3, 3 + 2, +2) is rule content, stated by the card's
test. It is not a count of this package.

## 2. The checkpoints of ruling 12

The lead runs these at the times of `decisions.md` D-3. All times are UTC.

| Checkpoint | Time | The test | Command |
|---|---|---|---|
| C0 | Saturday 2027-01-02 11:00 | E2.1 is `complete` | `grep -c -E '^- \*\*Status:\*\* complete' docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_2/E2.1_cycle_receipt.md` prints 1 |
| C1 | Saturday 2027-01-02 17:00 | at least 4 of the 6 P cards are `complete` | `for c in E1.1 E1.2 E2.1 E2.2 E2.3 E2.4; do grep -l -E '^- \*\*Status:\*\* complete' docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_${c:1:1}/${c}_cycle_receipt.md 2>/dev/null; done \| wc -l` prints 4 or more |
| C2 | Saturday 2027-01-02 23:00 | every card of E1, E2 and E3 is `complete`; an E3.5 that is `partial` by plan is counted apart: then 10 passes (`workflow-instruction.md`, section 10) | `for c in E1.1 E1.2 E2.1 E2.2 E2.3 E2.4 E3.1 E3.2 E3.3 E3.4 E3.5; do grep -l -E '^- \*\*Status:\*\* complete' docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_${c:1:1}/${c}_cycle_receipt.md 2>/dev/null; done \| wc -l` prints 11 |
| C3 | Sunday 2027-01-03 06:00 | the pull request `tranche-52 -> develop` is open | `gh pr list --head tranche-52 --base develop --json number,state` lists one open pull request |
| cut-off | when E7.1 is `complete`; not a clock time | which cards of E5 and E6 are not `complete`: they move to STC-53 as one block before E7.2 starts | `for c in E5.1 E5.2 E5.3 E5.4 E6.1 E6.2 E6.3 E6.4 E6.5; do grep -q -E '^- \*\*Status:\*\* complete' docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_${c:1:1}/${c}_cycle_receipt.md 2>/dev/null \|\| echo $c; done` prints the cards that move |

The receipts are read on `tranche-52` after a fetch, not in a card's own tree. The lead writes the result of each
checkpoint into `progress.md`, with the printed number. What happens when a test fails is in `decisions.md` D-3.

## 3. The package

The package is accepted when every item of the Definition of Done holds (`scope-draft.md`).

| Item | Check |
|---|---|
| Every card is `Done`, or moved under ruling 12 | `python3 -c "import json;d=json.load(open('docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/card-plan.json'));B={c['id']:c for e in d['epics'] for c in e['cards']};up=lambda i:{w for x in B[i]['depends_on'] for w in {x}|up(x)};print(sorted(set(B)-up('E7.3')-{'E7.3'}))"` prints `[]`: the merge has every card of the plan upstream; the board `Codex STC-52` shows only `Done` and `Verified`; a moved card carries `STC-53-intake` and is in `later_package` of the card plan |
| The card plan and the breakdown agree | `python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/plan_check.py check` and the same with `breakdown-check` print ok |
| One screen run on the final code | E7.1's result file |
| The pull request is merged after a green check | `gh pr checks <n>`; `scripts/merge_pr.sh <n>` |
| The build after the merge is green | `gh run watch <build run id>` for `publish-tester-release.yml` |
| Each intake card names the alpha that holds its fix | `gh release list --limit 1`; the comment on each card |
| The operator's own reading | the operator tests P1 to P5 on the alpha with a new druid and with the druid sample. `Verified` is the operator's state |

## 4. Does not cover

- The screen tests run on this host only. The PR check does not run them.
- The acceptance tests read a small set of characters: the test fixtures, one made gnome, and the druid sample.
  A class list with a missing or wrong spell passes every test here.
- The print is judged by tests that read the look's facts, and by one page looked at by eye. No test reads the PDF
  as a player does.
- The two hand checks with the druid sample (E2.3, E2.4) are done once. They are not a gate.
- The write-scope check is proven by planted diffs and one real call. Its first real use is STC-53.
- The cloud start is one run of one part.
