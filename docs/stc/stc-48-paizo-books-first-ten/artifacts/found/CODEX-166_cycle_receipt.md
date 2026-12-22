# CODEX-166 cycle receipt

Card ID: CODEX-166 (found in E7.2, CODEX-91). Status: complete.
YouTrack: CODEX-166 State Done (read back by REST, attempt 2); comments: 2 (closing comment 7-1803 at attempt 1, evidence comment at attempt 2).
Found cards: none made by this card. CODEX-166 itself is the found card of E7.2; it is on the board (sprint 233-3) and in progress.md DISCOVERED (`grep -n 'CODEX-166' docs/stc/stc-48-paizo-books-first-ten/progress.md`: lines 114, 116, 157).
Landed commit: d2a4e44126 (code, data, receipt; `git branch -r --contains d2a4e44126` -> origin/tranche-48). c058d85d1f is only the progress.md log line. Evidence below ran at origin/tranche-48 head c058d85d1f (attempt 2 re-run; code files identical to d2a4e44126).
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

## Attempt 2: evidence the checker asked for (all run in a tree at c058d85d1f)

Row counts. `E=docs/stc/stc-48-paizo-books-first-ten/artifacts/epic_7; D0=$E/stc47-table.tsv`, then the epic-breakdown LEFT48 function (line 353) with the fixture dir as an argument:
`LEFT48(){ awk -F'\t' 'NR==FNR{k[$1"\t"$2]=1;next} FNR>1&&(($1"\t"$2) in k)' <(awk -v P=$1 -f $E/part.awk $D0) $2/differences-sheet.tsv $2/differences-import.tsv | awk 'END{print NR}'; }`
- `LEFT48 R2 tests/fixtures/pcg_characters` (HEAD) printed `13`; the same on the files of `d2a4e44126^` (via `git show d2a4e44126^:tests/fixtures/pcg_characters/<f>`) printed `17`. Denominator: R2 rows of the frozen STC-47 table = `awk -v P=R2 -f $E/part.awk $D0 | awk 'END{print NR}'` (140 per epic-breakdown, not re-derived here). Drop 4 = the 4 rulings.
- `awk 'FNR>1' tests/fixtures/pcg_characters/differences-{sheet,import}.tsv | wc -l` printed `126` at HEAD, `130` at `d2a4e44126^`; `cat difference-count.txt` printed `126` / `130`. (The 126 = 108 sheet + 18 import: `awk 'FNR>1' ...differences-sheet.tsv | wc -l` is the 108 part.)

Tests at c058d85d1f:
- `cd scripts/oracle_harness/pcg_import_parity && python3 -m unittest test_ruled_rows` -> `Ran 13 tests ... OK`.
- `python3 scripts/oracle_harness/pcg_import_parity/ruled_rows.py --check` -> exit 0 (`explained_desktop.tsv: 196 ruled rows`, `explained.tsv: 48 ruled rows`).
- `python3 -m unittest scripts/tests/test_check_difference_table.py scripts/tests/test_oracle_harness.py` -> `Ran 23 tests ... OK`.
- `scripts/run_tests.sh -- cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- pcg_import_parity_desktop::` -> `test result: ok. 29 passed; 0 failed; 7 ignored; 0 measured; 1693 filtered out`.
- `python3 scripts/affected_tests.py --base d2a4e44126^` (the card's own diff; the `--base origin/tranche-48` form prints "0 changed files" now the card is landed): 8 changed files, 12 test files picked; run now = the desktop `pcg_import_parity_desktop::` set, `-p codex --lib -- saved_character::equipment_sets::`, `-p codex-ingest --lib -- pcg_import::fixtures_tests:: pcgen_import::sheet_rule::`, `-p codex-ingest --test pcg_import_parity`, the three python test files; slow tests (10) left to the PR check.
- Not run here: `cargo test -p codex-ingest --test pcg_import_parity` and the slow tier (PR check, AGENTS.md rule 10).

Audits (workflow-instruction section 6), on the card commit (`git diff d2a4e44126^..d2a4e44126`) and on the wide diff against origin/develop:
1. Bundle-tag leaks (`git diff <range> -- . ':!docs/stc' | grep -nE '^\+.*\b(sd[0-9]+_|SD[0-9]+_|Sd[0-9]+|t_[0-9a-f]{8,})\b'`): printed nothing, both ranges (grep rc=1).
2. No-stub (`git diff <range> -- crates src apps scripts | grep -niE '^\+.*\b(STUB|MOCK|placeholder|not yet implemented|todo|fixme|hack)\b'`): printed nothing, both ranges.
3. Name guard (`git diff <range> | python3 scripts/name_term_guard.py --scan-stdin`): card range `stdin 166 lines, 0 hits`, rc=0; origin/develop... range `stdin 438826 lines, 0 hits`, rc=0.
5. Four-check wired-integration audit on the card range: `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`. The card changed no `apps/desktop` or `src` file, so the four checks have nothing to match.
4 (PI) and 6 (PDF): not applicable, no record or PDF added.

Does not cover: (a) the sidecar stale-ruled-row check over the 4 new rows runs only in `cargo test -p codex-ingest --test pcg_import_parity` (PR check); (b) the `builds` regex is tested on a synthetic three-build case and on the 4 real rows, not on builds whose names contain regex metacharacters (full-match, unescaped); (c) the 28 other `carried.weight` rows of the mechanism are not ruled by this card and stay as they were; (d) the 13 R2 rows still left belong to other cards (CODEX-145, 163, 147, 164 per progress.md line 114).
