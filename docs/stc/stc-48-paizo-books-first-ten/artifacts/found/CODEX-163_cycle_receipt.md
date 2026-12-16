# CODEX-163 cycle receipt

Card ID: CODEX-163 (found in E7.2, CODEX-91). Status: complete.
YouTrack: CODEX-163 State Done (read back by REST); comments: 2 (start, closing); tag `todd-review` with the decision block at the top of the description.
Found cards: none.
Base: `origin/tranche-48` `8ad1c58ca1`. Landed commit: see `git log --grep 'found CODEX-163' origin/tranche-48`.
Write scope: `crates/codex-ingest/src/pcg_import/map.rs` (the importer, the card's fix site), its test `crates/codex-ingest/tests/pcg_import_custom.rs` and fixture `crates/codex-ingest/tests/fixtures/pcg_custom.pcg`, the mapping row in `docs/architecture/pcg-import.md`, `scripts/oracle_harness/pcg_import_parity/{ruled_rows.tsv,explained.tsv}`, `tests/fixtures/pcg_characters/{differences-import.tsv,differences-sheet.tsv,difference-count.txt}`.

## The 3 R2 rows and what closed each

| Row | Cause | Disposition |
|---|---|---|
| `pf_Rogue gear.2_amulet_armor_natural_of@equipped.weight 0 0.02` (import) | the importer took a plain line's `WT:0.02` as an override of a record that states 0 | fixed in the importer |
| `pf_Rogue carried.weight 36.89 36.91` (sheet) | the same 0.02 lb in the load | fixed by the same change |
| `pf_Paladin gear.gauntlet@notcarried.weight absent 0` (import) | the two `Gauntlet (Part of Armor Suit)` lines and the plain `Gauntlet` line are in no equipment set; STC-47 ruling Q-E1.7-6 (`docs/stc/stc-47-pcgen-import/decisions.md` line 73, §2.8): "Items in no equipment set are kept as Not Carried". The count row of the same lines is ruled by it already (`explained.tsv`: `pf_Paladin gear.gauntlet@notcarried absent 3 ruled Q-E1.7-6`) | ruled under Q-E1.7-6 (ruled_rows.tsv row, `builds` = `pf_Paladin`); `todd-review` on the card, because the card text asked for an importer fix and that would overturn the ruling |

## Change
- PCGen reads no `WT` back from a `.pcg` line: `PCGVer2Parser.java` (pinned oracle, `code/src/java/pcgen/io/PCGVer2Parser.java` lines 4878-4882: the `TAG_WT` branch only logs "TODO We need to implement this."). It weighs the record and the line's eqmods.
- `map.rs` `customised()`: a line's `WT` becomes `weight_override_lbs` only when it differs from the record's weight **and** the line is customised (`CUSTOMIZATION`) or the record states no weight. A plain line whose record states a weight is that record.
- First cut (dropped every plain-line WT) was wrong: `pcg_import_parity` measured 32 import differences against 14 (log of that run, `a difference the committed list does not hold: pf_Cleric gear.holy_silver_symbol@equipped.weight 1 0`, and 17 more pf_Rogue rows): a plain line's WT fills records the corpus states no weight for. Retro `rework` logged.
- `CUSTOM_PROPERTIES` row `WT (line)` and its copy in `docs/architecture/pcg-import.md` line 243 say the new rule.

## Tests (TDD)
- Red: fixture `pcg_custom.pcg` plain Longsword `WT:4.0` -> `WT:4.02` (record 4 lb). `scripts/run_tests.sh -- cargo test -p codex-ingest --test pcg_import_custom` (guest test-01, at `8ad1c58ca1` plus the tree) -> `custom_size_cost_weight_overrides ... FAILED`, `left: (None, None, Some(4.02)) right: (None, None, None)`; `test result: FAILED. 6 passed; 1 failed`.
- Green, after the change: `scripts/run_tests.sh -- cargo test -p codex-ingest --test pcg_import_parity --test pcg_import_custom` (test-01) -> `test result: ok. 7 passed; 0 failed` and `test result: ok. 21 passed; 0 failed` (the parity gate: 62 of 62 builds compared, the committed count 119 met).
- Before the fix, the same gate with the list edits and the base `map.rs` (test-01): `a difference the committed list does not hold: pf_Rogue gear.2_amulet_armor_natural_of@equipped.weight 0 0.02`, `120 differences, above the committed 119`: the gauntlet row is covered by the new ruled row, the amulet row is the importer.
- Picked tests (below), test-02, rc 0: `-p codex-ingest --lib -- oracle_validation::race_trait_formula_bar_check:: pcg_import::fixtures_tests:: pcg_import::map::` -> `37 passed; 0 failed`; integration targets `equipment_sets_pcg_population` 1, `pcg_import_monster_race` 5, `pcg_import_notes` 7, `pcg_import_operator_file` 1, `pcg_import_sf` 7, `pcg_import_stacks` 9, `pcg_import_unmapped` 6, `racial_trait_description_display_values` 5, all `0 failed`; `-p codex --lib -- rules_core::equipment_types:: support::paths::` -> `11 passed; 0 failed`; `python3 -m unittest scripts/tests/test_pcgen_residue_gate.py` -> `Ran 53 tests ... OK`.
- Desktop, the picked modules: `scripts/run_tests.sh -- cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- added_book_records_reach_the_player:: character_hub:: import_writes_equipment_sets:: pcg_sample_dir_import:: pcg_import_parity_desktop::` (test-01) -> `test result: FAILED. 619 passed; 1 failed; 92 ignored`. The one failure, attributed: `character_hub::tests::every_offered_monster_race_agrees_with_its_converted_record` (`4 of 1095`: skunk, platypus, walrus rows matched to Animal Archive race records). It reads race rows only; this card changed no race code or data. It is open found card CODEX-152 (from E1.6), already known before this card.
- Desktop sheet gate for the build of the sheet row: `scripts/run_tests.sh -- cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- character_hub::pcg_import_parity_desktop::pcg_import_parity_desktop_pf_rogue --ignored --exact` (test-01) -> `test result: ok. 1 passed; 0 failed`. It fails on a listed row no longer measured and on a measured row not listed, so `pf_Rogue carried.weight` is gone from the sheet. One slow test, run because it alone proves the sheet row.
- `python3 scripts/oracle_harness/pcg_import_parity/ruled_rows.py --check` -> exit 0 (`explained_desktop.tsv: 196 ruled rows`, `explained.tsv: 50 ruled rows`).

## Acceptance (row counts)
`E=docs/stc/stc-48-paizo-books-first-ten/artifacts/epic_7; D0=$E/stc47-table.tsv`, LEFT48 of `epic-breakdown.md` line 353 with the fixture folder as `$2`:
- `LEFT48 R2` on the base lists (`git show HEAD:tests/fixtures/pcg_characters/<f>`, base `8ad1c58ca1`) -> `9`; on the card's lists -> `6`. Drop 3 = the card's 3 rows. Denominator: `awk -v P=R2 -f $E/part.awk $D0 | awk 'END{print NR}'` -> `140`.
- `awk 'FNR>1' tests/fixtures/pcg_characters/differences-{sheet,import}.tsv | wc -l` -> `119` (was 122); `cat tests/fixtures/pcg_characters/difference-count.txt` -> `119`.
- The card's check `awk -F'\t' '$1 ~ /pf_Rogue|pf_Paladin/ && $2 ~ /weight/' tests/fixtures/pcg_characters/differences-*.tsv` -> prints nothing (it printed the 3 rows at the base).

## affected_tests.py output
`python3 scripts/affected_tests.py --base origin/tranche-48` (before the ledger and list edits; those are data files the gates above read):
```
3 changed files; 20 test files picked
run now:
  rust unit tests:
    cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- added_book_records_reach_the_player:: character_hub:: import_writes_equipment_sets:: pcg_sample_dir_import::
    cargo test -p codex --lib -- rules_core::equipment_types:: support::paths::
    cargo test -p codex-ingest --lib -- oracle_validation::race_trait_formula_bar_check:: pcg_import::fixtures_tests:: pcg_import::map::
  rust integration test targets:
    cargo test -p codex-ingest --test equipment_sets_pcg_population --test pcg_import_custom --test pcg_import_monster_race --test pcg_import_notes --test pcg_import_operator_file --test pcg_import_parity --test pcg_import_sf --test pcg_import_stacks --test pcg_import_unmapped --test racial_trait_description_display_values
  python script tests:
    python3 -m unittest scripts/tests/test_pcgen_residue_gate.py
left to the PR check (slow tier, never per batch; 94; names in --json):
  desktop unittests src/main.rs [codex_desktop]: 92 tests
  verify.sh stage clippy
  verify.sh stage ingest-full
```
All "run now" commands ran (above); `pcg_import_parity_desktop::` sits under `character_hub::` and ran with it. Not run here (PR check, AGENTS.md rule 10): the 92 slow desktop tests, `verify.sh --only clippy`, `--only ingest-full`.

## Audits (workflow-instruction §6, on the card diff)
1. Bundle-tag leaks: printed nothing (grep rc 1).
2. No-stub: printed nothing (grep rc 1).
3. Name guard: `name-terms: stdin 122 lines, 0 hits`, rc 0.
4. PI: no record added; not applicable.
5. Four-check: `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
6. PDF: none added.

## Does not cover
(a) `COST` on a plain line keeps today's rule (an override when it differs from the record); PCGen ignores it too (`TAG_COST` branch, same file, lines 4873-4877), but no row of the lists measures cost, so the change was not made blind. (b) A plain line whose record states a weight that is itself wrong now reads the record; the gates found none among the 7 samples and 55 committed characters, a `.pcg` outside them is not checked. (c) The gauntlet row is ruled, not fixed: the importer still keeps lines in no set, per Q-E1.7-6. (d) The slow desktop tests and clippy run only in the PR check.
