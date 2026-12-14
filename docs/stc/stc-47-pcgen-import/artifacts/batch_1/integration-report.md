# STC-47 batch 1: the one integration step

Branch `stc47/batch1`, base `56714bbbcd` (the row-id contract). Plan: `plan.md` §3 "The ONE integration step";
rulings `decisions.md` §7.10, §7.11 (Q1 keep Codex's number where PCGen departs from the printed rule; Q2 a worn
item's feat is a granted line naming the item; Q3 monster and drone files are batch 2).

Logs (outside the repo): `/home/ubuntu/cargo-target/stc47-handoff/batch1/integ/` (builds, unit tests, comparison
runs), `/home/ubuntu/cargo-target/stc47-handoff/batch1/verify-full.log` and `.../verify-logs/` (the full run).

## 1. Merges

Order run: B1, A3 (holds A1 and A2: `git merge-base --is-ancestor` true for A1 in A2 and A2 in A3), C, D, G, E, F.
Every merge was clean: 0 conflicts. No packet declined. Merge commits: `649c1a3239` (B1), `49aec0590c` (A3),
`c0b098b2f3` (C), `368bb43f57` (D), `ab64a60178` (G), `a80cb6b9dc` (E), `012c4053a8` (F).

## 2. needsOtherFiles

Applied, one commit each:

| From | Change | Commit | Test |
|---|---|---|---|
| A1 | `class_occult_and_psionic.rs`: the multiclass base-save detail names ruling Q-5b, not "sum fractions then round once" | `a034192bba` | wording only |
| D | `feat_pillar_and_pool_aggregation.rs`: trait initiative detail no longer names two traits; `trait_picker.rs` count pin 53 + 17 -> 54 + 17 | `75d4a28403` | the count pin itself |
| D | `docs/governance/ogl-pi-blacklist.md`: the D-5 per-record exception row (Chance Savior) | `77b50d8264` | doc |
| A3 | `loadSavedCharacterDetail.ts`: `copyRow` doc says every Weapons row carries its line | `c01ad79285` | comment |
| B1 | `GrantedRuleOption` and `SpellStat` fact names moved from the converter into `sheet_rule.rs` | `53c556d0f8` | build |
| B1 | `class_casting_tables.rs`: a class record's own `SpellCell` table is not a spell-cell bonus (the Investigator's extracts doubled) | `0645bfb3b4` | `spell_cell_bonus_tests::the_class_records_own_table_is_not_a_spell_cell_bonus`, red first: `left: [0, 3, 1, 1, 1, 1, 1, 0, 0, 0]` |
| C | `class_sorcerer_wizard.rs`: the Sorcerer per-day table is a function; `base_spells_per_day_table` has a `sorcerer` arm | `8a8ea69336` | `spell_cell_bonus_tests::the_sorcerer_base_per_day_table_is_reachable`, red first (no table) |
| B1 | the row-id contract takes `contract-additions-B1.tsv`'s 3 rows (74 -> 77 lines, `awk 'END{print NR}'`) | `2853e6303c` | - |

Applied by the packets themselves before integration (seen in their own summaries): A1's three requests to A2, A1's and
A2's requests to A3 (A3: "I applied every A1 and A2 request that names my files"). F's table reads A2's, A3's and C's
rows (`ENGINE_READS`, 32 rows).

Not applied:

- **A3 -> A2, `class_shared_core.rs` / `combat.rs` headless melee (ruling Q-E1.7-1).** Not a small named change: it
  changes `compute_combat_baseline`, the fixed path every class test reads. Left open; it is the defect behind
  `no_required_gear_both_twins_read_the_same_loadout` (section 4).
- **A3, `old_save_loads_unchanged.rs:186` AC parts pin.** A pin; the exact new list (order of the base and dodge rows)
  was not measured, and this suite did not run (section 5).
- **A1 -> B1 / `sheet_rule.rs`: the held set does not hold the core class-level line records.** Not small; blocks the
  data-driven class-granted feats and uncanny dodge.
- **B1 -> A1: item AC lines must not double-count the corpus enhancement; Fast Movement's situational gates.** Engine
  work, not a named edit.
- **F -> A1: one pub root-crate function returning granted feats for the import gate.** Not small.
- **F -> A3: `pool` on `SheetLineDto`** only if a `#suffix` line id is missed; not shown to be needed.
- **C -> `class_shared_core.rs`** (optional call-site move; no behaviour change) and **C -> B1** (data): not taken.
- **A3: `corpus_fixtures.rs` and the market tests** (`item:shield` resolves to `Shield (Heavy/Steel)`): no change was
  named; still red (section 4).

## 3. Shared files written once

- `docs/testing/test-inventory.tsv`: 2 new rows (`spellcasting/spell_use.rs`, `pcg_import_parity/test_ruled_rows.py`),
  the multiclass row's wording (ruling Q-5b); `python3 scripts/test_inventory.py render` then `check` ->
  `ok: 1412 units = 1412 inventory rows`. `scripts/slow-tier.tsv`: A3's rename
  (`per_copy_weapon_rows_every_copy_is_a_line`). Commit `7d4a6077a9`.
- `ui-smoke-inventory.md`: `node apps/desktop/scripts/ui-smoke/render-inventory.mjs` -> no change.
- `golden_digests.txt`: not rewritten. No `data/rules_tables` file changed
  (`git diff --stat 56714bbbcd HEAD -- data/rules_tables` empty) and the golden test did not fail in the full run.
- Builds before the comparison: `scripts/run_tests.sh -- bash -c 'cargo test --workspace --no-run && cd
  apps/desktop/src-tauri && cargo test --no-run && cd .. && npm ci --silent && npm run typecheck'` -> exit 0
  (`integ/build.log`). No merge fallout to fix.

## 4. The comparison run and the difference count

Commands (local door, oracle by `scripts/fetch-pcgen-oracle.sh --check` at pin `7f818006e3`,
`CODEX_OPERATOR_PCG=/nonexistent/operator.pcg`), script `integ/parity.sh`:

- root: `PCG_PARITY_OUT=.../parity-out/root scripts/run_tests.sh -- cargo test --locked --no-fail-fast -p codex-ingest --test pcg_import_parity`
- desktop: `PCG_PARITY_OUT=.../parity-out/desktop scripts/run_tests.sh -- cargo test --locked --no-fail-fast --manifest-path apps/desktop/src-tauri/Cargo.toml --bin codex-desktop -- --include-ignored pcg_import_parity_desktop_`

Both failed only on list drift (as meant before the lists were remade): root 115 new rows, 1118 listed rows gone;
desktop 301 new, 7296 gone; 0 stale ledger rows, 0 unread export keys (awk over the two logs).

Lists remade from the dumps (sheet: every `<build>.differences.tsv` under the desktop dump, `LC_ALL=C sort`; import:
the root dump's `differences-import.tsv`). Then `ruled_rows.py` (packet F, without `--check`) wrote 3 sheet and 7
import ruled ledger rows (Q-E1.7-2/4/6/8/9/10); those 10 rows left the lists, the table and the owner map.

| | before | after | command |
|---|---|---|---|
| sheet list | 8765 | 1767 | `awk 'NR>1&&NF' tests/fixtures/pcg_characters/differences-sheet.tsv \| awk 'END{print NR}'` |
| import list | 1533 | 523 | same on `differences-import.tsv` |
| `difference-count.txt` | 10298 | 2290 | `cat tests/fixtures/pcg_characters/difference-count.txt` |

Per mechanism: `after-run-1-mechanism-counts.tsv` (75 mechanisms; the awk command is in its header). The largest moves:
skill-parts 4268 -> 51, gear-weight 1015 -> 131, weapon-row-names-the-base-weapon 709 -> 16, total-parts 522 -> 29,
special-ability 431 -> 61, load-and-weight 290 -> 36, casting-no-engine-row 220 -> 21, item-kept-not-carried 120 -> 0,
level-and-SR 116 -> 0. Batch 2's two refused files are unchanged (381 + 61). 416 rows of the new table are not in the
old one by (character, value, pcgen, codex): `T=docs/stc/stc-47-pcgen-import/artifacts/epic_0/difference-table.tsv;
awk -F'\t' 'FNR==1{f++;next} f==1{k[$1"\t"$2"\t"$3"\t"$4]=1;next} !(($1"\t"$2"\t"$3"\t"$4) in k){n++} END{print n}'
<(git show 56714bbbcd:$T) $T` (the largest by mechanism: gear-weight 103, skill-parts 43, load 36, weapon-attack-total 33).

Table: `classify.py --prior <old table>` named every row after two edits: 2 import rules (`unchained-class-named-apart`
for packet D's unchained mapping, `natural-attack-as-a-gear-line`) and 6 mechanism rows on card E4.13 (the four rule
names the owner map had dropped, `two-weapon-penalty-not-in-the-weapon-row`, `special-ability-row-not-read`,
`casting-total-unattributed`, `thrown-weapon-line`, plus the two new). 25 mechanisms with no row left were deleted
(19 closed by the batch, 6 ruled). `check_difference_table.py` -> `2290 rows, 50 mechanisms, 17 cards: OK`.
Commit `0c8b54cf4b`.

## 5. The full run

`RUN_TESTS_GUESTS= bash scripts/verify.sh --full` (through the door, run here; `integ/verify.sh`, nohup), log
`/home/ubuntu/cargo-target/stc47-handoff/batch1/verify-full.log`, stage logs in `.../verify-logs/`.

Result: `RESULT: FAIL`, `VERIFY EXIT=1`, 53 stages: 46 passed, 7 failed (`grep -E '^    (PASS|FAIL)' verify-full.log`). Duration 17871 s (verify.sh's own event record).

| Failed stage | Result |
|---|---|
| `package-name-guard` | string_or_data 0 -> 3, package_path_read 0 -> 1 (below) |
| `token-coverage` | FAIL_STALE_ARTIFACT: data/token_mapping/token-coverage.json |
| `root-lib` | 3334 passed; 3 failed; 55 ignored |
| `root-full` | 6855 passed across 16 suites; 167 failed in 6 suites |
| `desktop` | bin unittests: 1394 passed; 8 failed; 233 ignored (integration suites not reached) |
| `slow` | root 96 of 99, desktop 264 of 279 listed tests passed (18 failed lines; the description-coverage test fails in 3 binaries) |
| `class-census` | docs/architecture/status.md class-coverage table drifted from the fresh census |

Passed: `preflight-disk`, `preflight-oracle`, `oracle-pin-selftest`, `producer-selftest`, `doneness-selftest`, `package-name-guard-selftest`, `name-terms`, `slow-list-check`, `doc-links-selftest`, `doc-links`, `test-inventory`, `pi-redaction-selftest`, `provenance-selftest`, `reachability-audit-selftest`, `reachability-audit`, `groundtruth-guard-selftest`, `supersession-gate-selftest`, `shape-coverage-standing-gate-selftest`, `shape-coverage-standing-gate`, `cycle-scope-gate-selftest`, `missing-engine-tables`, `corpus-bundle`, `tauri-resources-tracked`, `pcgen-residue-gate`, `crate-wall`, `token-coverage-selftest`, `pi-sweep`, `declared-pi-audit`, `audit-selftest`, `reclaim-selftest`, `driver-selftest`, `corpus-sweep-selftest`, `corpus-trap-audit-selftest`, `ingest-full`, `packs-full`, `corpus-sweep`, `sheet-rules-check`, `sf-sheet-rules-check`, `rules-schema-check`, `corpus-trap-audit`, `supersession-gate`, `frontend-install`, `frontend-test`, `frontend-typecheck`, `clippy`, `class-dump`.

### Every failed test, attributed to its `Running` line, with a first guess

`awk '/^     Running /{r=$2} /^test .* \.\.\. FAILED$/{print r"\t"$2}' <stage log>`; lists in
`integ/root-full-failed.tsv` (167), `integ/desktop-failed.tsv` (8), `integ/slow-failed.tsv` (18). root-lib's 3 are
the same 3 tests as root-full's `unittests` and are counted once.

**root-full (167; suites: `unittests` 3, `tests/class_features` 12, `tests/class_level_progression_2_to_10` 60,
`tests/class_level_progression_11_to_20` 86, `tests/class_levels` 4, `tests/corpus_catalogs` 2):**

| Tests | Count | Guess | Packet | Why |
|---|---|---|---|---|
| `*::multiclass_<class>_level<n>_is_not_promoted_by_this_slice` (class_features 4, 2-10 48, 11-20 50) | 102 | moved pin as meant | C | the casting block now emits `class_chassis.<class>.*` for a multiclass caster |
| `*::<class>_level_21_is_not_promoted_by_this_slice` (class_features 2, 2-10 7, 11-20 36) | 45 | defect | C | rows emitted at level 21, past MAXLEVEL 20 |
| `caster_level_per_casting_class::no_caster_level_is_grounded_above_pf1s_twentieth_level` | 1 | defect | C | same cause |
| `caster_level_per_casting_class::the_two_partial_casters_keep_their_existing_id_and_do_not_gain_the_new_one` | 1 | defect | C | paladin gains a second caster-level row |
| `druid_level_up_grants_every_new_explanation::every_real_druid_explanation_id_survives_the_level_up_filter_...` | 1 | defect | C | the druid level-up filter drops the new rows |
| `caster_level_per_casting_class::a_multiclass_mix_grounds_no_caster_level_at_all` | 1 | moved pin as meant | C | multiclass caster level now emitted |
| `bard_level1_fabricates_no_spell_or_class_feature_math`, `sorcerer_level1_fabricates_no_spell_math`, `wizard_level1_fabricates_no_spell_math`, `wizard_level1_first_level_dc_is_fifteen`, `wizard_spell_save_dcs_track_the_access_ladder`, `multiclass_wizard_still_gains_dc_records_...`, `bard_level4..8_*` (5) | 11 | moved pin as meant | C | new 0-level DC / per-day and class-level rows the contract names |
| `class_casting_tables::converted_table_proof_tests::every_class_with_a_converted_cast_or_known_table_equals_its_hand_table` | 1 | defect | C (with B1's data) | `converted_class_table` ignores the rule's `applies` gate (e.g. `bard#spells_per_day_2` applies from Bard 4); 1936 departures. It also feeds `spellcasting.rs:744` known rows |
| `body_slots::tests::slot_of_counts_over_the_equipment_corpus` (7386 -> 7656 rules) | 1 | moved pin as meant | B1 | regeneration adds item AC lines |
| `conditional_notes::tests::conditional_notes_census_matches_the_package` (Ac 178 -> 188) | 1 | moved pin as meant | B1 | same |
| `race_guide_and_unchained_feats_apply_their_bonuses::twenty_four_of_args_forty_nine_...` | 1 | moved pin as meant | B1 | more feats now move a number |
| `sheet_rule_book_collision_census::book_collisions_with_a_different_converted_value_are_all_on_the_reviewed_list` | 1 | defect (until reviewed) | B1 | a new differing collision across books |

**desktop (8; suite `unittests src/main.rs`):**

| Test | Guess | Packet | Why |
|---|---|---|---|
| `character_hub::tests::no_required_gear_both_twins_read_the_same_loadout` | defect | A1/A2 | headless twin 8, sheet 7 (needsOtherFiles not applied, section 2) |
| `character_hub::tests::enhancement_rows_every_armor_and_shield_offer_reaches_the_sheet_corpus` | defect | base (P0 / e4.7 rename) | `item:shield` resolves to `Shield (Heavy/Steel)`; A3 judged it older than A3, not run on the base |
| `character_hub::tests::worn_vs_carried_every_market_row_resolves_on_the_sheet_corpus` | defect | base (P0 / e4.7) | same |
| `corpus_fixtures::tests::what_a_character_can_hold_leaves_the_fixture_answering_its_own_names` | defect | base (P0 / e4.7) | same |
| `class_feature_feat_bridge::tests::the_served_bridge_population_never_falls_below_its_recorded_floor` | defect | B1 | population fell below 685 |
| `sf_sheet_print::tests::sf_seed_printed_features_equal_the_features_the_converted_records_grant` | defect | B1 | SF-Envoy-3 prints `core:ability:skill_expertise` it is not granted |
| `sf_adapter::tests::the_frontend_starfinder_sheet_fixtures_are_the_adapters_load_responses` | moved pin as meant | B1 | SF-Envoy-3 fixture stale |
| `character_hub::tests::list_class_roster_wire_carries_hit_die_and_skill_ranks_for_every_census_class` | moved pin as meant | A1-A3 | `level-up-fighter6-wire.json` drifted |

**slow (18; root `unittests` 2, `tests/class_levels` 1, desktop `unittests` 13, `tests/market_counts.rs` 1,
`tests/market_price_census.rs` 1):**

| Test | Guess | Packet | Why |
|---|---|---|---|
| `equipment_resolver::tests::the_two_lookups_agree_on_every_catalog_key_but_the_one_pinned_collision` | defect (unattributed) | G or B1 data | no message captured in the log |
| `crb::weapon_tables::class_weapon_proficiency_tests::every_census_class_has_a_known_proficiency_answer` | defect | B1 | diabolist and rivethun_emissary now Unknown at level 1 |
| `multiclass_sheet_line_details::p1_scan_every_class_line_that_speaks_of_a_base_attack_bonus_is_classified` | moved pin as meant | A1/C | new lines speak of base attack |
| `character_custom::tests::armor_class_parts_custom_items_land_in_the_row_and_their_part` | moved pin as meant | A1 (test owner A3) | sums the new base row (16 vs 26); A1 named the filter |
| `character_hub::tests::enhancement_rows_a_bought_sword_goes_in_hand_and_counts_there` | moved pin as meant | A2 | melee 7 not 8 (Q-E1.7-1) |
| `character_hub::tests::no_required_gear_a_shield_is_not_the_melee_number` | moved pin as meant | A2 | same |
| `character_hub::tests::load_saved_character_carries_every_explanation_detail_verbatim` | moved pin as meant (unsure) | A1-C | 220 vs 67 rows; the fixture predates the new rows. Not shown that none is dropped |
| `equipment_catalog::tests::description_coverage_is_pinned_per_book` (lib, market_counts, market_price_census) | moved pin as meant | B1/G | ISG 139 -> 137 |
| `print::blocks::print_pf_blocks::print_pf_blocks_every_class_features_panel_row_prints_its_label_and_value` | moved pin as meant | A1/C | new rows in the panel |
| `print::print_golden::pf1e_letter_{none,math,spellbook,all}` | moved pin as meant | A3/C | page counts (e.g. 15 -> 17) |
| `pf1_adapter::tests::armor_class_parts_sum_to_the_armor_class_for_every_seed_and_probe` | defect | A2 | Aldric's Dodge +1 is in neither dodge nor misc (expected dodge 1) |
| `print::blocks::print_pf_blocks::print_pf_blocks_armor_class_prints_every_part_from_the_engine` | defect | A3 | the AC box still prints 7 labels; 10 + parts = 15, AC 16 |
| `character_hub::tests::worn_vs_carried_a_carried_item_moves_no_number_on_the_sheet` | defect | A2 | a shield in the pack moves a number (bash line for a carried shield) |

**Count by guess (193 failed test lines, one per suite a test fails in; root-lib's 3 not counted again):** moved pin as meant 132, defect 61 (root-full 117 / 50,
desktop 2 / 6, slow 13 / 5). Three stage failures are not tests:

- `package-name-guard`: defect. `string_or_data 0 -> 3`, `package_path_read 0 -> 1`: `pf1_adapter.rs:2071,2102`
  (A2, `STC-47` in assert text), `print_pf_blocks.rs:811` (A3), `ruled_rows.py:22` (F, a `docs/stc/...` path).
- `token-coverage`: moved pin as meant (B1): `data/token_mapping/token-coverage.json` is stale after the regeneration;
  the stage rewrote it in the tree. Not committed (no re-pin in this run); the tree was restored (the fresh copy is
  kept at `integ/token-coverage.fresh.json`).
- `class-census`: moved pin as meant (first guess, A1-C): the `status.md` class-coverage table differs from the fresh
  census; `python3 scripts/gen_class_status_table.py` regenerates it. Which counts moved was not read.

verify.sh also wrote its own event record to `docs/retro/events/stc47-batch1.jsonl` in the tree; it was moved to
`/home/ubuntu/cargo-target/stc47-handoff/batch1/retro/stc47-batch1-verify.jsonl` (this run writes no retro file in
the repo).

## 6. What was not run or not checked

- The desktop crate's integration suites under `apps/desktop/src-tauri/tests/` (for example `old_save_loads_unchanged`):
  the `desktop` stage runs `cargo test` without `--no-fail-fast`, so it stopped after the bin's unit tests failed
  (`grep -c Running verify-logs/desktop.log` -> 1).
- No re-pin and no fix of a failed test (task rule). The first guesses above are from the messages only; none was
  confirmed on the base.
- The comparison gates were not run by hand again after `ruled_rows.py` and the list edit; the full run did run them
  on the final lists and they passed: `ingest-full` `tests/pcg_import_parity.rs` "9 passed; 0 failed", the `desktop`
  stage `pcg_import_parity_desktop_pf_goldielocks ... ok`, the slow tier `..._committed_characters`, `_pf_rogue`,
  `_pf_cleric`, `_pf_paladin ... ok`.
- Not run: `--release`, the ui-smoke run, the operator's file.
