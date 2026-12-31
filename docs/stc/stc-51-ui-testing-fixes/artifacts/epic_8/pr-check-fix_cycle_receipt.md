# PR check fix: the five red checks of the pull request `tranche-51 -> develop` at `f164e0b8246`

- **Branch:** `stc51/pr-fix` from `origin/tranche-51` (`f164e0b8246`). Commits: `git log --oneline origin/tranche-51..origin/stc51/pr-fix`.
- **Red evidence:** PR check runs 52870606429 and 52870606371 at `f164e0b8246` (job logs 163675358618 root, 163675358654,
  163675358731, 163674839171).
- **Files changed:** `git diff --name-only origin/tranche-51...stc51/pr-fix`: two test-only Rust edits, one ledger, the
  release notes, this receipt, the retro events file. No shipping code changed, so the four no-stub checks have
  nothing to read.
- **Picker:** `python3 scripts/affected_tests.py --base origin/tranche-51` before the change printed `0 changed files`;
  after the commit it printed `5 changed files; 422 test files picked` (the ledger is named by 5 tests, which widens
  to the desktop bin). The picked set was not run: every change is a test assertion, a test helper or ledger rows, and
  the runs below are the tests that read them. The PR check runs the rest.

## 1. Root: `class_facts_sheet_rules::tests::every_roster_class_answer_is_counted`

- **Cause:** commit `2a1849f726b` (converter: `ABILITY:Class|AUTOMATIC|<Class>` resolves) lets the nine Advanced
  Class Guide classes (arcanist, brawler, hunter, investigator, shaman, skald, slayer, swashbuckler, warpriest) reach
  their class-skill records; the count of classes whose class skills are known at every level moved 50 -> 59. The same
  commit pins each of the nine in `class_skill_sheet_rules`. 59 is correct: no class flipped wrongly.
- **Fix:** the pin `(59, 50, 59, 39)` -> `(59, 59, 59, 39)` with a comment naming the cause.
- **Which rows changed:** at HEAD all 59 ROW lines print `class skills known`; the nine rows above are the ones the
  commit's deleted fallback list named. Not checked: the ROW lines on `origin/develop` were not run, so "these nine
  were the nine Unknown ones" rests on the commit's diff, not on a develop run.
- **Green:** `scripts/run_tests.sh -- bash -c 'cargo test --locked --lib -- --ignored --exact rules_core::pilot_compute::class_facts_sheet_rules::tests::every_roster_class_answer_is_counted --nocapture'`
  (ran on this box, no guest configured): `roster 59: ... class skills known at every level 59 ...`,
  `test result: ok. 1 passed`.
- `git grep -n "59, 50, 59"` outside docs: no other pin.

## 2. Desktop: `character_hub::tests::weapon_copy_name_market_record_prints_its_own_name_or_the_copys`

- **Cause:** the carried weapons moved off page 1 to the Other Weapons block (`16222b2c899` and its batch; operator
  ruling). The test's Flail is carried (`SelectedInactive`), so it prints on `otherWeapons`; the helper read only the
  `weapons` block. The name is not lost: the line exists in the other block.
- **Fix:** `weapon_copy_name_print_labels` reads `weapons` (still required) and then `otherWeapons`. The assertions on
  the copy's name (`Flail, Heavy (carried)`, `Flail +1 (Heavy) (carried)`, no `(Base)`) are unchanged. The helper's
  other caller, `weapon_copy_name_imported_paladin_names_its_rows_and_print`, was run too.
- **Green:** both tests `ok` in the desktop run below.

## 3. Desktop: `pcg_import_parity_desktop_committed_characters` (4 stale ruled rows)

- **Confirmation:** the gate compares every field the PCGen export holds (`compare` maps a missing Codex value to
  `absent`, a difference). The committed exports `tests/fixtures/pcg_characters/{cryptic,gunslinger}/*.values.txt`
  still hold `SKILL.11.NAME=Perception`, `TOTAL=7 / 10`, `MISC=5 / 7`, so the fields are compared, and the CI log shows
  `cryptic ... differences 0` and `gunslinger ... differences 0`: Codex now equals PCGen. Likely fix: the skills fold
  (`f1ceaebfd7c`); not bisected.
- **Fix:** the 4 rows (`skill.perception`, `skill.perception.misc` for both builds) removed from
  `scripts/oracle_harness/pcg_import_parity/explained_desktop.tsv`, by hand: `ruled_rows.py --stale` keeps them,
  because the STC-47 difference table still lists them and the tool rewrites a table-measured row. A later
  `ruled_rows.py` write without `--stale` puts them back, and `ruled_rows.py --check` now exits 1 (no workflow runs
  it: `git grep -n ruled_rows.py -- .github scripts/verify.sh` prints nothing). Not changed: the rulings file or the table.

## 4. Desktop: `pcg_import_parity_desktop_pf_cleric` (1 stale ruled row)

- **Confirmation:** `scripts/oracle_harness/pcg_import_parity/exports/pf_Cleric.txt` holds `WEAPON.1.NAME=Light Crossbow`,
  `WEAPON.1.ATTACK.0=+0` (unchanged on this branch: `git log origin/develop..HEAD -- scripts/oracle_harness/pcg_import_parity/exports`
  prints nothing), so `weapon.crossbow_light.attack.0` is still compared, and `pf_Cleric ... differences 0`. Codex now
  prints 0: `a4816e76f53` (a light crossbow fired with one hand takes -2).
- **Fix:** `ruled_rows.py --stale <the CI stale lines>` dropped the row.
- **Green:** see the desktop run.

## 5. Validate bound release manifest(s)

- **Cause:** `docs/stc/stc-51-ui-testing-fixes/release-notes.md` had `## Known Gaps` and no `## Update Eligibility`.
- **Fix:** `## Known Gaps` -> `## Known Issues` (the content lists open issues), moved after Verification Evidence (the
  validator wants the canonical order); `## Update Eligibility` added in the STC-50 shape. Its claim: this package
  changes no update file (`git diff --name-only origin/develop...HEAD | grep -iE 'updat|channel|release-manifest'`
  prints nothing), so 0.45 or newer still reads the update files.
- **Red / green:** `python3 scripts/tranche/validate-tranche-notes.py --release-notes-path "$(python3 tools/release/resolve_release_notes.py --repo-root .)"`:
  before, `status: error` (both headings missing); after the rename, `out of order`; after the move, `status: ok`.

## Desktop run

`scripts/run_tests.sh -- bash -c 'export PCGEN_REPO_DIR=$HOME/workspace/repos/pcgen PCGEN_CORPUS_ROOT=$HOME/workspace/repos/pcgen/data; cd apps/desktop/src-tauri && cargo test --locked --bin codex-desktop -- --ignored --exact <the 3 desktop tests of failures 2 to 4> character_hub::tests::weapon_copy_name_imported_paladin_names_its_rows_and_print'`
(the oracle checkout is at the pin `7f818006e37`): ran on this box (no guest configured); the four `... ok`, `test result: ok. 4 passed; 0 failed; ... 1786 filtered out; finished in 605.64s`.

Also: `python3 -m unittest test_ruled_rows` (in the harness folder): 13 tests OK. Name guard on the diff: 0 hits.

## Not checked

- The develop ROW lines of failure 1 (see 1).
- Any test the PR check had not reached beyond the greps for the old pin and the removed rows.
