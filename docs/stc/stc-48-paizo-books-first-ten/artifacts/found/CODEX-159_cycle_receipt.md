# CODEX-159 cycle receipt

Card ID: CODEX-159
Status: complete
YouTrack: Done after the final comment (state read back).
Found cards: none.

## Change
`scripts/book_onboarding_check.py` gained three registration places, all in `src/rules_core/rules_catalog/control_tests.rs` (the `REPLACED` list): `catalog_replaced_spell_list` (applies to a book with spells; needs `<book>/spell_list/SPELL_LIST`), `catalog_replaced_equipment_gap` (`equipment_gap_tables/<BOOK>_GAP_ROWS`), `catalog_replaced_feat_gap` (`feat_gap_tables/<BOOK>_FEAT_GAP_ROWS`). `{BOOK}` in an anchor is the upper-cased book id.

## Test first
Added `test_the_catalog_replacement_list_is_a_place_per_table_kind` and the three LINE_TEXT rows in `scripts/tests/test_book_onboarding_check.py`.
Red before the change: `python3 -m unittest scripts.tests.test_book_onboarding_check` -> `Ran 11 tests ... FAILED (failures=1)`.
Green after: same command -> `Ran 11 tests ... OK`. The existing tests (a book in every place exits 0; a book in no place faults on every applicable place; a real-tree anchor test) now cover the three places too.

## Real tree
`holds()` on the real tree: `blood_of_the_beast` True for all three places (its lines are in control_tests.rs at 430, 476, 538: `grep -n 'blood_of_the_beast\|BLOOD_OF_THE_BEAST' src/rules_core/rules_catalog/control_tests.rs`); `nosuchbook` False for all three.

## Picker (`python3 scripts/affected_tests.py --base origin/tranche-48`)
2 changed files; 1 test file picked; run now: `python3 -m unittest scripts/tests/test_book_onboarding_check.py` (run, green). No slow tests listed.

## Audits (diff against origin/develop)
1. Bundle-tag leak grep: prints nothing. 2. No-stub grep over scripts: prints nothing. 3. `name_term_guard.py --scan-stdin`: 0 hits, exit 0. 4. PI sweeps and 5. wired-integration: not run; no record, data or shipping code changed (checker script and its test only).

## Does not cover
Only these three table kinds; any other table a new book adds to `REPLACED` (acg-style tables) is not checked. The checker was not run against a live oracle (PCGEN_CORPUS_ROOT not used); the proof is the hermetic tests plus `holds()` on the real file. Build scope: Python unit tests only, no cargo, at the card branch on origin/tranche-48 81f7b06cdc.
