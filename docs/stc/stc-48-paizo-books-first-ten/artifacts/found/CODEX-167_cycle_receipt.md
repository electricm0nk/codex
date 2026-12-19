# CODEX-167 cycle receipt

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
- Not covered: the full lib run, left to the PR check (AGENTS.md rule 10).
