# CODEX-162 cycle receipt

Card ID: CODEX-162 (found in E7.3, CODEX-92). Status: complete.
YouTrack: CODEX-162 State Done (read back by REST); comments: 2 (start, closing). No tag: the ruled row uses the operator's answer 1 (STC-47 `decisions.md` §7.11, reach per D-41), a ruling already made, so no new decision.
Found cards: none.
Base: `origin/tranche-48` `06ff927333`. Code commit `630f77aa9c` (before the rebase; see `git log --grep 'found CODEX-162'` on tranche-48).
Write scope: `src/rules_core/pilot_compute/sf_companion.rs` (the drone's totals, the fix site, and its unit tests), `scripts/oracle_harness/pcg_import_parity/ruled_rows.tsv` (one mechanism row) and the ledger it writes (`explained.tsv`), `tests/fixtures/pcg_characters/differences-import.tsv`, `tests/fixtures/pcg_characters/difference-count.txt`, this receipt, one `progress.md` cycle-log line.

## The row and what closed it

Row `sf_mechanic_drone resolve 1 0` (`differences-import.tsv`, R3).

- The rule: SF CRB p.76, Upgraded Power Core (Drone Special Ability, drone level 10): "Your drone gains a pool of Resolve Points equal to 1 per 2 levels it has (minimum 1)". The corpus record is `data/starfinder-1e/sheet_rules/core/ability/upgraded_power_core.json`; PCGen's record (`scr_abilities.lst:1408`, pinned oracle `7f818006e3`) states it in `DESC` only, no `BONUS`, so the converted rule had no `Resolve` row and the drone totalled 0.
- This drone is level 10 (ruled rows `sf_mechanic_drone level 1 10`, `class_feature.upgradedpowercore absent held`, answer 1 §7.11), so it holds Upgraded Power Core and has 5 Resolve Points.
- **Engine term:** `sf_companion::totals` adds `resolve_terms`: when the follower holds a rule whose slug is `upgraded_power_core`, a term `(level / 2).max(1)` sourced to the held rule id. Codex now prints 5.
- PCGen prints 1: its export reads the drone file alone (level 1, `LOADCOMPANIONS:N`) and prints its general `resolve` variable. By the rule a level-1 drone has no Resolve at all, and this level-10 drone has 5, so PCGen departs from the rule: the row `sf_mechanic_drone resolve 1 5` is ruled under answer 1 §7.11, quoting the rule (STC-47 `decisions.md` D-41: "Each such ledger row cites the rule text (book and rule) beside answer 1"). It was written by the generator: mechanism row `drone-values-not-on-the-import`, fields `resolve`, codex `5` in `ruled_rows.tsv`, then `python3 scripts/oracle_harness/pcg_import_parity/ruled_rows.py` (STC-47 table row 385 `sf_mechanic_drone resolve 1 absent drone-values-not-on-the-import import`).

## Tests (TDD)
- Red: `a_10th_level_drone_with_upgraded_power_core_has_half_its_level_in_resolve` (mechanic 10's drone holds Upgraded Power Core, resolve 5) and a level-1 assertion `resolve.total == 0` in `a_hover_drone_at_1st_level_totals_its_srd_values`. `scripts/run_tests.sh -- cargo test --lib sf_companion` (local tree) -> `left: 0 right: 5`, `test result: FAILED. 2 passed; 1 failed` (fails for the intended reason: the drone holds the ability, the total has no term).
- Green, at commit `630f77aa9c`, guest test-01, one command, exit 0:
  `scripts/run_tests.sh -- bash -c 'cargo test -p codex-ingest --test pcg_import_parity && cargo test -p codex --lib -- rules_core::pilot_compute::sf_companion:: && cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- pcg_import_parity_desktop:: sf_drone_print::'`
  -> `test result: ok. 21 passed; 0 failed` (import parity gate, incl. `pcg_import_parity_every_difference_is_listed_and_the_count_only_goes_down`), `test result: ok. 3 passed; 0 failed` (sf_companion), `test result: ok. 32 passed; 0 failed; 7 ignored` (desktop; `pcg_import_parity_desktop_the_lists_hold_the_committed_number_and_name_known_builds ... ok` checks 118 = both lists; the 7 ignored are the slow desktop parity builds, left to the PR check).
- `python3 scripts/oracle_harness/pcg_import_parity/ruled_rows.py --check` -> exit 0 (`explained_desktop.tsv: 196 ruled rows`, `explained.tsv: 51 ruled rows`; was 50).
- `cd scripts/oracle_harness/pcg_import_parity && python3 -m unittest test_ruled_rows` -> `Ran 13 tests ... OK`; `python3 -m unittest scripts/tests/test_check_difference_table.py` -> 7 OK. (Run from the repo root, `test_ruled_rows.py` cannot import `ruled_rows`: an import-path quirk of the picker's printed command, not a failure of the test.)

## Acceptance (row counts)
`E=docs/stc/stc-48-paizo-books-first-ten/artifacts/epic_7; D0=$E/stc47-table.tsv`, LEFT48 of `epic-breakdown.md` line 351:
- `LEFT48 R3` on the base lists (`git show origin/tranche-48:...`) -> `5`; on the card's lists -> `4`. Drop 1 = the card's row. Denominator `awk -v P=R3 -f $E/part.awk $D0 | awk 'END{print NR}'` -> `84`.
- `awk 'FNR>1' tests/fixtures/pcg_characters/differences-{sheet,import}.tsv | wc -l` -> `118` (was 119); `cat tests/fixtures/pcg_characters/difference-count.txt` -> `118`.
- Card criterion: `awk -F'\t' '$1=="sf_mechanic_drone" && $2=="resolve"' tests/fixtures/pcg_characters/differences-*.tsv | wc -l` -> `0` (1 at the base).

## affected_tests.py output
`python3 scripts/affected_tests.py --base origin/tranche-48` -> `4 changed files; 407 test files picked` (full output kept in the session scratchpad; summary):
```
why (rule per changed file):
  scripts/oracle_harness/pcg_import_parity/explained.tsv: rule 3 data: named by 6 tests, 0 stages
  src/rules_core/pilot_compute/sf_companion.rs: rule 2 rust source: lib codex of codex, module rules_core::pilot_compute::sf_companion
  tests/fixtures/pcg_characters/difference-count.txt: rule 3 data: named by 9 tests, 0 stages
  tests/fixtures/pcg_characters/differences-import.tsv: rule 3 data: named by 9 tests, 0 stages
left to the PR check (slow tier): 245 tests
```
The 407 are a name search: the three fixture files sit in folders many tests name. What reads the changes: `sf_companion::totals` has two callers, its own unit tests and `crates/codex-ingest/tests/pcg_import_parity.rs` (`grep -rn sf_companion --include=*.rs src apps crates`; `apps/desktop/src-tauri/src/sf_drone_print.rs` uses `follower_held`/`follower_seeds`, not `totals`, and ran anyway); the lists and count are read by the import gate and the desktop count test; the ledger by the import gate and `ruled_rows.py`. All of those ran (above). The rest of the picked set and the slow tier are left to the PR check (AGENTS.md rule 10).

## Audits (workflow-instruction §6, on the card diff `origin/tranche-48...HEAD`)
1. Bundle-tag leaks: printed nothing.
2. No-stub (and case-insensitive): printed nothing.
3. Name guard: `name-terms: stdin 114 lines, 0 hits`, exit 0.
4. PI: `scripts/verify.sh --local --only pi-sweep --only declared-pi-audit` -> `passed: 2`, `RESULT: PASS`. No new record.
5. Wired integration (four checks): `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
6. Not an E6 card.

## Build scope
Root `codex` lib tests (filtered), `codex-ingest` test target `pcg_import_parity`, desktop `codex-desktop` bin tests (filtered), all at `630f77aa9c` on test-01. No full workspace run (PR check).

## Does not cover
- A drone's Resolve on the printed drone sheet: `sf_drone_print` does not print a Resolve line (it did not before); this fix is the engine total the import gate reads.
- Resolve from a drone feat (Extra Resolve as a drone feat) is the existing held `Resolve` row fold; no build here picks it.
- The match is by the rule slug `upgraded_power_core`; a later book that prints the same ability under another slug would not be read.
- Levels other than 1 and 10 are not tested (the formula is one line: `(level / 2).max(1)`).
