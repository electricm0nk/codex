# Close-out after full run 3 (pin-only)

Tree `/home/ubuntu/workspace/repos/codex/.worktrees/stc47-batch1`, branch `stc47/batch1`. The base was `55dfd37f74`. The re-pin
commit is `04700a151b`, which is pushed. Logs are in `/home/ubuntu/cargo-target/stc47-handoff/batch3/closeout/`. Two corrections are
logged in `retro/closeout-3.jsonl`. I changed no engine, import, converter or screen code, and touched no defect.

## 1. Re-pins (moved pin as meant)

Each of these went green through the door with a name filter (`closeout/{root-pins,root-pins2,desktop-pins,desktop-pins3}.log`). They
also went green in the stage reruns in section 3.

| Test | Old | New | Reason |
|---|---|---|---|
| `equipment_record::container_tests::container_tag_population_*` | (232, 265, 123) | (243, 284, 126) | +11 files, +12 rows and +3 weapon rows come from the newest equipment book (`1766d2d0c5`). +7 rows are `#spell` lines that carry the Container tag (wayfinders x6, gauntlets of the weaponmaster), from regeneration `5ad16d6c2b`. Every file was diffed `eb1d69d4d8` vs HEAD by `python3` (closes exactly). |
| `..._container_capacity_population_*` | (210,132,78) and settled (130,76,54,0) | (221,132,89) and (139,76,63,0) | The same book's 11 CONTAINS records, all unlimited. 9 of them are non-weapon containers: a sash, 3 hollow canes, 4 treasure chests and a scroll case. |
| `..._ammunition_population_*` | (87,77,228,34) | (89,78,243,38) | The same book's bolts and ammunition. The settled-vs-token agreement assert still holds. |
| (the same 3 tests) | names ended in numbers | renamed `*_is_pinned` | The old names stated stale numbers. |
| `feat_prerequisite_enforcement::the_pre_kind_census_is_the_real_one` | total 5259, modelled 4697 | 5419, 4813 | The two newest books' feats (`2a70a072c2`) add 160 clauses: PREABILITY +27, PRECLASS +5, PREMULT +22, PREPROFWITHARMOR +2, PRESKILL +10, PRESTAT +11, PRETEXT +40, PRETOTALAB +15, PREVARGTEQ +26, PREWEAPONPROF +2. These are the run's own left/right maps, summed by `python3`. |
| `equipment_resolver::the_two_lookups_agree_...` | 20 collisions | 31 | The 11 new keys (Bolt x4, Chest x4, Greatclub (Brutally Weighted), Scroll (Planar Adaptation) x2) are all in `data/corpus/adventurers_armory_2` only (`grep -rlF`). This is the same shape as earlier growth of this list. |
| `class_facts_sheet_rules::every_roster_class_prints_only_weapon_records` | (302, 62) | (306, 64) | Cat-O'-Nine-Tails and Machete join the exotic pool, the twin of repin-3's class-facts wire. A card id was removed from the doc and the eprintln. |
| `character_hub::no_required_gear_every_item_stowed_saves_and_computes` | CMD 18 | 19 | Dodge +1 now counts in CMD. The rule (CRB Combat Maneuver Defense) is that dodge bonuses to AC apply to CMD. This is the twin of repin-3's `size_modifiers` CMD 16 -> 17. |
| `character_hub::worn_item_applies_a_derived_armor_reads_its_base` | +6 | +9 | The record's own +3 enhancement, from regeneration `5ad16d6c2b`. This is the twin of repin-3's `worn_vs_carried` 6 -> 9. |
| `character_hub::every_equipmods_row_the_picker_offers_...` | 1894 | 2014 | +120 = 98 + 22 Equipmods files of the two newest books. |
| `character_hub::every_offered_modifier_row_charges_...` | 258 | 356 | +98 = rows of those books with `cost_gp > 0` (94 + 4, by `python3` over `data/corpus/<book>/equipment/equipmods/*.json`). |
| `character_hub::ledger_migration_runs_on_the_adapter_load_...` | (3, 3) | (4, 3) | The imported ranger is the fourth PF starter (`2a6cbac905`). |
| `character_hub::no_required_gear_every_market_weapon_...` | (480, 416, 64) | (529, 464, 65) | The two newest books' weapons. This matches repin-3's `market_counts` Weapons 529. |
| `equipment_catalog::description_coverage_is_pinned_per_book` (3 binaries) | UE 586, ISG 139, total 5414 | UE 565, ISG 136, new pins AA2 193, MTT 63, total 5646 | 24 records lost their only `Special` words, which are use frequencies such as "At will". Regeneration `5ad16d6c2b` moved them onto their own `#spellN` lines. A `python3` prose diff over `eb1d69d4d8..HEAD` finds 24 lost, and all 24 are found on `#spell` lines. The arithmetic: 5414 - 24 + 193 + 63 = 5646. |
| `scripts/verify-baselines.env` | 48727 / 236 | 49100 / 240 | These are the full run's own BASELINE NOTES (`PASS corpus-sweep (49100 records ...)`, `PASS frontend-test (240/240 files)`). |

## 2. Defects left (not touched)

| Test | Cause (guess) | Owner file | Size |
|---|---|---|---|
| `spellcasting::casting_block_tests::a_worn_ring_of_wizardry_doubles_the_base_slots_of_its_level` (root-lib, root-full) | It reads 19 where 13 is expected. The ring now converts (`SPELLCASTMULT`, `5ad16d6c2b`), so the doubling is likely applied twice. Not traced. | `src/rules_core/pilot_compute/spellcasting.rs` / `class_casting_tables.rs` | S-M |
| `multiclass_sheet_line_details::unchained_monk_flurry_in_a_mix_reads_the_total_base_attack_bonus` (root-full) | D4 from repin-3: the mix copies the isolated monk line. The count must be recomputed from the total BAB. | `src/rules_core/pilot_compute/multiclass_fold.rs` + `class_monk.rs` | S |
| `rules_core_equipment_record_via_converter::every_live_corpus_equipment_record_...` (ingest-full) | Bracers of Archery (Greater, Lesser): the converter path holds a weapon enhancement and the token read holds None. A twin disagreement. | the converter (WeaponAttack lines) or `src/rules_core/equipment_record.rs` token read | S |
| `corpus_ingest_diagnostic::every_book_landed_in_rules_tables_is_reported` (desktop) | `adventurers_armory_2` and `melee_tactics_toolbox` are landed but have no `book_status(..)` row. | `apps/desktop/src-tauri/src/corpus_ingest_diagnostic.rs` | S |
| `sf_sheet_print::sf_seed_printed_features_equal_the_features_the_converted_records_grant` (desktop) | D2: `core:ability:skill_expertise` is printed but not granted. | converter / `apps/desktop/src-tauri/src/sf_sheet_print.rs` | S-M |
| `sf_adapter::the_frontend_starfinder_sheet_fixtures_are_the_adapters_load_responses` (desktop) | Blocked by D2: regenerating `SF-Envoy-3.json` now would pin D2. | `.../starfinderSheetFixtures/SF-Envoy-3.json` (regenerate after D2) | XS |
| `feat_skill_bonus_sheet_rules::every_skill_bonus_feat_is_counted` (slow) | **Defect, not a pin** (the integration report had it as unsure). `feat:aquatic_combatant` now resolves to the `melee_tactics_toolbox` record, which sorts before `ultimate_wilderness` (`SheetRulePackage::find`: CRB first, then the lexicographically first book). That record's value is `Text` with no Swim target, because its oracle row `mtt_feats.lst:12` has no BONUS token. The printed rule in both books says +2 Swim, so a character with the feat lost +2 Swim. Answer 1: keep the number. | `data/sheet_rules/melee_tactics_toolbox/feat/aquatic_combatant.json` (converter or a ruled row) or the same-slug resolution | S |
| `market_price_census::{market_prices_are_positive_or_listed, market_price_census}` (desktop integration suites) | P1 from repin-3: 18 rows of the newest book have price 0. These were not rerun here, because the desktop stage again stops after the bin unit tests. | converter price read (`crates/codex-ingest/src/lst_parser/equipment.rs`) or a ruling | M |

## 3. Stage table after the reruns

The reruns ran through the door once each, at `04700a151b`. The command was `bash scripts/verify.sh --local --only <stage>...`, wrapped by
`closeout/rerun.sh`, with stage logs returned as a tar.

| Stage | Result | Command / where |
|---|---|---|
| 48 stages | PASS | full run 3 at `55dfd37f74` (`integ3/verify-text.log`) |
| `root-lib` | FAIL: 1 failed (ring of wizardry) | `rerun.sh four root-lib root-full ingest-full desktop`, guest test-02 |
| `root-full` | FAIL: 7074 passed, 2 failed (ring, monk flurry) | same call |
| `ingest-full` | FAIL: 1927 passed, 1 failed (Bracers twin) | same call |
| `desktop` | FAIL: bin 1440 passed, 3 failed (diagnostic, SF fixture, D2), 234 ignored; integration suites not reached (`Running` lines: 1) | same call |
| `slow` | FAIL: root 99 of 100, desktop 280 of 280 (aquatic combatant) | `rerun.sh slow slow`, guest test-01, 11:16:50Z to 13:43:34Z |

The failed lines were counted with `awk '/^     Running /{r=$2} /^test .* \.\.\. FAILED$/{print r"\t"$2}'` over `closeout/logs-{four,slow}/*.log`.
Before the close-out: 24 lines. After: 8 lines, plus the 2 `market_price_census` lines that were not reached. Door usage before and
after: guest runs went from 768 to 770 and local runs did not change (`closeout/usage-{before,after}.txt`).

## Verdict

**Not green: root-lib, root-full, ingest-full, desktop, slow.** That is 48 of 53 stages green: 48 from the full run and 0 of the 5
rerun here. Every failure left is a defect from section 2. None is a pin.

Not checked: clippy (I added no function signature, and the stage passed in run 3); the desktop integration suites other than by run
3's own separate run; the two oracle pilot tests on a guest.
