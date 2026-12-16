# CODEX-166 cycle receipt

Card ID: CODEX-166 (found in E7.2, CODEX-91). Status: complete.
Write scope: `scripts/oracle_harness/pcg_import_parity/{ruled_rows.py,ruled_rows.tsv,test_ruled_rows.py,explained_desktop.tsv}`, `tests/fixtures/pcg_characters/{differences-sheet.tsv,difference-count.txt}`.

## Change
- `ruled_rows.py`: new optional `builds` column in `ruled_rows.tsv` (a regex a row's build must match in full), beside `fields` and `codex`. Empty: every build.
- `ruled_rows.tsv`: 4 rulings of mechanism `load-and-carried-weight-no-engine-row`, one per build (bloodrager, shifter, slayer, unchained_barbarian), `answer 1, decisions.md §7.11`, quoting CRB Gauntlet "Medium and heavy armors (except breastplate) come with gauntlets."; `codex` column = value read now (51.5, 49.5, 50.5, 55.5).
- `ruled_rows.py` run: `explained_desktop.tsv` +4 rows (192 -> 196 ruled rows per the run's own print; only these 4 added, the other 28 `carried.weight` rows of the mechanism untouched).
- The 4 rows left `differences-sheet.tsv` (112 -> 108), `difference-count.txt` 130 -> 126 (`awk 'FNR>1' tests/fixtures/pcg_characters/differences-{sheet,import}.tsv | wc -l` = 108 + 18).

## Tests (TDD)
- Red: new `test_a_builds_pattern_rules_only_the_builds_it_matches` failed before the code (`[a,b,c] != [a,b]`).
- Green: `cd scripts/oracle_harness/pcg_import_parity && python3 -m unittest test_ruled_rows` -> `Ran 13 tests ... OK`.
- `python3 scripts/oracle_harness/pcg_import_parity/ruled_rows.py --check` -> exit 0.
- `scripts/run_tests.sh -- cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- pcg_import_parity_desktop::` -> `29 passed; 0 failed; 7 ignored`.
- `python3 -m unittest scripts/tests/test_check_difference_table.py` -> OK.
- Not run here (left to the PR check, AGENTS.md rule 10): `cargo test -p codex-ingest --test pcg_import_parity` and the slow tier. Not covered by my proof: the sidecar's stale-ruled-row check over the 4 new rows runs in that gate only.

## Acceptance
`LEFT48 R2` (function of `docs/stc/stc-48-intake.md`, `part.awk` and `stc47-table.tsv` of `artifacts/epic_7/`): 17 at the base -> 13 after (the 4 rows). Expected drop 4: met.

## affected_tests.py output
`python3 scripts/affected_tests.py --base origin/tranche-48` printed (before commit): 4 changed files, 5 test files picked; run now: desktop `pcg_import_parity_desktop::`, `cargo test -p codex-ingest --lib -- pcgen_import::sheet_rule::`, `--test pcg_import_parity`, the two python tests; 8 slow tests left to the PR check.

Wired-integration audit: no production code path changed; the script is a ledger writer, its new column is read by `ruled_mechanisms` and used in `ledger_rows`.
