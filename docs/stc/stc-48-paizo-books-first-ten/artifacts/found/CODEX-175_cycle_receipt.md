# CODEX-175 cycle receipt

Card ID: CODEX-175 (found in E2.1, CODEX-28, report `artifacts/epic_2/E2.1-independent-check.md` §"Finding 3"). Status: complete.
YouTrack: CODEX-175 State Done, set after landing and read back; comments: 3 (start, done, attempt-2 head SHA note).
Found cards: none.
Commits on `stc48/found-CODEX-175` (`git log --grep 'found CODEX-175'` on tranche-48): the code, test and data commit (`0f9c4cc36c` before the rebase), and this receipt with the cycle-log line and the retro events.
Base: `origin/tranche-48` `d9dc391170`.

## Build scope with SHA
- Code commit: `0f9c4cc36c` (scripts, tests, census TSV, inventory note). After it only docs changed: `git diff --name-only 0f9c4cc36c a5d2bfb70c` -> the receipt, `progress.md`, `docs/retro/events/stc48-found-codex-175.jsonl`.
- Attempt 1 ran its figures on the working tree that became `0f9c4cc36c`; it did not record the head per run. Attempt 2 re-ran every run below **at HEAD `a5d2bfb70c`** (`git rev-parse --short=10 HEAD` in `.worktrees/stc48-found-CODEX-175`, 2026-12-18), with the same results:
  - the 10-file unittest set of "Picker and runs" -> `Ran 137 tests ... OK (skipped=1)`, exit 0 (local);
  - `python3 scripts/book_census.py --check --output docs/stc/stc-48-paizo-books-first-ten/artifacts/epic_0/book-census.tsv` -> `rows=186 pcc_total=339 ... our_folders=50 mapped_rows=50`, exit 0;
  - the card's own command (Acceptance, first line) -> `264 24`.
- Scope: Python scripts and data only; no Rust file changed, so no cargo build or test (`git diff --name-only d9dc391170 0f9c4cc36c | grep -c '\.rs$'` -> 0).

## Criterion (the card's description)
"Test first in `scripts/tests/test_book_census.py` (and the census_independent test if there is one): a no-tab `.COPY=` row is a unit, a no-tab `.FORGET` is a directive. The census TSV (`artifacts/epic_0/book-census.tsv`) and every figure that reads it are re-derived; each moved figure is named with old and new value; `book_census.py --check` exits 0. Any gate or test that pins the census figures moves in the same commit."

## What changed
- `scripts/census_independent.py` `_parse_lst_rows`: a line with no tab is a row when it is a bare `X.COPY=Y` (a unit, tallied in `copy_derivation`), `X.FORGET` or `X.MOD` (directives, not units). Any other no-tab line is still skipped: the pinned PF data holds 89 such lines, among them a stray `1` in a class file and bare proficiency names (`find $PCGEN_CORPUS_ROOT/pathfinder -name '*.lst' -print0 | xargs -0 awk '$0!~/\t/ && $0!~/^[ \t]*#/ && $0~/[^ \r]/ && $0!~/^[^:]*:/ && $0!~/\.(COPY=|FORGET|MOD)/' | wc -l` -> 89). Lines with a tab are read as before (identity unchanged). The module docstring states the rule. `book_census.py` reads units through `count_objects`, so it needed no change of its own.
- No-tab shapes in the pinned PF data (same `find`, classified): `.COPY=` 585, `.FORGET` 8, `.MOD` 12, other 89. None of the 585 `.COPY=` lines holds a `:` (so none is dropped by the directive rule): `... | xargs -0 awk '$0!~/\t/ && $0~/\.COPY=/ && $0!~/^#/ && $0~/:/' | wc -l` -> 0.

## Tests (red first)
- `scripts/tests/test_census_independent.py` `test_a_copy_row_with_no_tab_is_a_unit_and_a_forget_row_with_no_tab_a_directive`: a tagged row, two no-tab copies (one with `\r\n`), a no-tab `.FORGET`, a no-tab `.MOD`, a stray `1` -> equipment 3, copy 2, forget 1, mod 1.
- `scripts/tests/test_book_census.py` `test_a_copy_row_with_no_tab_is_an_equipment_unit_and_a_forget_row_is_not`: `pcgen_equipment` 3, `pcgen_mod_rows` 1.
- Red before the fix: `scripts/run_tests.sh -- python3 -m unittest scripts/tests/test_book_census.py scripts/tests/test_census_independent.py` -> `FAILED (failures=2)`, `AssertionError: '1' != '3'` and `AssertionError: 1 != 3` (the two new tests). Green after: `Ran 34 tests ... OK`.
- Both test files already have their inventory rows; `python3 scripts/test_inventory.py check` -> `ok: 1444 units = 1444 inventory rows`.

## Picker and runs
`python3 scripts/affected_tests.py --base origin/tranche-48` (after the change):
```
5 changed files; 4 test files picked
run now:
  python script tests:
    python3 -m unittest scripts/tests/test_book_census.py scripts/tests/test_census_independent.py tools/release/test_resolve_release_notes.py tools/release/test_verify_release_consistency.py
why (rule per changed file):
  docs/stc/stc-48-paizo-books-first-ten/artifacts/epic_0/book-census.tsv: rule 3 data: named by 2 tests, 0 stages
  docs/stc/stc-48-paizo-books-first-ten/content-unit-inventory.md: rule 6 docs: docs
  scripts/census_independent.py: rule 4 script: named by 1 tests, 0 stages
  scripts/tests/test_book_census.py: rule 1 test file: a python test
  scripts/tests/test_census_independent.py: rule 1 test file: a python test
```
Run, widened by hand to every test that imports a script reading `count_objects` / `_parse_lst_rows` (`grep -rlE 'census_independent|book_census|book_onboarding_check|card15_reconcile|ingest_class|ingest_simple_filename_kinds|book_inventory_producer|trait_census' scripts/tests tools --include='test_*.py'`, 8 files), after `eval "$(bash scripts/fetch-pcgen-oracle.sh --check --quiet)"`:
`scripts/run_tests.sh -- python3 -m unittest scripts/tests/test_book_census.py scripts/tests/test_book_inventory_producer.py scripts/tests/test_book_onboarding_check.py scripts/tests/test_census_independent.py scripts/tests/test_declared_pi_shipping_defect2_regen.py scripts/tests/test_ingest_class.py scripts/tests/test_ingest_simple_filename_kinds.py scripts/tests/test_trait_census.py tools/release/test_resolve_release_notes.py tools/release/test_verify_release_consistency.py` -> `Ran 137 tests ... OK (skipped=1)`. Run local: test-01 and test-02 refused ssh (`Connection refused` on ports 2222 and 2223). No cargo test: no Rust file changed. Slow tier and wide runs are left to the PR check.

## Acceptance
- The card's own command: `cd scripts && python3 -c "import census_independent as CI,os; ids=[i for i,_ in CI._parse_lst_rows(os.path.expanduser('~/workspace/repos/pcgen/data/pathfinder/paizo/campaign_setting/technology_guide/tg_equip.lst'))]; print(len(ids), sum('.COPY=' in i.upper() for i in ids))"` -> `264 24` (was `239 0`), agreeing with the card's independent `awk` -> `264 24`.
- `python3 scripts/book_census.py --output docs/stc/stc-48-paizo-books-first-ten/artifacts/epic_0/book-census.tsv` -> `wrote 186 rows`, exit 0; then `--check --output` the same -> exit 0 (`rows=186 pcc_total=339 ... our_folders=50 mapped_rows=50`).
- **The TSV was already stale at the base**, before any change: `--check` exited 1 at `d9dc391170`. 10 rows differed, all from book cards since E0.2 (the ten books now `mapped` with held counts). Retro correction logged. The regenerated TSV carries both moves.
- Moved by this fix (fresh TSV of the old code vs fresh TSV of the new, columns 6-12, written to scratch and compared with `awk`): 42 cells in 38 of 186 rows, +590 in sum. technology_guide `pcgen_equipment` 215 -> 239 (the card's figure; held 238 = 239 less the one `Scatterlight Suit.FORGET`); occult_adventures `pcgen_spell` 145 -> 514; ultimate_equipment `pcgen_equipment` 1390 -> 1427; animal_archive `pcgen_race` 13 -> 18 (5 `Familiar (...)` copies in `anar_races.lst`); blood_of_the_beast `pcgen_mod_rows` 832 -> 833; the other 37 cells: `git diff 0f9c4cc36c~1 0f9c4cc36c -- docs/stc/stc-48-paizo-books-first-ten/artifacts/epic_0/book-census.tsv`.
- Figures that read the TSV: `content-unit-inventory.md`'s table (the "Done means" targets E5.1 checks). Three cells moved and a dated note under the table names them: technology_guide Equip 215 -> 239, Total 286 -> 310; animal_archive Race 13 -> 18, Total 292 -> 297; blood_of_the_beast `.MOD` rows 832 -> 833. The table's "Held now" column and the size-order command (`$4=="none"`) are the E0.2 snapshot and are left as is: the ten books are mapped now, so that command no longer lists them. That is said in the note.
- Gates that pin census figures: none in `scripts/verify.sh` or `.github/workflows/*.yml` (`grep -n 'census_independent\|book_census\|book_onboarding_check\|card15_reconcile' scripts/verify.sh .github/workflows/*.yml` -> nothing). `python3 scripts/book_onboarding_check.py` on the ten books -> exit 0.

## Audits (§6, on this card's diff against `origin/tranche-48`)
1. Bundle-tag leaks: nothing printed. 2. No-stub: nothing printed. 3. Name guard: `name-terms: stdin 316 lines, 0 hits`, exit 0. 4. PI: no record file changed (`git diff --name-only origin/tranche-48 -- data` -> nothing), so pi-sweep / declared-pi-audit were not run. 5. Wired integration, the four checks: `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`. 6. No PDF added.

## Files
- `scripts/census_independent.py`, `scripts/tests/test_census_independent.py`, `scripts/tests/test_book_census.py`
- `docs/stc/stc-48-paizo-books-first-ten/artifacts/epic_0/book-census.tsv` (by `book_census.py --output`), `docs/stc/stc-48-paizo-books-first-ten/content-unit-inventory.md`
- `docs/stc/stc-48-paizo-books-first-ten/progress.md` (cycle log), this receipt, `docs/retro/events/stc48-found-codex-175.jsonl`

## Does not cover
- The 89 other no-tab lines are still skipped. Some are real objects: bare proficiency names in `*_profs_*.lst` files, a kind the census does not count. They are not in this card's criterion.
- A `.FORGET` is not subtracted from a unit count. The census counts rows, so technology_guide reads 239 against 238 held. Whether E5.1's "held + excluded = PCGen count" treats the forgotten row as an exclusion is left to E5.1. The figure is named here.
- Copy rows are counted by line, not checked for a resolvable source object.
