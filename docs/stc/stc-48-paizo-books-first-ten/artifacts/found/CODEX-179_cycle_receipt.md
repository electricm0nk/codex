# CODEX-179 cycle receipt

Card ID: CODEX-179 (found in E7.3, CODEX-92). Status: complete.
YouTrack: CODEX-179 State Done (read back after the write); comments: 3 (start, step, done). No tag: nothing was decided without the operator.
Found cards: none.
Commits on `stc48/found-CODEX-179` (rebased onto origin/tranche-48 at landing; `git log --grep 'found CODEX-179'`): the code commit (`14fe00a0e3` before the rebase) and this receipt. Base: origin/tranche-48 `0fb3b35840`.

## Criterion
"Add an engine pick to hold a PF feat's spell or power list target (psion Expanded Knowledge, APPLIEDTO)." The row is `psion	feat.expandedknowledge.adapt_body	held	absent` of `tests/fixtures/pcg_characters/differences-import.tsv`; `tests/fixtures/pcg_characters/psion/psion.pcg:48` holds `KEY:Expanded Knowledge|APPLIEDTO:Adapt Body`.
Row count: `awk -F'\t' '$1=="psion" && $2=="feat.expandedknowledge.adapt_body"' tests/fixtures/pcg_characters/differences-import.tsv tests/fixtures/pcg_characters/differences-sheet.tsv | awk 'END{print NR}'` gives 1 on the base (`git show origin/tranche-48:<file>`) and 0 after. `LEFT48 R3` (the intake's command, `docs/stc/stc-48-intake.md` item 4, run with `E=docs/stc/stc-48-paizo-books-first-ten/artifacts/epic_7`) now prints 1 row, `sf_mechanic credits.spent`, another card's.

## Cause
The PF engine holds a feat's target only through `CHOOSER_FEAT_CONTRACTS` (`src/rules_core/feat_effects.rs`). Expanded Knowledge had no contract, so the importer (`pcg_import/map.rs` `read_feat`) kept the feat, dropped `APPLIEDTO` with the warning "its target ... has no place to go", and the gate read the target as `absent`.

## Fix (lead grant 2026-12-17; files)
- `src/rules_core/feat_effects.rs`: a new target kind `ChooserTargetKind::Power` (`power:<name>`), and a contract for Expanded Knowledge (choice set `choice:expanded_knowledge_target`). The sheet prints the pick on the feat line (`Expanded Knowledge (Adapt Body)`), as it does for Rapid Reload; the engine computes nothing from it. New test `chooser_feat_contract_tests::expanded_knowledge_holds_its_chosen_power`.
- The importer needed no code change: `read_feat`'s contract path saves each `APPLIEDTO` as `choice:expanded_knowledge_target -> power:Adapt Body`. The app's save path (`pf1_adapter::resolve_feat_target_choice`) and the parity gate's `codex_view` (`chosen_feat_targets`) are generic over contracts too. New test `crates/codex-ingest/src/pcg_import/fixtures_tests.rs` `pcg_import_fixtures_expanded_knowledge_saves_its_power` (the psion file saves the power and warns nothing about the feat).
- The app's picker (no dead affordance): `feat_catalog` already marks a feat with a contract (`chooser_target_kind: "Power"`), so adding Expanded Knowledge opens the second picker step. `apps/desktop/src/characterHub/featTargetOptions.ts`: `powerTargetOptions` (the spell catalog's `UP` rows, each with its discipline) and the title `— choose a power`; `apps/desktop/src/characterHub/CharacterSheet.tsx` `loadFeatTargets` lists them through `listSpells`. New test file `apps/desktop/src/characterHub/featTargetOptions.test.ts`, with its row in `docs/testing/test-inventory.tsv` (rendered `.md`; `python3 scripts/test_inventory.py check` -> `ok: 1444 units = 1444 inventory rows`).
- `tests/fixtures/pcg_characters/differences-import.tsv`: the psion row deleted. `difference-count.txt`: 2 -> 1 (`awk 'FNR>1&&NF' tests/fixtures/pcg_characters/differences-sheet.tsv tests/fixtures/pcg_characters/differences-import.tsv | awk 'END{print NR}'` -> 1).
- This receipt, the `progress.md` cycle-log line, `docs/retro/events/stc48-found-codex-179.jsonl`.
- No converter change, so no data regenerated. Version files untouched (D-27).

## Tests (TDD)
Red: `scripts/run_tests.sh -- cargo test --locked -p codex --lib -- rules_core::feat_effects::chooser_feat_contract_tests::expanded_knowledge` at 0fb3b35840 plus the test only: `0 passed; 1 failed`, `left: 0 right: 1` (no contract, nothing resolved). Frontend red: `npx tsx src/characterHub/featTargetOptions.test.ts` against the base `featTargetOptions.ts`: `SyntaxError: The requested module './featTargetOptions' does not provide an export named 'powerTargetOptions'`. The importer test was written before the engine change but first run after it (not run red on its own).

## affected_tests.py
`python3 scripts/affected_tests.py --base origin/tranche-48` with the two Rust files changed printed `2 changed files; 26 test files picked`:
```
rust unit tests:
  cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- character_hub:: feat_catalog:: pf1_adapter:: race_trait_picker::
  cargo test -p codex --lib -- rules_core::damage_total:: rules_core::feat_effects:: rules_core::pilot_compute::class_fighter:: ... rules_core::trait_effects::
  cargo test -p codex-ingest --lib -- pcg_import::fixtures_tests:: pcg_import::map::
rust integration test targets:
  cargo test -p codex --test corpus_catalogs -- feat_effects_reach_both_compute_paths:: race_guide_and_unchained_feats_apply_their_bonuses::
  cargo test -p codex-ingest --test equipment_sets_pcg_population --test pcg_import_parity --test racial_trait_description_display_values
left to the PR check (slow tier; 93): desktop unittests src/main.rs: 92 tests; root unittests src/lib.rs: 1 tests
```
Every printed command was run. The frontend files were added to the list by hand.

Runs (through `scripts/run_tests.sh`):
| what | host, head | result |
|---|---|---|
| codex lib `rules_core::feat_effects::` | test-01, 0fb3b35840 + tree | `194 passed; 0 failed` |
| codex lib, the 15 picked modules (`rules_core::damage_total:: ... rules_core::trait_effects::`) | test-01, 14fe00a0e3 | `787 passed; 0 failed; 1 ignored`, EXIT=0 |
| codex `--test corpus_catalogs -- feat_effects_reach_both_compute_paths:: race_guide_and_unchained_feats_apply_their_bonuses::` | test-01, 14fe00a0e3 | `30 passed; 0 failed`, EXIT=0 |
| codex-ingest lib `pcg_import::fixtures_tests:: pcg_import::map::` | test-01, 0fb3b35840 + tree | `39 passed; 0 failed` |
| codex-ingest lib `...expanded_knowledge_saves_its_power` | test-01, 14fe00a0e3 | `1 passed; 0 failed` |
| codex-ingest `--test equipment_sets_pcg_population --test pcg_import_parity --test racial_trait_description_display_values` | test-01, 0fb3b35840 + tree | `1`, `21`, `5 passed; 0 failed`, EXIT=0 |
| codex-ingest `--test pcg_import_parity` again on the committed lists | test-01, 14fe00a0e3 | `21 passed; 0 failed` (includes `..._every_difference_is_listed_and_the_count_only_goes_down`: no listed row unmeasured, count 1 exact) |
| desktop bin `pcg_import_parity_desktop:: --include-ignored` (reads both lists and the count) | test-01, 14fe00a0e3 | `37 passed; 0 failed` (2263.5 s), EXIT=0 |
| desktop bin `character_hub:: feat_catalog:: pf1_adapter:: race_trait_picker::` | local, 14fe00a0e3 | `720 passed; 0 failed; 92 ignored` (6562.9 s), EXIT=0 |
| frontend `npm test -- featTargetOptions`; `npm run typecheck` | local | `1/1 test files passed`; `tsc --noEmit` no errors |

Two desktop attempts on test-02 died before any test ran: `ld terminated with signal 7 [Bus error]`, then `couldn't create a temp dir: No space left on device` (guest disk full; retro `incident`, key `disk-full`, twice). The run went local (`RUN_TESTS_GUESTS=` empty). The slow tier is left to the PR check (AGENTS.md rule 10).

## Audits (diff `origin/tranche-48...HEAD`)
1. Bundle-tag leaks: no output.
2. No-stub (case-insensitive): no output.
3. Name guard: `name-terms: stdin 206 lines, 0 hits`, exit 0.
4. PI: `bash scripts/verify.sh --local --only pi-sweep --only declared-pi-audit` -> `RESULT: PASS`. No record added.
5. Wired integration (base origin/tranche-48): `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
6. Not an E6 card.

## Does not cover
- The engine does not count the chosen power among the powers known, and does not check its level (one below the highest the character can manifest). The feat line prints the pick; nothing computes from it.
- The picker offers every `UP` catalog row. A power whose name a spell already uses is not in the catalog (`spell_catalog::power_entries` leaves it out), so it cannot be picked. The list is not filtered by the character's power list or level.
- Only Expanded Knowledge is given a contract. Other PF feats whose offer is a spell list (`OptionSet::Spells`) still have no place for their pick; no row of the difference lists names one (`awk -F'\t' '$2 ~ /^feat\./' tests/fixtures/pcg_characters/differences-*.tsv` prints nothing).
- The picker in the app was checked by its unit test and typecheck, not by a screen test (`apps/desktop/scripts/ui-smoke`).
