# STC-47 batch 1: triage of the one full run

Branch `stc47/batch1`, head `0f53bbbb23`. Read-only on code: no file in the repo was changed and nothing was re-pinned.
One test was run (section 1.4). Operator answers applied (decisions §7.11): Q1 keep Codex's number where PCGen looks
wrong (ruled rows); Q2 a feat a worn item grants is shown as granted; Q3 the monster and drone files are batch 2.

Shorthand (run from the `stc47-batch1` tree root):

```
D=docs/stc/stc-47-pcgen-import/artifacts/epic_0/difference-table.tsv
M=docs/stc/stc-47-pcgen-import/artifacts/batch_1/after-run-1-mechanism-counts.tsv
H=/home/ubuntu/cargo-target/stc47-handoff/batch1
```

## 0. Headline

| Figure | Value | Command |
|---|---|---|
| Failed test lines | 193 (root-full 167, desktop 8, slow 18) | `wc -l $H/integ/{root-full,desktop,slow}-failed.tsv` |
| Moved pin as meant | 130 | the tables below (117 + 3 + 10) |
| Defect | 63 (50 + 5 + 8) | the tables below |
| Difference rows | 10298 -> 2290 | `awk -F'\t' '!/^#/&&!/^mechanism/{b+=$2;a+=$3} END{print b,a}' $M` |
| Mechanisms closed fully | 25 (550 rows) | `awk -F'\t' '!/^#/&&!/^mechanism/&&$2>0&&$3==0{c++;r+=$2} END{print c,r}' $M` |
| Closed partly | 19 (8902 -> 1105 rows) | same, `$3>0&&$3<$2` |
| Unchanged | 17 (596 rows) | same, `$2>0&&$3==$2` |
| Grew | 8 (250 -> 347 rows) | same, `$2>0&&$3>$2` |
| New | 6 (242 rows) | same, `$2==0` |
| Mechanisms with rows | 50 | same, `$3>0` |

This triage moves 2 tests from the integration report's guesses. It now has 130 moved pins and 63 defects (the
report had 132 and 61):

- `worn_vs_carried_every_market_row_resolves_on_the_sheet_corpus` goes from defect to moved pin. Two Quickdraw
  shields now resolve.
- `description_coverage_is_pinned_per_book` (3 lines) goes from moved pin to defect. ISG lost 2 descriptions, and
  no one has named them.
- `load_saved...verbatim` is now a moved pin with a known cause. `the_two_lookups_agree...` was run here (1.4)
  and is a defect.

Correction to the integration report: the converted-table proof test prints **2016** departures, not 1936
(`grep -o '[0-9]* departures' $H/verify-logs/root-full.log`).

## 1. Every failed test

Re-pin commands. For a pin written in code, edit the assert, then run it through the door:
- root suite: `scripts/run_tests.sh -- cargo test --locked --test <suite> <name>`
- root lib: `scripts/run_tests.sh -- cargo test --locked --lib <name> -- --include-ignored`
- desktop: `scripts/run_tests.sh -- bash -c 'cd apps/desktop/src-tauri && cargo test --locked --bin codex-desktop <name> -- --include-ignored'`

The table names a generator wherever one exists.

### 1.1 root-full (167; `awk -F'\t' '{print $1}' $H/integ/root-full-failed.tsv | sort | uniq -c`)

| Tests | n | Verdict | Packet / change | Re-pin command or defect (cause, file, size) |
|---|---|---|---|---|
| `multiclass_<class>_level<n>_is_not_promoted_by_this_slice` (class_features 4, 2-10 48, 11-20 50) | 102 | moved pin as meant | C: `explain_casting_blocks` gives every held casting class a block, multiclass too (plan F4; C's unit test `a_multiclass_caster_has_a_block_for_each_class`) | Narrow each negative control to ids `casting_key` does not claim, or retire the control. Then run `cargo test --locked --test class_features --test class_level_progression_2_to_10 --test class_level_progression_11_to_20 is_not_promoted_by_this_slice`. **Check first:** the 14 druid multiclass tests also leak `class_chassis.druid.animal_companion.*` (8 ids each). C's code does not emit those, and no source was found. Count: awk over `verify-logs/root-full.log`, section 1.5 |
| `<class>_level_21_is_not_promoted_by_this_slice` (7 classes) | 45 | **defect** | C | `explain_casting_blocks` (`src/rules_core/pilot_compute/spellcasting.rs:697`) never checks class level. At level 21 it emits `class_level`, `caster_level` and `concentration` (45 / 45 / 45 leaked ids). Fix: skip a class whose level is over 20. **S** |
| `no_caster_level_is_grounded_above_pf1s_twentieth_level` | 1 | **defect** | C | same cause ("bard at level 21 ... must ground no caster level"). Same fix |
| `the_two_partial_casters_keep_their_existing_id_and_do_not_gain_the_new_one` | 1 | **defect** | C | "paladin must not gain a duplicate caster-level record". `push` guards on `casting_key`, which does not read the partial caster's own caster-level id, so a second `class_chassis.paladin.caster_level` is pushed. File `spellcasting.rs` (`casting_key` / `push`). **S** |
| `every_real_druid_explanation_id_survives_the_level_up_filter...` | 1 | **defect** | C (consumer `druid.rs` `is_druid_pillar_id`) | the level-up filter drops the new real id `class_chassis.druid.spell_save_dc.spell_level_0`. Add C's prefixes to the druid filter. **S** |
| `every_class_with_a_converted_cast_or_known_table_equals_its_hand_table` | 1 | **defect** | C (B1 data) | `converted_class_table` (`class_casting_tables.rs:98`) ignores a rule's `applies` gate. "bard 1, spell level 2, per day: hand 0 converted 1". 2016 departures. It also feeds the `known` fallback in `explain_casting_blocks`. **M** |
| `a_multiclass_mix_grounds_no_caster_level_at_all` | 1 | moved pin as meant | C, multiclass blocks | invert to "each casting class grounds its own"; `--test class_levels caster_level_per_casting_class` |
| `bard_level1_fabricates...`, `sorcerer_level1_fabricates...`, `wizard_level1_fabricates...`, `wizard_level1_first_level_dc_is_fifteen`, `wizard_spell_save_dcs_track_the_access_ladder`, `multiclass_wizard_still_gains_dc_records...`, `bard_level4..8_*` (5) | 11 | moved pin as meant | C: the new spell-level-0 DC rows and per-day / class-level rows (row-id contract, `class_chassis.<c>.spell_save_dc.spell_level_0`) | add C's ids to each test's allow-list; DC test counts 2 levels at level 1 (0 and 1); `--test class_features` / `--test class_level_progression_2_to_10` |
| `body_slots::tests::slot_of_counts_over_the_equipment_corpus` (7386 -> 7656) | 1 | moved pin as meant | B1 regeneration (item AC lines) | set the pin to 7656; `--lib body_slots` |
| `conditional_notes_census_matches_the_package` (Ac 178 -> 188) | 1 | moved pin as meant | B1 | set Ac 188; `--lib conditional_notes` |
| `twenty_four_of_args_forty_nine_...` (24 -> 26) | 1 | moved pin as meant | B1 (FEAT target resolution) | pin 26; the list names the 2 new ones (Gnome Weapon Focus, Tree Hanger); `--test corpus_catalogs race_guide_and_unchained` |
| `book_collisions_with_a_different_converted_value_are_all_on_the_reviewed_list` | 1 | **defect (until reviewed)** | B1 | the new collision `("equipment", "red_stalker_armor")` across books. Review which book's value wins, then add it to `KNOWN_UNRESOLVED_BOOK_COLLISIONS`. **S** |

root-full: 117 moved, 50 defects.

### 1.2 desktop bin (8; `$H/integ/desktop-failed.tsv`)

| Test | Verdict | Packet / change | Re-pin command or defect |
|---|---|---|---|
| `no_required_gear_both_twins_read_the_same_loadout` | **defect** | A2 / A3 (needsOtherFiles not applied) | The headless twin reads 8 and the sheet reads 7 (ruling Q-E1.7-1: the melee line is BAB + ability + size, with no weapon). `compute_combat_baseline` in `src/rules_core/pilot_compute/combat.rs` / `class_shared_core.rs` still adds the weapon. **M**: this is the fixed path every class test reads, so more pins will move |
| `enhancement_rows_every_armor_and_shield_offer_reaches_the_sheet_corpus` | **defect** | e4.7 fix `95539e54e3` (in base `56714bbbcd`, its own commit says "not yet built") | The sixth "legacy slug" stage of `resolve_catalog_row` (`src/rules_core/equipment_resolver.rs`, `.min_by_key(\|row\| row.key)`) answers the generic `item:shield` with the least of several identities, `Shield (Heavy/Steel)`. Fix: answer only when exactly one identity matches. **S** |
| `corpus_fixtures::...what_a_character_can_hold_leaves_the_fixture_answering_its_own_names` | **defect** | same | same cause (`Some("Shield (Heavy/Steel)")` vs `None`) |
| `worn_vs_carried_every_market_row_resolves_on_the_sheet_corpus` | moved pin as meant | e4.7 sixth stage: legacy slugs resolve | 2 rows now resolve (`Shield (Light/Steel/Quickdraw)`, `(Light/Wooden/Quickdraw)`). Drop them from the expected list after the S fix above. Re-run it to confirm they still resolve to their own record |
| `the_served_bridge_population_never_falls_below_its_recorded_floor` | **defect** | B1 | the bridged population fell below 685. Find the records the regeneration dropped before lowering any floor. **M** |
| `sf_seed_printed_features_equal_the_features_the_converted_records_grant` | **defect** | B1 | SF-Envoy-3 prints `core:ability:skill_expertise`, which it is not granted (`sf_sheet_print.rs:415`). **S** |
| `the_frontend_starfinder_sheet_fixtures_are_the_adapters_load_responses` | moved pin as meant | B1 | `SF_SHEET_FIXTURES_WRITE=1 scripts/run_tests.sh -- bash -c 'cd apps/desktop/src-tauri && cargo test --locked --bin codex-desktop the_frontend_starfinder_sheet_fixtures_are_the_adapters_load_responses'`, **after** the sf_seed defect is fixed |
| `list_class_roster_wire_carries_hit_die_and_skill_ranks_for_every_census_class` | moved pin as meant | A1-A3 new rows | `CODEX_WRITE_F4C_WIRE=1` + the same door command for this test (rewrites `tests/fixtures/desktop_wire/level-up-fighter6-wire.json`) |

desktop: 3 moved, 5 defects. The desktop integration suites (`apps/desktop/src-tauri/tests/`) never ran.

### 1.3 slow (18; `$H/integ/slow-failed.tsv`)

| Test | Verdict | Packet / change | Re-pin command or defect |
|---|---|---|---|
| `equipment_resolver::tests::the_two_lookups_agree_on_every_catalog_key_but_the_one_pinned_collision` | **defect** (run here, 1.4) | e4.7 data / P0 | 29 new cross-book identity collisions (Poison x19, Ioun Stone x7, GOLD, Bolts, Saddle). **S-M** |
| `class_weapon_proficiency_tests::every_census_class_has_a_known_proficiency_answer` | **defect** | B1 | "UNKNOWN class:diabolist / class:rivethun_emissary -- level 1: the converted closure ... grants no weapon proficiency" (`verify-logs/slow.log:90`). The regeneration lost their level-1 proficiency grant. **S-M** |
| `multiclass_sheet_line_details::p1_scan_every_class_line_that_speaks_of_a_base_attack_bonus_is_classified` | moved pin as meant | A1 / C new lines | classify the new lines in the scan's table; `--test class_levels p1_scan` |
| `character_custom::tests::armor_class_parts_custom_items_land_in_the_row_and_their_part` | moved pin as meant | A1 (`defense.armor_class.base` row) | (16, 26): the test adds 10 to parts that now include base 10. Leave `base` out of the sum |
| `enhancement_rows_a_bought_sword_goes_in_hand_and_counts_there` | moved pin as meant | Q-E1.7-1 (A2) | melee 7, not 8 |
| `no_required_gear_a_shield_is_not_the_melee_number` | moved pin as meant | Q-E1.7-1 (A2) | 7, not 8 |
| `load_saved_character_carries_every_explanation_detail_verbatim` | moved pin as meant | A3 (hub-appended part rows) | 220 vs 67. The test's `appended` partition (`character_hub.rs:23399`) does not list A3's new hub rows (`skill.ranks.`, `skill.misc.`, `skill.ability_modifier.`, `skill.armor_check.`, armour line and spell-use rows). Add those prefixes, then check that chassis == engine |
| `equipment_catalog::tests::description_coverage_is_pinned_per_book` (lib, market_counts, market_price_census) | **defect (until named)** | B1 regeneration or the e4.7 names | ISG coverage went from 139 to 137 (`equipment_catalog.rs:1550`). This is a coverage loss, not a gain. Name the 2 rows before re-pinning. **S** |
| `print_pf_blocks_every_class_features_panel_row_prints_its_label_and_value` | moved pin as meant | A1 (`class_chassis.character_level` added to the panel) | add the row to the fixture's expected list |
| `print_golden::pf1e_letter_{none,math,spellbook,all}` | moved pin as meant | A3 / C (more rows, so more pages: none 5 -> 6, ...) | set the page counts in `print/print_golden.rs`. Fix the AC-box defect first, because it changes the same pages |
| `pf1_adapter::tests::armor_class_parts_sum_to_the_armor_class_for_every_seed_and_probe` | **defect** | A3 (reader) | The engine has `defense.armor_class.dodge 1` for Aldric. The adapter's (armor, dex, dodge, misc) reads (4, 1, 0, 0), so `pf1_adapter.rs` does not read the 8th part. **S** |
| `print_pf_blocks_armor_class_prints_every_part_from_the_engine` | **defect** | A3 | The AC box prints 7 labels with no Dodge, so 10 + parts = 15 while AC is 16. File `print/blocks/print_pf_blocks.rs`. **S** |
| `worn_vs_carried_a_carried_item_moves_no_number_on_the_sheet` | **defect** | A2 | A heavy wooden shield in the pack adds `combat.weapon_base_damage.heavywoodenshield` (diff of the test's left/right JSON). The base-damage and damage-total rows are emitted without the bash-line gate that holds back the attack row. The darkwood buckler has the same half line (section 2). File `src/rules_core/damage_total.rs` / `pilot_compute_corpus.rs:832`. **S** |

slow: 10 moved, 8 defects (the two-lookups test is counted as a defect: 1.4).

### 1.4 The one test run here

`CARGO_TARGET_DIR=/home/ubuntu/cargo-target/stc47-b1-triage RUN_TESTS_GUESTS= scripts/run_tests.sh -- cargo test --locked --lib -- --include-ignored rules_core::equipment_resolver::tests::the_two_lookups_agree`
log `$H/triage-logs/two-lookups.log`. Result: exit 101, `0 passed; 1 failed`. Message: "a cross-book identity
collision outside this pinned set means a newly ambiguous id" (`equipment_resolver.rs:1067`). 29 new ids, 0 gone (python set
difference of the left and right lists in the log). The new ids are `Bolts (Bolas/10)`, `GOLD`, 7 `Ioun Stone (...)`,
19 `Poison (...)` and `Saddle (Gorthek)`.

**Verdict: defect.** Batch 1 changed no `data/rules_tables` file and 20 lines of `core_rulebook/_settled/equipment.json`
(`git diff --stat 56714bbbcd HEAD -- data/rules_tables data/corpus`), so the likely source is the e4.7 rename in the
base (P0). This was not run on the base. Owner: e4.7 data / P0. Fix: review each new collision, then disambiguate it or
add it to the pinned set with a reason. **S-M**. The full run had no message for this test because the slow log has no
stdout block for it.

### 1.5 Leaked-id count for the not-promoted tests

`awk '/thread .*is_not_promoted_by_this_slice.*panicked/{t=$2; mc=(t~/multiclass_/)?"MC":"L21"; c=t; sub(/.*::(multiclass_)?/,"",c); sub(/_level.*/,"",c); getline m; n=split(m,a,"id: \""); for(i=2;i<=n;i++){split(a[i],b,"\""); if(index(b[1],"class_chassis." c ".")==1){x=substr(b[1],length("class_chassis." c ".")+1); gsub(/[0-9]+/,"N",x); k[mc" "x]++}}} END{for(i in k)print k[i]"\t"i}' $H/verify-logs/root-full.log`
L21: `caster_level`, `class_level` and `concentration` 45 each, and nothing else. MC: casting ids (`spell_save_dc` 505, `spells_known` 211,
`total_spells_per_day` 173, `class_level` 102, `caster_level` 100, `concentration` 100) plus `animal_companion.*` 14 x 8.

### 1.6 Stage failures that are not tests

| Stage | Verdict | Owner | Action |
|---|---|---|---|
| `package-name-guard` (string_or_data 0 -> 3, package_path_read 0 -> 1) | defect | A2 `pf1_adapter.rs:2071,2102`, A3 `print_pf_blocks.rs:811`, F `ruled_rows.py:22` | take the package name out of the assert text and the path; **S** |
| `token-coverage` FAIL_STALE_ARTIFACT | moved pin as meant | B1 | `cp $H/integ/token-coverage.fresh.json data/token_mapping/token-coverage.json`, or run the stage again; commit |
| `class-census` (status.md table drift) | moved pin as meant (not read which counts moved) | A1-C | `python3 scripts/gen_class_status_table.py`; review the diff |

## 2. The difference table after the run

Per-mechanism counts: `$M` (its header holds the awk). Fully closed (25, 550 rows):
`awk -F'\t' '!/^#/&&!/^mechanism/&&$2>0&&$3==0{print $1}' $M`. They include item-kept-not-carried 120,
level-and-SR 116, racial-spell-like 73, planetouched ability modifiers 71, base-save 24, item- and racial-spell-not-imported
54, vision 22, casting-row-read-value-differs 18, the 6 ruled mechanisms (10 rows now ledger rows), and the rest
listed by that command.

### 2.1 Partly closed and grown: why the rest did not close (sample rows and the dump)

The shape of each remainder: `awk -F'\t' -v m=<mech> '$5==m{x=$2; gsub(/[a-z0-9_@]+\./,"*.",x); print x, ($3=="absent"?"pc-absent":"pc"), ($4=="absent"?"cx-absent":"cx")}' $D | sort | uniq -c`.

| Mechanism | Before -> after | Why the rest stayed (evidence) | Fix, file, owner, size |
|---|---|---|---|
| armour-and-shield-lines-no-engine-row | 536 -> 382 | **375 rows are reader misses** (`awk -F'\t' '$5=="armour-and-shield-lines-no-engine-row"&&$2~/^(armor\|shield)\./&&$4=="absent"' $D \| wc -l`). The engine emits the lines: `defense.armor_total_ac.chainshirt 5 "+5: AC of the worn +1 mithral chain shirt: ..."` (`parity-out/desktop/aegis.rows.tsv`). The reader's `worn_names` uses `detail.strip_prefix("the worn ")`, but the real detail starts with `+5: AC of`. Its unit test row is `"the worn Chain Shirt: +4"`, a shape the emitter never writes. The other 7 are real value differences (max_dex 4, armor_check 2, spell_failure 1) | `split_once("the worn ")` in `apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs:470`, and a unit-test row with the real detail. F. **S**. With the fix, `weapon_key("+1 mithral chain shirt")` = `chain_mithral_shirt` = PCGen's key |
| thrown-weapon-line (**new**, 180) | 0 -> 180 | Was hidden inside weapon-row-names-the-base-weapon. The engine emits a thrown line, but names it after the base record: `combat.weapon_attack_bonus.daggerthrown 7 "...with the equipped Dagger (Thrown):"`. PCGen keys the copy: `weapon.cold_dagger_iron_thrown`. aegis attack is 7 on both sides. 157 non-damage rows | name the thrown line from the copy (`damage_total.rs` thrown line rows / hub `copy_row`). A2. **S**. The 23 `.damage` rows are then Q1 (PCGen drops Strength on a thrown weapon) and become **ruled rows** (operator answer 1) |
| shield-as-a-weapon-line | 147 -> 91 | All 91 are `weapon.buckler_darkwood.*`. A2 ruled no bash with a buckler (CRB "you can't bash someone with a buckler", `pilot_compute_corpus.rs:832`); PCGen prints a bash line | **ruled rows** under Q1 (answer 1): extend `ruled_rows.py`. F. **S**. Separate defect: the engine still emits `combat.weapon_base_damage/damage_total.darkwoodbuckler` (bloodrager dump), a half line (same as 1.3, carried shield) |
| gear-weight-not-read | 1015 -> 131 | 78 rows are mithral or darkwood items that Codex weighs at 2x PCGen (`awk -F'\t' '$5=="gear-weight-not-read"&&$2~/mithral\|darkwood/&&$4!="absent"&&$4==2*$3' $D \| wc -l`). The `.pcg` writes `EQMOD=Material ~ Mithril ~ Armor / Light` with no `WT`, so `modifier_weight_divisor` (`encumbrance.rs:500`) gets no divisor. Of the rest: Dueling Gloves / Spiked Gauntlet 0 vs Codex 0.01-1, winged boots 2 vs 1, alchemist kit 24 vs 5, celestial armour 20 vs 40, natural attacks and SF gear absent | D (import EQMOD map to the material record) or G (the material record's `weight_divisor`). Not traced which. **S-M** |
| weapon-attack-total | 4 -> 39 (grew) | (a) **15 rows**: Bracers of Archery (Greater) adds +12 to every weapon (hunter, marksman, kineticist). The dump shows "Dagger (Base) +12 enhancement or masterwork". The corpus record's `raw_bonus_chains` are TOHIT 4+4+2+2 (two `!PREWEAPONPROF` proficiency chains and two competence chains, each for longbow or shortbow only). They are summed with no target, no prerequisite and no type into `weapon_enhancement_bonus`, which `resolve_weapon_enhancement_modifier` (`damage_total.rs:496`) adds for any weapon. PCGen hunter longbow 20 = 15 + 3 + 2. (b) **10 rows** (shield lines): the shield's armour enhancement is added to its bash attack (aegis 9 vs PCGen 8). (c) two-weapon off-hand (dread kukri -8, drizzt -4). (d) Not attributed: shifter gauntlet (PCGen 10, read 2), pf_Cleric light shield, druid shield +5, cavalier lance, gunslinger pistol, cryptic crossbow, ninja wakizashi | (a) A2 / G: `equipment_effects.rs` or `equipmods.rs`, the producer of `weapon_enhancement_bonus` from bonus chains. **M**. (b) A2 `pilot_compute_corpus.rs`. **S**. (c) see two-weapon below. (d) batch 2 read, **S** |
| two-weapon-penalty-not-in-the-weapon-row (**new**, 24) | 0 -> 24 | PCGen folds the two-weapon penalty into every weapon line. Rogue: PCGen 21/16/11, Codex 23/18/13. Codex keeps separate `combat.weapon_attack_bonus.two_weapon_main_hand/off_hand` rows. A weapon line swung alone has no penalty | **ruled rows** under answer 1 (Codex shows the two-weapon numbers on their own rows). F. **S**. If the operator reads it as PCGen's way: A2, **M** |
| weapon-damage-ability | 8 -> 26 (grew) | per-copy lines now compare off-hand copies. Codex adds full Strength (aegis dagger +3 vs PCGen +1). The engine's own detail says "no input records which hand holds a weapon, so an off-hand weapon's half Strength is not applied". hunter longbow 1d8+6 vs +5: composite rating | A2: the hand of each copy from the equipment set. **M** |
| class-granted-bonus-feats / feat-target-not-resolved / class-granted-proficiency-feats | 102->108, 73->74, 41->41 | **216 import rows** (`awk -F'\t' '$5=="class-granted-proficiency-feats"\|\|(($5=="class-granted-bonus-feats"\|\|$5=="feat-target-not-resolved")&&$6=="import")' $D \| wc -l`). 166 are one Improved Critical (Q2). The sheet already shows them as granted: `feat.granted.improved_critical 1 "granted by the worn Bracers of Falcon's Aim"` in 8 dumps (`grep -l feat.granted.improved_critical parity-out/desktop/*.rows.tsv`). The **import** gate (`crates/codex-ingest/tests/pcg_import_parity.rs`) reads only `chosen.selected_feats`. The F -> A1 request "a pub root-crate function returning granted feats for the import gate" was not applied. The granted row also carries no target (`.crossbow_hand`). 7 sheet rows are crit ranges that wait on the granted Improved Critical | A1: pub fn (granted feats with targets) in `src/rules_core/pilot_compute/class_shared_core.rs` or `feat_pillars.rs`; F reads it. **M**. This is operator answer 2 ("show it as granted"), carried to the import gate |
| item-spell-numbers / per-spell-numbers-no-engine-row | 121->109, 106->98 | Nearly all `cx-absent`: `spell.magicitem.0.levitate.*`, `spell.ringoffeatherfalling.0.featherfall.*`, `spell.class.0.detectgood.*`. The reader `spell_fields` maps `item` to `magicitem` or the item's folded name. PCGen's book is `ringoffeatherfalling` (no `of` split) and `class`. Not confirmed whether the engine emits `spell_use.*` rows for these | F (book names) / C (`spell_use.rs` emits). **S-M**. Read one dump per character first |
| special-ability-no-engine-row | 431 -> 61 | `resistancetocold/fire/electricity/acid` (15), `skilled` 4, `uncannydodge`, `trapfinding`, `standardrage`, `bonusfeats`, `teamworkfeats`, `improvedevasion`, `chancesavior`. Bookkeeping and racial resistance names with no labelled `special_ability` line | A1 (resistances as labelled lines) + F (name map). **S-M** |
| skill-parts-no-engine-row | 4268 -> 51 | 40 are `misc` value differences (both sides hold a value). Their cause is in the skill total (plan §2 claim 1: up to 206). 2 rank, 2 acheck, 4 abmod rows | per cause, batch 2. **M** |
| total-parts-no-engine-row | 522 -> 29 | 25 `misc` value differences (antipaladin Fort misc 6 vs 3: Charisma to saves, already its own mechanism), 4 `dodge` (wilder 3 vs 0) | A1. **S-M** |
| load-and-carried-weight | 290 -> 36 | 31 `carried.weight` differ, most by 0.01-1 lb (the dueling-gloves 0.01 and gauntlet rows above), bloodrager 50.5 vs 54 | follows gear-weight fixes. **S** |
| casting-no-engine-row | 220 -> 21 | known 7, concentration 4, caster level 3, per day 3, dc 3, level 1 (bloodrager, unchained_summoner) | C. **S** |
| casting-total-unattributed (**new**, 19) | 0 -> 19 | 15 of them were casting-row-read-value-differs (renamed). New: bard 1 per day 11 vs 6, sorcerer 1 13 vs 7, paladin `spells.sorcerer.2.per_day` 14 vs 8. PCGen is higher at the lowest level and lower above, which fits a school or bloodline slot plus an item | C. **M**; not attributed |
| armour-check-penalty | 112 -> 14 | drizzt skills 2 higher on PCGen (mithral chainmail penalty), gunslinger 3 vs 6 | G (mithral lessens by 3). **S** |
| armour-class-dexterity-part | 4 -> 4 | drizzt: mithral chainmail max Dex 4 in Codex, PCGen lets 5 through. gunslinger: Codex 4, PCGen 3 | G or A1; not traced. **S** |
| class-speed-bonus | 3 -> 14 (grew) | `move.walk` Codex 20 vs PCGen 30 (antipaladin, bloodrager, kineticist, marksman, medium) and barbarian 30 vs 50. armour-or-load-slows-speed fell 10 -> 1, so these moved here. Several wear mithral medium armour, which counts as light for speed | A1 / G (mithral category for speed; Fast Movement, the converter gap of plan F6). **S-M** |
| weapon-with-no-codex-row | 30 -> 54 (grew) | acid, alchemist's fire, holy water, a second wooden stake, alchemical silver morningstar, a natural slap | A2 (splash weapons) + D. **M** |
| armour-class-total-unattributed | 5 -> 6 | brawler +4, swashbuckler +3, wilder +3 (AC and touch: dodge or class AC bonus) | A1. **S** |
| worn-item-skill-bonus | 25 -> 26 | Perception +3 on many characters (a worn item: eyes of the eagle, not checked) | plan F6. **S-M** |
| natural-attack-as-a-gear-line (**new**, 5), special-ability-row-not-read (**new**, 6), unchained-class-named-apart (**new**, 8) | new | 5 = natural attacks and an amulet listed as gear lines; 6 = `ability.tiefling/aasimar/bomb/monkbonusfeat`; 8 = PCGen keys the unchained class by its parent name, `class.monk` vs `class.unchainedmonk` | F: the import key map for unchained classes (**S**); race-name abilities as ruled or bookkeeping (**S**); natural attacks are not gear (**S**) |

Unchanged (17, 596 rows): `awk -F'\t' '!/^#/&&!/^mechanism/&&$2>0&&$3==$2{print $1,$3}' $M`. These are the monster file
381, the drone 61, class-spell-not-imported 30, starfinder-ability-names 28, combat-maneuver-totals 13,
dragon-disciple 9, uncanny-dodge 7, item armour bonus 6, and small ones.

### 2.2 The 9 unknown-cause mechanisms (plan.md §1: `awk -F'\t' '$7=="T"' /home/ubuntu/cargo-target/stc47-handoff/scan/plan-class.tsv`)

| Mechanism | Rows now | Cause from the dump |
|---|---|---|
| weapon-attack-total | 39 | four causes, in 2.1 (bracers +12: 15 rows, shield bash enhancement: 10, two-weapon off-hand, and 7 not attributed) |
| iterative-attack-read-value-differs | 0 | Its 4 rows were re-filed: pf_Rogue dagger/rapier `attack.1` under weapon-attack-total, vigilante rapier `attack.1` under two-weapon. Cause: PCGen folds the two-weapon penalty into the line (2.1) |
| casting-row-read-value-differs | 0 | renamed to casting-total-unattributed (2.1). Still not attributed |
| spell-only-codex-holds | 4 | The alchemist and investigator hold `curelightwounds`, the arcanist and warpriest `light`. None of the four `.pcg` files has a spell line (`grep -c '^SPELL' <file>.pcg` gives 0) or an item carrying the spell. The importer's `spells_selected` gets one from a default seeding of an empty known or prepared slot. The source line was not traced. D, **S** |
| feat-target-only-codex-holds | 3 | barbarian, fighter and drizzt hold `feat.weaponfocus.longsword` beside their file's target (barbarian `APPLIEDTO:Greataxe`). A default `longsword` target is added to a chooser feat that already has one (`chosen_feat_targets`). Same default-seeding shape as above. D / A1, **S** |
| item-granted-skill-ranks | 1 | pf_Rogue Knowledge (Geography) 14 vs 3: an item that grants skill ranks (a headband's chosen skills) is not modelled. A1 / B1, **S** |
| armour-class-dexterity-part | 4 | drizzt: mithral chainmail cap 4, PCGen allows 5. gunslinger: Codex 4, PCGen 3 (another cap or load). Not settled, **S** |
| starfinder-ability-names | 28 | 19 PCGen-only and 9 Codex-only rows (`awk` on columns 3 and 4). Two shapes: Codex keys the chosen sub-option where PCGen keys the parent (`bypass` vs `bypasscomputers`/`bypassengineering`; `scrounger`, `themeknowledge`); and mechanic features Codex does not import (`combatmaintenance`, `exocortexmods`, `overclocking`, `repairdrone`, ...). F key fold, **S**; the SF class-feature import, **M**, rides the drone chain |
| starfinder-bulk-and-credits | 2 | sf_mechanic bulk 0 vs 1, credits spent 2495502 vs 2072840: price and bulk data of SF items. Not traced, **S** |

## 3. The old E4.7 card's open refuter points, at head `0f53bbbb23`

Sources: `/home/ubuntu/cargo-target/stc47-handoff/B4/e4.7/verify-criterion.json`, `verify-damage.json` (read at
`16eaedd0f1`). The fix commit `95539e54e3` and `d93f1914ec` are ancestors of this head (`git merge-base --is-ancestor 95539e54e3 HEAD`).

| Point | Still true? | Evidence at head |
|---|---|---|
| crit 1 / dmg 4: no green full verify at the card head | **Still true**, in a wider form | the batch's one full run is RESULT FAIL. The e4.7 fix commit says "Not yet built". The item:shield defect (1.2) comes from that unbuilt sixth stage |
| crit 2: potion names with `CODEX_SAMPLE_DIR` never re-measured | **Still true** (not checked here either) | no sample-read log in `$H` or the batch logs |
| crit 3 / dmg 2: hub tests weakened (gauntlet row; flail alias inverted) | **No longer true** | `weapon_copy_name_imported_paladin_names_its_rows_and_print` again finds the `Gauntlet, Spiked` row (`character_hub.rs:24277-24283`). The alias test was renamed to `weapon_copy_name_market_record_prints_its_own_name_or_the_copys` (`:24230`) |
| crit 4 / dmg 6: receipt header and hub-tests.patch stale | **Partly true** | `hub-tests.patch` line 91 now holds only the `-` side of the old loop, so it matches the fix (`d93f1914ec`). The receipt still opens with "Run: B1 ... refuters: not run (build returned declined)", and its B1 "partial" and B2 "declined" status lines stand without a superseded mark (`E4.7_cycle_receipt.md:3,38,57`) |
| crit 5: `rules_tables_package --check`, `gen_settled_corpus --check` unchecked | **Still unchecked by name** | verify.sh has no stage for either (`grep -n 'rules_tables_package\|gen_settled_corpus' scripts/verify.sh` gives no line). `golden_digests` did not fail, and no `data/rules_tables` file changed in batch 1 |
| dmg 1: `alias_base_name` dead but documented | **No longer true** | the function is gone (`grep -rn alias_base_name apps/desktop/src-tauri/src` gives nothing). The settled corpus still has 0 of 7803 records with name == base_item (python walk) |
| dmg 3: legacy ids stop resolving (`item:mug`, `scroll_case`, `sling_bullet`, `studded_leather`) | **Fixed, with a new defect** | `95539e54e3` added the sixth "legacy slug" stage and `a_legacy_item_slug_still_resolves_after_its_record_is_renamed`. That stage's `min_by_key` also answers the generic `item:shield` with `Shield (Heavy/Steel)`, and 2 desktop tests fail (1.2). No test loads a save written before the rename |
| dmg 5: `gen_desktop_fixture_corpus` not run by verify | **Still true** | `grep -c gen_desktop_fixture_corpus scripts/verify.sh` gives 0 |
| dmg 7 (nit): `is_template` scans per row; two predicates differ | **Half true** | the scan is fixed ("reads a key set built once", `95539e54e3`). The catalog-wide vs per-file predicate split was not re-read |
| dmg 8: screen, PDF and sample import unchanged except names | **Still unchecked** | no ui-smoke or sample run in batch 1 (integration report §6) |

## 4. Batch 2 work list, partitioned by file

Tiers follow CLAUDE.md: opus for engine and judgment work, sonnet for well-specified mechanical work, haiku for
re-pins and docs. One writer per file. Re-pins go last, after the defects that move the same pins.

| # | Files (only this packet writes them) | Work | Rows / tests | Tier |
|---|---|---|---|---|
| R1 | `src/rules_core/pilot_compute/spellcasting.rs`, `class_casting_tables.rs`, `spellcasting/spell_use.rs`, `class_druid_shaman.rs` / `druid.rs` filter | Defects: level-21 gate (46 tests); paladin duplicate caster level (1); druid filter prefix (1); `converted_class_table` `applies` gate (1, 2016 departures); find the multiclass-druid animal companion source. Mechanisms: casting-no-engine-row 21, casting-total-unattributed 19, per-spell / item-spell (with F) | 49 tests; 40+ rows | opus |
| R2 | `src/rules_core/pilot_compute/combat.rs`, `class_shared_core.rs`, `feat_pillars.rs` | Defects: headless melee ruling Q-E1.7-1 in `compute_combat_baseline` (1 test, more pins will move); a pub granted-feats-with-targets function for the import gate (Q2, 216 rows with F). Mechanisms: total-parts 29, AC unattributed 6, AC dex part 4, special-ability resistances, worn-item skill 26, item-granted ranks 1 | 1 test; ~280 rows | opus |
| R3 | `src/rules_core/damage_total.rs`, `pilot_compute_corpus.rs`, `equipment_effects.rs` / `equipment_effects/equipmods.rs` | Defects: bonus chains summed as weapon enhancement (bracers +12, 15 rows); shield enhancement in the bash attack (10 rows); base-damage / damage-total rows outside the bash gate (buckler, carried shield, 1 test); thrown line named after the base, not the copy (157 rows). Mechanisms: weapon-damage-ability 26 (hand of each copy), weapon-with-no-codex-row 54 | 1 test; ~260 rows | opus |
| R4 | `src/rules_core/equipment_resolver.rs` | Defect: the sixth stage answers only a unique identity (`item:shield`, 2 tests); then re-pin the market test (1). The 29 new cross-book collisions of `the_two_lookups_agree...` (1): review, then disambiguate or pin | 4 tests | sonnet (opus to review the collisions) |
| R5 | `crates/codex-ingest/src/pcg_import/**` | Defects: default-seeded spell (4 rows) and default `longsword` Focus target (3 rows); material EQMOD to the weight divisor (78 rows, with G); unchained class key (8 rows, or in F) | ~90 rows | opus |
| R6 | `crates/codex-ingest/src/pcgen_import/sheet_rule/**`, `data/sheet_rules/**` (B1, one regeneration) | Defects: diabolist / rivethun_emissary weapon proficiency (1); bridge population under 685 (1); SF-Envoy-3 `skill_expertise` (1); red_stalker_armor collision review (1); ISG description coverage 139 -> 137 (3). Data for item AC / armour-check / mithral (G rows 14 + 3 + 4) | 7 tests | opus |
| R7 | `apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs`, `crates/codex-ingest/tests/pcg_import_parity.rs`, `scripts/oracle_harness/pcg_import_parity/**` (F) | Defect: `worn_names` prefix (375 rows) and a unit-test row with the real detail shape. Reads: granted feats from R2 (216 rows); SF sub-option key fold (28); spell book names (item/per-spell). Ruled rows under answer 1: buckler bash 91, thrown damage 23, two-weapon line 24. `ruled_rows.py:22` path (package guard) | ~750 rows | sonnet, one opus read of the diff |
| R8 | `apps/desktop/src-tauri/src/pf1_adapter.rs`, `print/**`, `character_hub.rs` (A3) | Defects: the adapter reads the Dodge part (1); the AC box prints 8 parts (1); package names in assert text at `pf1_adapter.rs:2071,2102` and `print_pf_blocks.rs:811`. Then re-pin: load_saved partition (1), class-features panel (1), print goldens (4), custom-items AC (1), melee 7 (2) | 11 tests | opus for the defects, haiku for the re-pins |
| R9 | the root test files under `tests/class_features/`, `tests/class_level_progression_*`, `tests/class_levels/`, `tests/corpus_catalogs/`, and the lib pins in `body_slots.rs`, `conditional_notes.rs` | Re-pins after R1 and R6: 102 multiclass controls, 11 casting allow-lists, 1 multiclass caster level, 3 data counts, p1 scan | 118 tests | haiku (sonnet for the multiclass-control rewrite) |
| R10 | generated files (integration step only) | `SF_SHEET_FIXTURES_WRITE=1` (after R6), `CODEX_WRITE_F4C_WIRE=1`, `token-coverage.json`, `python3 scripts/gen_class_status_table.py`, test-inventory render, the difference lists and table | 2 tests, 2 stages | haiku |
| Q3a | monster file (381 rows): E5.2 -> E5.3 -> E5.4 -> E4.13l1. E5.1 is merged | `adapter`, `classcore`, `print`, `data`, `map` per the kanban rows (`kanban.md:51-53,76`). These touch R1, R2 and R8 files, so run the chain serially after those packets merge | 381 rows | opus |
| Q3b | drone file (61 rows): E4.13l2 (E6.4a done) | `map`, `diff` (import + comparison): after R5 and R7 | 61 rows | opus |

Still open with no packet (no cause found): combat-maneuver-totals 13, dragon-disciple 9, uncanny-dodge 7,
item armour bonus 6, antipaladin Charisma 3, class-list-spell 2, starfinder bulk 2, psionic body 1, class-spell-not-imported 30.
Each needs one dump read in batch 2 before it gets a packet.

## 5. What this triage did not check

- No defect fix was tried. Each verdict comes from the failure message, the dump and the code read.
- Not run on the base `56714bbbcd`: whether the 3 item:shield tests and the druid animal-companion leak were already red there.
- The desktop integration suites (`apps/desktop/src-tauri/tests/`) did not run in the full run or here.
- The 7 unattributed weapon-attack rows, casting-total-unattributed, and the class-speed reclassification were read
  from samples only.
- Which record the 2 Quickdraw shields resolve to; which 2 ISG descriptions were lost; which status.md counts moved.
- Whether `spell_use.*` rows exist for the item-spell rows (the reader's book names may be the only gap).
- After the reader fix, how many of the 375 armour-line rows will be value-equal (aegis's 4 fields are equal, per the dump).
