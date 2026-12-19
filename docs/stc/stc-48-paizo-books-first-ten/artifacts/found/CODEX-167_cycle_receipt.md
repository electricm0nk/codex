# CODEX-167 cycle receipt

**Card ID:** CODEX-167
**Status:** complete

Card: re-pin the five catalog golden digests after E7.2's gap-table regeneration.

## Cause check
- `git merge-base --is-ancestor 137cb49fcb b2745f217f` -> true: the last pin of `golden_digests.txt` (137cb49fcb) is older than E7.2 (b2745f217f).
- `git show --stat b2745f217f -- data/rules_tables/equipment_gap_tables` -> exactly the four tables ADVANCED_CLASS_GUIDE, ADVANCED_RACE_GUIDE, INNER_SEA_GODS, MYTHIC_ADVENTURES; the fifth id is `lookup:equipment_gap_rows`, which reads them.

## Files changed
- `src/rules_core/rules_catalog/golden_digests.txt` (5 lines: 111, 112, 126, 127, 429; digests as printed by the failing test).

## Tests
- `python3 scripts/affected_tests.py --base origin/tranche-48` before the edit: "run now: nothing (no test or stage names a changed file)"; the card names the test, so that test ran.
- Before: `scripts/run_tests.sh -- cargo test --locked --lib rules_core::rules_catalog::golden_tests::every_catalog_table_view_and_lookup_matches_its_golden_digest` -> 0 passed; 1 failed (the same five ids).
- After: `scripts/run_tests.sh -- cargo test --locked --lib rules_core::rules_catalog::golden_tests` -> 1 passed; 0 failed (denominator: 1 test matched; 3530 filtered out).
- Attempt 2 re-run at head 2e7726c9fb (origin/tranche-48, local run, own tree, CARGO_TARGET_DIR=$HOME/cargo-target/stc48-found-CODEX-167): `scripts/run_tests.sh -- cargo test --locked --lib rules_core::rules_catalog::golden_tests` -> 1 passed; 0 failed; 3530 filtered out. The picker found no test for the changed data file, so the module run is the proof; the full lib run stands as the PR-check run (pr-tests.yml) on the merge head.

## Build scope
`2e7726c9fb` (digest edit, one commit, 3 files: golden_digests.txt, this receipt, progress.md). Test run above at the same head.

## Audits (section 6, on `git diff 2e7726c9fb^..2e7726c9fb`; the diff against develop holds the whole tranche, not this card)
1. Bundle-tag leaks: prints nothing (grep rc=1).
2. No-stub: prints nothing (grep -i, rc=1).
3. Name guard: `name-terms: stdin 63 lines, 0 hits`, rc=0.
4. PI sweep: not run; the diff changes no record, only 5 digest lines.
5. Wired integration, four checks: OK_NO_TOKENS, OK_NO_NOOP_HANDLERS, OK_NO_MOCK_LEAKS, OK_NO_WOULD_STRINGS.
6. E6 foreign PDF: not an E6 card.

## YouTrack
CODEX-167 state Done; 1 comment (closing comment 7-2186), read back via `GET /api/issues/CODEX-167?fields=customFields(name,value(name)),comments(text)`.

## Found cards
None.

## Does not cover
The full lib run and the slow tier (left to the PR check); a digest pinned to a wrong table (the test pins what the current tables print, it does not check the tables are right); audit 4 (no record changed).
