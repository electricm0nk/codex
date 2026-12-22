---
title: STC-48 — acceptance and verification
artifact_type: acceptance-and-verification
bundle_id: STC-48
date: 2026-12-09
---

# STC-48 — acceptance and verification

## 1. Definition of Done rows (`scope-draft.md §4`) and their commands

| Row | Command | Expected |
|---|---|---|
| 1 | `python3 scripts/book_census.py --check` | exit 0; per book and kind, held + excluded = `pcgen` |
| 2 | `for b in <the 10 ids>; do python3 scripts/book_onboarding_check.py $b; done` | every exit 0 |
| 3 | `bash scripts/verify.sh --only pi-sweep`; `--only declared-pi-audit`; `ls data/corpus/<id>/LICENSE.json`; `grep -c '<id>' docs/governance/license-matrix.md` | pass; 10 files; at least 1 row each |
| 4 | the reach tests named in each receipt, via `scripts/run_tests.sh` | pass |
| 5 | `scripts/verify.sh` (full, no `--quick`) via `scripts/run_tests.sh`; `echo $?` on the next line | `0` |
| 6 | read `artifacts/epic_2/` report; `search_issues` `Found in E2.1` | report exists; every raised card `Done` |
| 7 | `artifacts/epic_3/license-sort.md` row count against the two `ls` counts of E3.1 | equal |
| 8 | the grep of E4.1; the grep of E4.2 | prints nothing; or an operator ruling is in `progress.md` |
| 9 | the four checks of `no-stub-mvp-doctrine.md` "Per-cycle audit" on `git diff origin/develop...` | clean |
| 10 | YouTrack: `subtask of: CODEX-1 State: -Done`; `tag: STC-48-intake State: -Done`; `project: CODEX tag: needs-todd #Unresolved` | all three empty |
| 11 | E5 receipts; `gh pr view`; the `develop` pipeline run | merged; green |
| 13 | `bash scripts/verify.sh --only packs-full`; `--only desktop`; the fill test and the 8 refusal tests named in the E6.3 and E6.4 receipts, via `scripts/run_tests.sh`; `git diff --name-only --diff-filter=A origin/develop... \| grep -i '\.pdf$'` | pass; pass; pass; only the forms a repo script builds |
| 13 (E6.6–E6.8) | the `grep -cE` line of E6.6 on `crates/codex-pack/tests/links.rs`; the 10 refusal tests and the passing map test of E6.6 and the widget, group and number tests of E6.7, via `scripts/run_tests.sh` (`cargo test -p codex-pack`; `cd apps/desktop/src-tauri && cargo test --locked packs::`); `python3 -m unittest scripts.tests.test_pack_example scripts.tests.test_pack_sheet_layout scripts.tests.test_pack_schema_examples`; `grep -n 'RULES_VERSION: (u64, u64) = (1, 1)' crates/codex-pack/src/lib.rs` | `10`; pass; OK; one line |
| 14 | E7, with `E`, `D0`, `LEFT48` of `epic-breakdown.md §5`: `for n in 1 2 3 4 5 6 7; do test "$(LEFT48 R$n)" = 0 && echo R${n}_OK; done`; `python3 -I scripts/oracle_harness/pcg_import_parity/ruled_rows.py --check`; the citation awk of `epic-breakdown.md §5`; `awk -F'\t' 'NR>1 && $5==""' $E/d51-names.tsv \| awk 'END{print NR}'`; the acceptance lines of E7.9–E7.11 in their receipts | `R1_OK` … `R7_OK`; exit 0; `0`; `0`; each holds |

## 2. Rules for every figure
Each figure carries its command and its denominator. A figure not yet derived is marked "estimated". Two implementations for any figure that moves a baseline (`awk` and one other).

## 3. Gate set per book card (B7)
`bash scripts/verify.sh --only <stage>` for: `sheet-rules-check`, `corpus-sweep`, `pi-sweep`, `declared-pi-audit`, `token-coverage`, `corpus-bundle`, `supersession-gate`, `pcgen-residue-gate`, `corpus-trap-audit`, `test-inventory`, `doc-links`, `name-terms`. Then `cargo run --locked -p codex --bin rules_tables_package -- --check`. Confirm each stage name with `bash scripts/verify.sh --list` first; a name that is absent is a `correction`, not a skip. The full run is E2.2.

## 4. What the proof does not cover
- The census counts files, not records, and not traits, deities, domains, templates or companions.
- `corpus-sweep` checks shipped data against the oracle; it does not check a book's printed text.
- The checker is a floor.
- A passing gate says nothing about a record that is in the oracle but in no inventory unit. E2.1 samples for this.
- **E7:** `$D0` is frozen at STC-47's `3dc9117b4c`, so `LEFT48` does not see a new row a packet adds in another packet's
  mechanism; E2.2's full run and its fate join against `$D0` catch it. The comparison covers the committed characters only.
- **E6:** the fill is proved on a small form the test builds and on the example pack. It is **not** proved on the real
  Pack A form: that file may not enter this repo, and its field map and field sources are pack-repo work. The 8 checker
  rules do not prove the form is harmless in every PDF reader; E6.3's receipt lists what it did not look at.
- **E6.6–E6.8:** one widget, check boxes and groups are proved on forms the tests build and on the example form, read
  back with `lopdf`; no viewer is run. Not proved on the real Pack A form (272 widgets, 203 check boxes). Marks at page
  positions with no field are not built (CODEX-135).
