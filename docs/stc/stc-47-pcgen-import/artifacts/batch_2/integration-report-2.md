# STC-47 batch 2: the one full run (run 2)

Branch `stc47/batch1`, head before this run `42828530df` (packets R1-R8, the mid-merge fixes, the re-pins, the
monster chain and the drone chain already merged). Rulings: `decisions.md` §7.10, §7.11 (answer 1 keep Codex's
number where PCGen departs from the printed rule; answer 2 a worn item's feat is a granted line; answer 3 monster
and drone files in this batch). This run fixed nothing and re-pinned nothing.

Logs (outside the repo): `/home/ubuntu/cargo-target/stc47-handoff/batch2/integ2/` (comparison runs, classify,
failure lists, the desktop suites run), `/home/ubuntu/cargo-target/stc47-handoff/batch2/verify-full.log` and
`.../batch2/verify-logs/` (the full run), retro events in `.../batch2/retro/`.

## 1. The comparison run and the difference count

Commands (local door, oracle `scripts/fetch-pcgen-oracle.sh --check` OK at `7f818006e3`,
`CODEX_OPERATOR_PCG=/nonexistent/operator.pcg`, script `integ2/parity.sh`):

- root: `PCG_PARITY_OUT=.../batch2/parity-out/root scripts/run_tests.sh -- cargo test --locked --no-fail-fast -p codex-ingest --test pcg_import_parity`
- desktop: `PCG_PARITY_OUT=.../batch2/parity-out/desktop scripts/run_tests.sh -- cargo test --locked --no-fail-fast --manifest-path apps/desktop/src-tauri/Cargo.toml --bin codex-desktop -- --include-ignored pcg_import_parity_desktop_`

Both failed only on list drift: root 272 listed rows gone, 5 new; desktop 852 gone, 183 new; no stale ledger row,
no unread export key (`awk '{sub(/:.*/,""); print}' integ2/parity-<root|desktop>.log | sort | uniq -c`). The
desktop panics sum to 1035 = 852 + 183 (`364+8+7+13+643`, the five `N failures:` lines).

Lists remade as in run 1: sheet = every `<build>.differences.tsv` of the desktop dump, `LC_ALL=C sort`, under the
header; import = the root dump's `differences-import.tsv`. Then `ruled_rows.py` wrote 137 sheet ledger rows (shield
bash 91, two-weapon 26, psionic per-level 9, casting-no-engine-row 8, class-list spell 2, bloodrager caster level 1),
and those rows left the sheet list and the table.

| | after run 1 | after run 2 | command |
|---|---|---|---|
| sheet list | 1767 | 961 | `awk 'NR>1&&NF' tests/fixtures/pcg_characters/differences-sheet.tsv \| awk 'END{print NR}'` |
| import list | 523 | 256 | same on `differences-import.tsv` |
| `difference-count.txt` | 2290 | 1217 | `cat tests/fixtures/pcg_characters/difference-count.txt` |

Sheet: 1767 - 852 + 183 - 137 = 961. Import: 523 - 272 + 5 = 256. Start of the package: 10298.

Per mechanism: `after-run-2-mechanism-counts.tsv` (the awk is in its header). Largest moves: armour-and-shield
lines 382 -> 10, monster-character-refused 381 -> 0 (the file imports; 198 rows now
`creature-race-not-on-the-sheet`), thrown-weapon-line 180 -> 24, class-granted-bonus-feats 108 -> 8,
gear-weight 131 -> 61, class-granted-proficiency-feats 41 -> 5, shield-as-a-weapon-line 91 -> 0 and two-weapon 24 -> 0
(ruled). Grew: weapon-attack-total 39 -> 50, weapon-damage-ability 26 -> 32, weapon-line-parts 3 -> 23 (21 thrown
rows re-named by rule), item-spell-numbers 109 -> 113. The drone file is unchanged: 61 rows, still refused by the
import gate (`sf_mechanic_drone import computes / refused: ... is a Drone file`). 186 rows of the new table are not in
the run-1 table by (character, value, pcgen, codex) (`T=docs/stc/stc-47-pcgen-import/artifacts/epic_0/difference-table.tsv; awk -F'\t' 'FNR==1{f++;next} f==1{k[$1"\t"$2"\t"$3"\t"$4]=1;next} !(($1"\t"$2"\t"$3"\t"$4) in k){n++} END{print n}' <(git show 42828530df:$T) $T`): creature race 108, weapon-attack-total 35, weapon-damage-ability 23, thrown 7, feat-only 5, item-spell 4, armour lines 3, casting 1.

Table and owner map (`e0.3/classify.py --prior <run-1 table>`): two edits. (a) The refused names apply only while a
file is refused (the monster file: no engine rows; the drone: an `import` row); the monster file's sheet rows are
named `creature-race-not-on-the-sheet` (card E4.13l1): the sheet holds the dragon's class levels (base attack 30)
but not the creature race (Strength 16 not 42, size +2 not -8, natural armour 0 not 40, no natural attack lines,
abilities, senses, DR, SR or fly speed); the saves, skills, spell DCs and loads follow from those. This is one name
for 198 rows, not 198 attributions. (b) `feat-only-codex-holds` is back (5 import rows: Extra Bombs, Eschew
Materials, Skill Focus (Handle Animal), a mythic hex feat). 7 mechanisms with no row left were deleted
(antipaladin Charisma, uncanny dodge, unchained-class-named-apart closed; monster-refused relabelled; shield bash,
two-weapon, class-list spell ruled). `check_difference_table.py` -> `1217 rows, 45 mechanisms, 17 cards: OK`.
`populations.tsv`, `mechanism-counts.txt` remade. Commit `86a0b159d4`.

**Defect found, not fixed (owner: the comparison packet, `scripts/oracle_harness/pcg_import_parity/ruled_rows.py`):**
`merged()` drops every ledger row whose decision the script owns but whose mechanism has left the table. Run 1's 10
ruled rows are no longer in the table, so a plain run would delete them and they would come back as differences.
This run gave the script `--table` = the new table plus the 10 run-1 ledger rows (`integ2/table.for-ruled.tsv`);
the 10 rows are unchanged (`comm -23` of the old and new ledgers: 0 lost). `ruled_rows.py --check` on the committed
table still exits 1 (it was 1 at `42828530df` too); `verify.sh` does not run it.

## 2. The full run

`RUN_TESTS_GUESTS= bash scripts/verify.sh --full` (nohup, `integ2/verify.sh`), log `batch2/verify-full.log`.
Result: `RESULT: FAIL`, `VERIFY EXIT=1`, 53 stages: 47 passed, 6 failed
(`grep -E '^    (PASS|FAIL)' verify-full.log | awk '{print $1}' | sort | uniq -c`). Duration 25624 s (verify.sh's own
event record, moved out of the tree to `retro/stc47-batch2-run2-verify.jsonl`). No stage returned 75.

| Failed stage | Result |
|---|---|
| `root-lib` | 3350 passed; 13 failed; 55 ignored |
| `root-full` | 7031 passed across 16 suites; 17 failed in 2 suites (`unittests` 13, the same 13 as root-lib; `tests/character_records` 4) |
| `ingest-full` | 1896 passed across 177 suites; 13 failed in 6 suites |
| `desktop` | bin unit tests 1411 passed; 5 failed; 233 ignored. Integration suites not reached (`grep -c '^     Running' verify-logs/desktop.log` -> 1) |
| `slow` | root 96 of 99, desktop 278 of 279 listed tests passed; 4 failed lines |
| `clippy` | desktop: `type_complexity` at `apps/desktop/src-tauri/src/pcg_sample_dir_import.rs:83` (`import_oracle_sample`, added by the drone chain `a984f151ae`) |

Passed: `preflight-disk`, `preflight-oracle`, `oracle-pin-selftest`, `producer-selftest`, `doneness-selftest`,
`package-name-guard-selftest`, `package-name-guard`, `name-terms`, `slow-list-check`, `doc-links-selftest`, `doc-links`,
`test-inventory`, `pi-redaction-selftest`, `provenance-selftest`, `reachability-audit-selftest`, `reachability-audit`,
`groundtruth-guard-selftest`, `supersession-gate-selftest`, `shape-coverage-standing-gate-selftest`,
`shape-coverage-standing-gate`, `cycle-scope-gate-selftest`, `missing-engine-tables`, `corpus-bundle`,
`tauri-resources-tracked`, `pcgen-residue-gate`, `crate-wall`, `token-coverage-selftest`, `token-coverage`, `pi-sweep`,
`declared-pi-audit`, `audit-selftest`, `reclaim-selftest`, `driver-selftest`, `corpus-sweep-selftest`,
`corpus-trap-audit-selftest`, `packs-full`, `corpus-sweep`, `sheet-rules-check`, `sf-sheet-rules-check`,
`rules-schema-check`, `corpus-trap-audit`, `supersession-gate`, `frontend-install`, `frontend-test`,
`frontend-typecheck`, `class-dump`, `class-census`. Run 1's `package-name-guard`, `token-coverage` and `class-census`
failures are gone.

Every comparison gate passed on the new lists: `ingest-full` `pcg_import_parity_every_difference_is_listed_and_the_count_only_goes_down ... ok`;
`desktop` `pcg_import_parity_desktop_pf_goldielocks`, `_pf_rogue`, `_pf_cleric`, `_pf_paladin ... ok`; slow
`pcg_import_parity_desktop_committed_characters ... ok`.

**Desktop integration suites, run by themselves** (the stage stopped early again):
`RUN_TESTS_GUESTS= scripts/run_tests.sh -- bash -c "cd apps/desktop/src-tauri && cargo test --locked --no-fail-fast --test '*'"`
(log `integ2/desktop-suites.log`): 6 suites (`build_script_git_head`, `every_character_root_writer_mirrors`,
`market_counts`, `market_price_census`, `old_save_loads_unchanged`, `packaged_resources`), 245 ok, 0 failed
(`grep -c ' \.\.\. ok$'`, `grep -c FAILED` on the log). Run while `class-census` ran its binary, same build folder.

## 3. Every failed test, attributed to its `Running` line, with a first guess

`awk '/^     Running /{r=$2} /^test .* \.\.\. FAILED$/{print r"\t"$2}' <stage log>`; lists in
`integ2/{root-full,ingest-full,desktop,slow}-failed.tsv` (17, 13, 5, 4 lines). root-lib's 13 are root-full's
`unittests` 13, counted once. "Ruling Q-E1.7-1" below = the headless melee line is BAB + Strength + size, with no
weapon term (R2 commit `23900eee44`); the batch-2 re-pins covered only the class suites.

**root-full (17; `unittests` 13, `tests/character_records/main.rs` 4):**

| Test | n | Guess | Owner file | Why |
|---|---|---|---|---|
| `feat_budget::tests::feat_budget_a_line_repeats_only_with_the_same_target_value_gate_and_offer` | 1 | moved pin as meant | `src/rules_core/feat_budget.rs` (test; data by R6) | `unwrap()` on None at :851: `hunter_teamwork_feats#bonus6` is gone. R6's `.MOD` dedupe (`d9df1f78c0`, regenerated `b3b27b686d`) cut the record from 12 lines to 6 (bonus0-5); the hunter gains 6 teamwork feats (3rd to 18th), so 12 was a double. Re-aim the test at lines 0-5 |
| `class_bard_skald::bard_dispatch_widening_safety_tests::*` (3), `class_cleric::cleric_dispatch_widening_safety_tests::*` (3), `class_inquisitor_warpriest::inquisitor_dispatch_widening_safety_tests::*` (5) | 11 | moved pin as meant | those three files | `combat.baseline_melee_attack_bonus` lost its weapon terms (ruling Q-E1.7-1): 6 -> 5, 5 -> 4, 2 -> 5, 1 -> 4 (the nonproficiency -4 is off the headless line). The bonus under test still moves the line; only the base value moved |
| `feat_pillar_and_pool_aggregation::race_weapon_proficiency_tests::race_weapon_proficiency_reaches_the_melee_total` | 1 | moved pin as meant (premise gone) | `src/rules_core/pilot_compute/feat_pillar_and_pool_aggregation.rs` | 3 vs 7: the race proficiency no longer reaches the headless line, which has no weapon. Re-aim at the weapon line |
| `pilot_baseline_attack_and_armor_class::computes_baseline_melee_attack_bonus_with_contributors`, `pilot_view_model::supported_deterministic_pilot_projects_computed_view_model`, `size_modifiers_on_touch_cmb_cmd_and_attack::every_small_race_...`, `..._every_medium_race_is_byte_identical_...` | 4 | moved pin as meant | `tests/character_records/*.rs` | melee 6 -> 5, 5 -> 4 (Q-E1.7-1) |

**ingest-full (13; 6 suites):**

| Test | n | Guess | Owner file | Why |
|---|---|---|---|---|
| `tests/rules_core_pilot_compute_corpus_via_converter.rs`: `matches_the_hardcoded_baseline_exactly_for_every_currently_computed_build`, `a_real_enhancement_attached_to_the_required_longsword_raises_the_melee_attack_bonus`, `touch_cmb_cmd_and_attack_all_carry_the_size_modifier_on_the_corpus_aware_path`, `a_second_real_weapon_equipped_leaves_the_longswords_number_alone`, `every_catalog_feat_moves_both_compute_paths_identically` | 5 | **defect** | `src/rules_core/pilot_compute_corpus.rs` (R3) or `combat.rs` / `class_shared_core.rs` (R2); not traced which | the two compute paths disagree on the melee line: fighter 1 corpus path 5, fixed path 4; 2227 feat/cell pairs diverge ("melee_attack_bonus is 5 on the corpus path the sheet reads but 4 on the hardcoded path"). One path still adds a weapon term after the ruling. A twin disagreement, not a pin |
| `fighter_level1_printed_sheet_end_to_end.rs::tabletop_readiness_fighter_level_1_chassis_composes_via_printed_sheet_cell_map` | 1 | moved pin as meant | that test | 5 -> 4 (Q-E1.7-1) |
| `fighter_pilot_pcgen_parity.rs::full_pipeline_runs_end_to_end_and_finds_one_genuine_attack_bonus_mismatch`, `wizard_pilot_pcgen_parity.rs::full_pipeline_runs_end_to_end_for_the_wizard_pilot_case` | 2 | moved pin as meant (unsure) | those tests | 15 matching dimensions, expected 14: one more dimension now agrees with PCGen. Not read which one. These tests also rewrote `artifacts/oracle_validation/parity_report_pf1-crb-human-{fighter,wizard}-level1.md` (10 lines each); restored, diff kept at `integ2/oracle-validation-reports.diff` |
| `oracle_dimension_comparator.rs` (4: `all_dimensions_agree...`, `a_disagreeing_value...`, `a_pcgen_only_dimension...`, `a_codex_only_dimension...`) | 4 | moved pin as meant | that test (its PCGen fixture holds melee 6) | Codex's selected melee is now 5 |
| `selected_parity_dimensions.rs::supported_deterministic_pilot_yields_selected_dimensions` | 1 | moved pin as meant | that test | `Some(5)` vs `Some(6)` |

**desktop (5; `unittests src/main.rs`):**

| Test | Guess | Owner file | Why |
|---|---|---|---|
| `character_hub::tests::weapon_damage_total_and_range_of_a_second_weapon` | unsure (defect or pin) | `apps/desktop/src-tauri/src/character_hub.rs` (hub, `83d3658e5d`) / `src/rules_core/damage_total.rs` (R3, `21d3b50073`) | a Dagger bought `EquippedActive` beside the Longsword now takes half Strength (+2, "A copy in the off hand adds half its wielder's Strength"): 4 vs 6. The test says primary hand. Whether the buy places it in the off hand is not read |
| `character_hub::tests::weapon_damage_total_holds_weapon_specialization_for_its_weapon` | unsure (same) | same | same cause, 4 vs 6 |
| `class_facts::tests::class_facts_wire_for_every_roster_class_matches_the_committed_artifact` | moved pin as meant (generated) | `tests/fixtures/desktop_wire/class-facts-wire.json` | "drifted from the live command; rerun with CODEX_WRITE_F6A_WIRE=1". What drifted was not read |
| `sf_adapter::tests::the_frontend_starfinder_sheet_fixtures_are_the_adapters_load_responses` | moved pin, blocked by the defect below | `.../starfinderSheetFixtures/SF-Envoy-3.json` | repin.md D2: the rewrite would pin the defect |
| `sf_sheet_print::tests::sf_seed_printed_features_equal_the_features_the_converted_records_grant` | **defect** (repin.md D2, open) | R6 converter / `src/sf_sheet_print.rs:415` | SF-Envoy-3 prints `core:ability:skill_expertise`, not granted |

**slow (4; root `unittests` 1, `tests/class_levels` 1, `tests/sheet_rule_convert_gate.rs` 1, desktop `unittests` 1):**

| Test | Guess | Owner file | Why |
|---|---|---|---|
| `crb::weapon_tables::class_weapon_proficiency_tests::every_census_class_has_a_known_proficiency_answer` | **defect** (repin.md D1, open) | R6 converter (closure attestation) | diabolist, rivethun_emissary Unknown at level 1 |
| `multiclass_sheet_line_details::p1_scan_every_class_line_that_speaks_of_a_base_attack_bonus_is_classified` | needs an owner decision (repin.md D4, open) | `tests/class_levels/multiclass_sheet_line_details.rs` | the unchained monk may now join a mix; the refusal the test expects is gone |
| `no_fifth_multi_label_weapon_set_family_appears_silently` | moved pin as meant (unsure) | `crates/codex-ingest/tests/sheet_rule_convert_gate.rs` | "WeaponSet grant count moved -- re-derive this test's denominator": 63 -> 64. Likely the monster chain's regeneration (`17c58c0afb`, creature kit and racial traits rows); the new grant was not named |
| `character_hub::tests::load_saved_character_carries_every_explanation_detail_verbatim` | test redesign (repin.md D3, open) | `character_hub.rs` (test) | flat-footed AC 17 (load, Uncanny Dodge from the held set) vs 14 (the test's engine-only reference) |

**Count by guess (39 failed test lines, one per suite; root-lib's 13 not counted again):** moved pin as meant 28
(root-full 17, ingest 8, desktop 2, slow 1), defect 7 (ingest 5, desktop 1, slow 1), unsure 2 (desktop), owner
decision or test redesign 2 (slow D3, D4). One stage failure is not a test: `clippy` (defect, drone chain file).

Pins expected to move when these are re-pinned: the melee asserts above (17 + 8 lines), `feat_budget`'s hunter
lines, `class-facts-wire.json`, `SF-Envoy-3.json` (after D2), the WeaponSet denominator, the two oracle-validation
parity reports.

## 4. What did not run or was not checked

- The desktop stage again stopped after the bin unit tests; the 6 integration suites were run by themselves once
  (section 2), outside verify.sh.
- Not run: `--release`, the ui-smoke run, the operator's file, `ruled_rows.py`'s own unit test by hand (it ran in no
  stage I could name).
- No fix and no re-pin. Every guess above is from the failure message and, for feat_budget and clippy, one read of
  the data or `git log`; none was run on the base.
- Not read: which dimension newly matches in the two pilot parity tests; what drifted in `class-facts-wire.json`; the
  64th WeaponSet grant; where a bought second weapon is held; which compute path is wrong in the twin defect.
- `creature-race-not-on-the-sheet` names 198 rows by one cause read from 12 stat rows and the AC, attack and CMB
  rows; the 52 spell and 19 spells rows were not checked one by one (some may be per-spell rows with their own cause).
- The drone file is still refused by the root import gate; whether the drone chain meant the standalone file to
  import was not checked.
