# CODEX-119 cycle receipt

Card ID: CODEX-119 (found in E7.3, CODEX-92)

Status: complete. Write scope: `src/rules_core/sheet_rule.rs` (one helper, one condition, one unit test), `tests/fixtures/pcg_characters/differences-import.tsv` (one row out), `tests/fixtures/pcg_characters/difference-count.txt` (131 -> 130), this receipt, the progress line.

## The four rows
Criterion: four R3 import rows where the converted package grants a feat PCGen does not hold. Rows of the frozen table that are still listed, before and after:
`awk -F'\t' 'NR==FNR{k[$1"\t"$2]=1;next} FNR>1&&(($1"\t"$2) in k)' <(awk -F'\t' '($1=="alchemist"&&$2=="feat.extrabombs")||($1=="cavalier"&&$2~/^feat.skillfocus/)||($1=="bloodrager"&&$2=="feat.eschewmaterials")' $D0) tests/fixtures/pcg_characters/differences-sheet.tsv tests/fixtures/pcg_characters/differences-import.tsv | awk 'END{print NR}'` (`D0=docs/stc/stc-48-paizo-books-first-ten/artifacts/epic_7/stc47-table.tsv`): **1 of 4** at the base `82ec3c120e` (bloodrager only), **0 of 4** after this card.
- alchemist `feat.extrabombs`, cavalier `feat.skillfocus`, cavalier `feat.skillfocus.animal_handle`: closed earlier by E7.2 (CODEX-91) attempt 4, commit `63b25dbe4a` (the converter strips organized-play `.MOD` tokens), per the card's comment. Not touched here; their absence from both lists is the proof above.
- bloodrager `feat.eschewmaterials` (absent in PCGen, held in Codex): closed here.

## Root cause of the bloodrager row
Not the converter: `data/sheet_rules/advanced_class_guide/class_feature/bloodrager_eschew_materials.json` is granted by `Class bloodrager at_level 4`. The level-3 hold came from the engine. `HeldSeed::from_character` (`src/rules_core/sheet_rule.rs`) seeds every `class_feature.*` chassis explanation into `class_features`, and the bloodrager chassis (`class_barbarian.rs`) pushes `class_feature.acg.bloodrager.eschew_materials` at every level, with the text "correctly absent at level 3" below 4. `held_set` joined that explanation to the level-4 record and held it outright; the feat record `core_rulebook:feat:eschew_materials` is granted by it `when: Always`, so the feat was held at level 3.

Fix: `held_set_skipping` does not seed a joined record that the explanation's class grants only at levels the character has not reached (`below_its_class_level`: the record has at least one `Granter::Class` grant for that class and the class level is below every one of them). A record the class does not grant by level is unchanged. The explanation's own line still prints.

## Tests (TDD)
- Red: new unit test `rules_core::sheet_rule::evaluate_tests::a_joined_class_feature_below_its_class_level_is_not_held`, before the fix: `scripts/run_tests.sh -- cargo test --locked --lib rules_core::sheet_rule::evaluate_tests::a_join` -> `1 passed; 1 failed`, panic at the level-3 "the feature is not held" assertion.
- Green after the fix: `scripts/run_tests.sh -- cargo test --locked --lib rules_core::sheet_rule` -> `test result: ok. 85 passed; 0 failed; 1 ignored`.
- The gate that reads the row, `scripts/run_tests.sh -- cargo test --locked -p codex-ingest --test pcg_import_parity`:
  - at `55cb41b466` (fix, list not yet changed; guest test-01): `bloodrager: fields compared 38, equal 37, ruled 1, differences 0`; failed only with `a listed difference is no longer measured ...: bloodrager feat.eschewmaterials absent held` and `130 differences, below the committed 131`; `19 passed; 1 failed`.
  - at `cf5cb6b612` (row deleted, count 130; guest test-02): `test result: ok. 20 passed; 0 failed`, exit 0.
- `python3 -I scripts/oracle_harness/pcg_import_parity/ruled_rows.py --check` -> `explained_desktop.tsv: 192 ruled rows`, `explained.tsv: 48 ruled rows`, exit 0.
- `LEFT48 R3` (epic-breakdown.md §5): 6 at the base -> **5** after (`LEFT48 R3 | awk 'END{print NR}'` with the function of §5).

## Affected tests (AGENTS.md rule 10)
Changed code file: `src/rules_core/sheet_rule.rs` (`git diff --name-only origin/tranche-48...HEAD` before the docs commit: that file and the two fixture files). Picker, `python3 scripts/affected_tests.py --base origin/tranche-48`:
```
1 changed files; 108 test files picked
run now:
  rust unit tests:
    cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- abilities:: character_hub:: class_feature_descriptions:: class_feature_feat_bridge:: class_spell_levels:: companion_pool_catalog:: equipment_catalog:: intelligent_item_catalog:: reference_library_catalog:: sf_adapter:: sf_catalog:: sf_choices:: sf_creation:: sf_drone_print:: sf_level_up:: sf_oracle_parity:: sf_sheet_print:: spell_catalog::
    cargo test -p codex --lib -- rules_core::ability_budget:: ... rules_core::pilot_compute::... rules_core::sheet_rule:: ... saved_character::local_store::   (57 module filters)
    cargo test -p codex-ingest --lib -- pcg_import::fixtures_tests:: pcg_import::map:: pcgen_import::class_feature_vars:: pcgen_import::feat_prereq_tokens:: pcgen_import::sheet_rule:: (+ its submodules)
  rust integration test targets:
    cargo test -p codex --test class_levels -- ...
    cargo test -p codex-ingest --test ability_pool_picks --test class_proficiency_line_gate --test class_records_and_closure_attestation --test class_weapon_proficiency_via_converter --test pcg_import_parity --test racial_trait_prose_from_converted_package --test sheet_rule_convert_gate --test sheet_rule_gated_fact_grants --test sheet_rule_link_repair --test sheet_rule_weapon_selectors --test unchained_class_feature_descriptions_carry_numbers
left to the PR check (slow tier, never per batch; 216)
why: src/rules_core/sheet_rule.rs: rule 2 rust source: lib codex of codex, module rules_core::sheet_rule
```
Run, all through `scripts/run_tests.sh` at `55cb41b466` on guest test-01, `CARGO_TARGET_DIR=$HOME/cargo-target/stc48-found-CODEX-119` (commands with `--locked`; root lib filter widened to `rules_core::pilot_compute::` for the picker's pilot_compute submodules; the desktop filter added `pcg_import_parity_desktop::`, whose tests are all `#[ignore = "slow"]`):
| Command | Result |
|---|---|
| `cargo test -p codex --lib -- <picker's modules>` | `ok. 2065 passed; 0 failed; 51 ignored` |
| `cargo test -p codex-ingest --lib -- <picker's modules>` | `ok. 193 passed; 0 failed; 1 ignored` |
| `cargo test -p codex --test class_levels` | `ok. 352 passed; 0 failed; 23 ignored` |
| `cargo test -p codex-ingest --test <the 10 targets above>` | every target `ok`, 0 failed (57 passed in total: 0+1+5+5+4+32+0+0+0+10) |
| `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- <picker's modules> pcg_import_parity_desktop::` | `824 passed; 1 failed; 127 ignored` |

The one desktop failure is `character_hub::tests::every_offered_monster_race_agrees_with_its_converted_record`: `4 of 1095` (skunk, platypus, walrus x2: Animal Archive race records against Bestiary rows). It is pre-existing and owned: CODEX-152 (Open), recorded with the same `4 of 1095` in `artifacts/epic_1/E1.6_cycle_receipt.md` and `E1.10_cycle_receipt.md` (`git grep -n every_offered_monster_race origin/tranche-48 -- docs`). The test reads race rows and record facts only, never `held_set` (`sed -n 13486,13530p apps/desktop/src-tauri/src/character_hub.rs`), so this change cannot move it. Not re-run at the base: that would be a second desktop build for a test that does not read the changed code.

## Section 6 audits (card diff `origin/tranche-48...HEAD`)
1. Bundle tags: `git diff origin/tranche-48...HEAD -- . ':!docs/stc' | grep -cE '^\+.*\b(sd[0-9]+_|SD[0-9]+_|Sd[0-9]+|t_[0-9a-f]{8,})\b'` -> 0. Against `origin/develop...`: printed nothing.
2. No-stub: same diff over `crates src apps scripts`, `grep -ciE '...(STUB|MOCK|placeholder|not yet implemented|todo|fixme|hack)...'` -> 0.
3. Name guard: `git diff origin/tranche-48...HEAD | python3 scripts/name_term_guard.py --scan-stdin` -> `name-terms: stdin 92 lines, 0 hits`, exit 0.
4. PI: no record or corpus file changed; not run.
5. Wired integration, the four checks of `docs/governance/no-stub-mvp-doctrine.md` on `origin/tranche-48...HEAD`: `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
6. Not an E6 card; no PDF in the diff.

## Does not cover
- Other chassis "absent" explanations (`grep -rn 'correctly absent\|not yet gained' src/rules_core/pilot_compute/*.rs | wc -l` -> 103 lines) also join to records; the fix covers every one whose record carries a `Granter::Class` level for that class. A joined record granted only through another record (an archetype, a bloodline) with no class-level grant is still seeded below its level; no test character shows such a row today.
- The sheet's "Rules and features" lines move with the held set for any character below such a level; the desktop sheet tests the picker named pass, the slow tier (desktop parity per character among them) is left to the PR check.
- The operator's own file: absent on the guest (the red run printed `SKIPPED: operator .pcg absent`); it is counted, not held to the committed number. The red run printed `pcg_import_parity: 62 of 62 builds compared, 18 differences`, so the PCGen samples were compared (the green run passes without printing).

## Section 7 rows
- **YouTrack:** CODEX-119 Done (see the final comment); comments by this card: 3 (start, gate red/green, done).
- **Found cards:** none.
- **Build scope:** fix `55cb41b466`, fixture `cf5cb6b612`, on base `82ec3c120e`; landed SHAs in `git log --grep 'found CODEX-119' origin/tranche-48`.
