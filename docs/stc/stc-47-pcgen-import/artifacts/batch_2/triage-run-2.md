# STC-47 batch 2: triage of full run 2

Branch `stc47/batch1`, head `eb1d69d4d8` (lists and table at `86a0b159d4`). No code was changed. Nothing was re-pinned.
No cargo was run. Every verdict below comes from the logs, the dumps, the table and reading the code. Three Python
checks ran read-only (section 5). `CARGO_TARGET_DIR=/home/ubuntu/cargo-target/stc47-b2-triage` was never created, so
there was nothing to delete (`ls -d` says it does not exist).

Shorthand (run from the `stc47-batch1` tree root):

```
D=docs/stc/stc-47-pcgen-import/artifacts/epic_0/difference-table.tsv
M=docs/stc/stc-47-pcgen-import/artifacts/batch_2/after-run-2-mechanism-counts.tsv
H=/home/ubuntu/cargo-target/stc47-handoff/batch2
rows() { awk -F'\t' -v m="$1" '$5==m' $D; }
```

## 0. Headline

| Figure | Value | Command |
|---|---|---|
| Failed test lines | 39 (root-full 17, ingest 13, desktop 5, slow 4) | `wc -l $H/integ2/{root-full,ingest-full,desktop,slow}-failed.tsv` |
| Moved pin as meant | 32 (2 need a test redesign, 2 carry an operator question) | the tables in section 1 |
| Defect | 7 lines from 3 causes (twin melee path 5, D2 1, D1 1), plus the clippy stage | section 1 |
| Difference rows | 2290 -> 1217 | `awk -F'\t' '!/^#/&&!/^mechanism/{b+=$2;a+=$3} END{print b,a}' $M` |
| Table check | `1217 rows, 45 mechanisms, 17 cards: OK` | `python3 scripts/oracle_harness/check_difference_table.py $D --lists tests/fixtures/pcg_characters --mechanisms docs/stc/stc-47-pcgen-import/artifacts/epic_0/e0.3/mechanisms.tsv --board docs/stc/stc-47-pcgen-import/kanban.md` |
| Mechanisms closed fully | 7 (516 rows) | `awk -F'\t' '!/^#/&&!/^mechanism/&&$2>0&&$3==0{c++;r+=$2} END{print c,r}' $M` |
| Closed partly | 14 (1142 -> 340) | same, `$3>0&&$3<$2` |
| Unchanged | 24 (449 rows) | same, `$2>0&&$3==$2` |
| Grew | 5 (183 -> 225) | same, `$2>0&&$3>$2` |
| New | 2 (203 rows) | same, `$2==0` |
| Ruled ledger rows | 147 (sheet 140, import 7). 137 cite "answer 1" | `awk -F'\t' 'FNR>1{print $5}' scripts/oracle_harness/pcg_import_parity/explained*.tsv \| sort \| uniq -c` |
| Board | 18 of 58 complete | `awk -F'\|' '$2~/[A-Z]/&&$2!~/ID/{gsub(/ /,"",$5);s[$5]++} END{for(k in s)print k,s[k]}' docs/stc/stc-47-pcgen-import/kanban.md` |

Changes from the integration report's guesses:

- **Twin melee defect, cause found.** The corpus path is the wrong one. `pilot_compute_corpus.rs:653` still adds
  `focus_bonus + weapon_training_bonus + nonproficiency_penalty` and the finesse ability. R2 (`23900eee44`) took
  them out of `combat.rs` only. The fixture is Str 16, BAB 1, human, with Weapon Focus (longsword). Hardcoded:
  1 + 3 + 0 = 4, which is the ruling. Corpus: 4 + Weapon Focus 1 = 5.
- **Pilot parity, the new matching dimension.** It is `combat.baseline_melee_attack_bonus`: PCGen 4 and Codex 4. The
  mismatch list is now empty for both pilots. This is outside evidence that ruling Q-E1.7-1 matches PCGen.
  Command: the awk over `dimension_id: "` in `$H/verify-logs/ingest-full.log` (section 1.2).
- **The 64th WeaponSet grant** is `bestiary_3:...racial_traits_pale_stranger` (Pistol family). It came from the
  monster chain's regeneration `17c58c0afb`.
  `diff <(git grep -c '"WeaponSet"' 0f53bbbb23 -- data/sheet_rules | sed 's/^[^:]*://') <(git grep -c '"WeaponSet"' HEAD -- data/sheet_rules | sed 's/^[^:]*://')`
  shows one added file. This is a moved pin.
- **D3 and D4 are moved pins that need a test redesign.** The engine value is right in both.
- **ruled_rows.py is worse than reported.** Run plainly, it now makes 0 ruled rows and would delete all 147.
  The report said it would delete only run 1's 10. `cd scripts/oracle_harness/pcg_import_parity && python3 ruled_rows.py --check`
  prints `explained_desktop.tsv: 0 ruled rows`, `explained.tsv: 0 ruled rows` and exits 1. Cause: the script builds
  ledger rows *from the difference table*, but a ruled row leaves the table once it is a ledger row. So `merged()`
  drops every row whose decision the script owns.
- **New defect, not a test failure: a granted feat is dropped when the same feat is also chosen.** 70 of the 74
  `feat-target-not-resolved` rows are Improved Critical targets from the Bracers of Falcon's Aim. All 10 characters
  with those rows also chose Improved Critical for another weapon (fighter glaive, barbarian greataxe, ...), and none
  of their desktop dumps has a `feat.granted.improved_critical` row. The 12 dumps that do have one all belong to
  characters with no chosen Improved Critical (`grep -l '^feat.granted.improved_critical' $H/parity-out/desktop/*.rows.tsv | wc -l` -> 12).
  The loop is in section 2.1.
- **New conflict, not a test failure: DoD row 1 (G1) cannot pass with the answer-1 ledger rows.**
  `awk -F'\t' 'FNR>1 && $5=="ruled" && $6 !~ /(Q-E1\.7-(2|4|6|8|9|10)|Q-5c)([^0-9a-z]|$)/' scripts/oracle_harness/pcg_import_parity/explained.tsv scripts/oracle_harness/pcg_import_parity/explained_desktop.tsv | awk 'END{print NR}'`
  prints **137**. G1 needs 0 (`acceptance-and-verification.md:53`, E4.13n5). Separately, operator answer 1
  (decisions §7.11) answered a 10-row question: thrown and splash Strength, and domain spells. Batch 2 used it for
  137 rows across 6 mechanisms: shield bash 91, two-weapon 26, psionic 9, casting 8, class-list spell 2,
  bloodrager CL 1. The operator has not ruled on either point.

## 1. Every failed test

Re-pin commands. For a pin written in code, edit the assert, then run it through the door with
`RUN_TESTS_GUESTS= CARGO_TARGET_DIR=<own>`:
- root lib: `scripts/run_tests.sh -- cargo test --locked --lib <name>`
- root suite: `scripts/run_tests.sh -- cargo test --locked --test character_records <name>`
- ingest suite: `scripts/run_tests.sh -- cargo test --locked -p codex-ingest --test <suite> <name>` (add `-- --include-ignored` for slow)
- desktop: `scripts/run_tests.sh -- bash -c 'cd apps/desktop/src-tauri && cargo test --locked --bin codex-desktop <name> -- --include-ignored'`

Ruling Q-E1.7-1 below means: the headless melee line is BAB + Strength + size, with no weapon term (`23900eee44`).

### 1.1 root-full (17; `awk -F'\t' '{print $1}' $H/integ2/root-full-failed.tsv | sort | uniq -c`)

| Tests | n | Verdict | Change | Re-pin |
|---|---|---|---|---|
| `feat_budget::tests::feat_budget_a_line_repeats_only_with_the_same_target_value_gate_and_offer` | 1 | moved pin as meant | R6 `.MOD` dedupe (`d9df1f78c0`). `hunter_teamwork_feats` has 6 lines (bonus0-5), not 12 | aim the test at bonus0-5 in `src/rules_core/feat_budget.rs`; `--lib feat_budget_a_line_repeats` |
| bard (3), cleric (3), inquisitor (5) `*_dispatch_widening_safety_tests::*` | 11 | moved pin as meant | Q-E1.7-1: base value 6 -> 5, 5 -> 4, 2 -> 5, 1 -> 4 (the -4 nonproficiency left the headless line). The class bonus still moves the line by the same amount | set each base value in `class_bard_skald.rs`, `class_cleric.rs`, `class_inquisitor_warpriest.rs`; `--lib dispatch_widening_safety_tests` |
| `race_weapon_proficiency_tests::race_weapon_proficiency_reaches_the_melee_total` | 1 | moved pin as meant (premise gone) | Q-E1.7-1: a race proficiency can no longer reach a line that has no weapon | aim the test at the weapon's own `combat.weapon_attack_bonus.<w>` row (`feat_pillar_and_pool_aggregation.rs`); `--lib race_weapon_proficiency` |
| `tests/character_records`: `computes_baseline_melee_attack_bonus_with_contributors`, `supported_deterministic_pilot_projects_computed_view_model`, `every_small_race_moves_...`, `every_medium_race_is_byte_identical_...` | 4 | moved pin as meant | Q-E1.7-1: 6 -> 5, 5 -> 4. A contributor-list assert also loses Weapon Focus | edit the pins; `--test character_records baseline_melee size_modifiers pilot_view_model` |

### 1.2 ingest-full (13; `$H/integ2/ingest-full-failed.tsv`)

| Tests | n | Verdict | Cause / change | Fix or re-pin |
|---|---|---|---|---|
| `rules_core_pilot_compute_corpus_via_converter.rs`: `matches_the_hardcoded_baseline_exactly...`, `touch_cmb_cmd_and_attack_all_carry_the_size_modifier...`, `a_second_real_weapon_equipped_leaves_the_longswords_number_alone`, `every_catalog_feat_moves_both_compute_paths_identically` (2227 pairs), `a_real_enhancement_attached_to_the_required_longsword_raises_the_melee_attack_bonus` | 5 | **defect** | Twin paths disagree. `CorpusCombatBaseline.melee_attack_bonus` (`src/rules_core/pilot_compute_corpus.rs:638-660`) still adds Weapon Focus, Weapon Training, finesse and the nonproficiency penalty. `combat.rs` no longer does. The sheet row comes from `baseline_attack_rows` (`:981`, no weapon term). But `pf1_adapter.rs:842` and `:1072` fall back to `combat.melee_attack_bonus`, so the wrong value can reach the sheet | Use `base_attack_bonus + strength + size + attack_bonus_delta` at `:653`. Keep the weapon terms on the weapon lines, after checking that no weapon line reads this field (`grep -n melee_attack_bonus` finds 3 uses in the file). **S.** After the fix, 4 of the 5 should pass. `a_real_enhancement...` loses its premise (an enhancement belongs on the weapon line), so aim it at `combat.weapon_attack_bonus.longsword` (moved pin) |
| `fighter_level1_printed_sheet_end_to_end.rs::tabletop_readiness_fighter_level_1...` | 1 | moved pin as meant | Q-E1.7-1, 5 -> 4 | edit `:668`; `--test fighter_level1_printed_sheet_end_to_end` |
| `fighter_pilot_pcgen_parity.rs::full_pipeline_runs_end_to_end_and_finds_one_genuine_attack_bonus_mismatch`, `wizard_pilot_pcgen_parity.rs::full_pipeline_runs_end_to_end_for_the_wizard_pilot_case` | 2 | moved pin as meant (**confirmed**) | 15 matches and 0 mismatches. The new match is `combat.baseline_melee_attack_bonus` 4 = 4 (`grep -F 'expected exactly 14 genuinely matching dimensions' $H/verify-logs/ingest-full.log \| awk` over `dimension_id: "`). The fighter test's name and job ("finds one genuine mismatch") are now false | Pin 15 matches and 0 mismatches. Rename the fighter test after what it now guards. Restore the two `artifacts/oracle_validation/parity_report_*` files or commit their new text (`$H/integ2/oracle-validation-reports.diff`). Slow, so run with `--include-ignored` |
| `oracle_dimension_comparator.rs` (4) | 4 | moved pin as meant | The PCGen side is a hand-written fixture (`agreeing_pcgen_output`) set to melee 6. Codex's selected melee is now 5 | set the fixture melee to 5; `--test oracle_dimension_comparator` |
| `selected_parity_dimensions.rs::supported_deterministic_pilot_yields_selected_dimensions` | 1 | moved pin as meant | `Some(6)` -> `Some(5)` | `--test selected_parity_dimensions` |

### 1.3 desktop (5; `$H/integ2/desktop-failed.tsv`)

| Test | Verdict | Cause / change | Fix or re-pin |
|---|---|---|---|
| `character_hub::tests::weapon_damage_total_and_range_of_a_second_weapon`, `..._holds_weapon_specialization_for_its_weapon` | moved pin as meant, **with an operator question** | R3/R8 (`21d3b50073`, `83d3658e5d`) read a copy's hand from its held slot. A Dagger bought `EquippedActive` beside a Longsword in the main hand has no recorded hand, so it is the off hand: +2 (half of Str +4). This follows batch-1's plan ("the hand of each copy") and closed the off-hand melee rows of `weapon-damage-ability`: 14 run-1 rows are gone (`rows weapon-damage-ability` at 42828530df vs now). **Question:** the two-weapon ruling says "a weapon swung alone has no penalty", and the attack line follows it. The damage line now halves Strength for the same swing. Both lines should read one rule | If off hand stays: pin 4 and `1d4+4` (`character_hub.rs:15884`, `:15957`). If a weapon line swung alone gets full Strength: half Strength moves to the two-weapon off-hand rows only (damage_total.rs, **S**), and those 14 rows become ruled rows |
| `class_facts::tests::class_facts_wire_for_every_roster_class_matches_the_committed_artifact` | moved pin as meant (generated) | not read what drifted. Likely the class records regenerated by R6 or E5.x | `CODEX_WRITE_F6A_WIRE=1` + the desktop door for this test. Read the diff of `tests/fixtures/desktop_wire/class-facts-wire.json` before committing it |
| `sf_adapter::tests::the_frontend_starfinder_sheet_fixtures_are_the_adapters_load_responses` | moved pin, **after D2** | the rewrite would pin D2 | `SF_SHEET_FIXTURES_WRITE=1` + the desktop door, after D2 |
| `sf_sheet_print::tests::sf_seed_printed_features_equal_the_features_the_converted_records_grant` | **defect (D2)** | SF-Envoy-3 prints `core:ability:skill_expertise`, but its converted records do not grant it (`src/sf_sheet_print.rs:415`). Open since batch 1 | R6 converter, or the print's grant source. **S** |

### 1.4 slow (4; `$H/integ2/slow-failed.tsv`)

| Test | Verdict | Cause | Fix or re-pin |
|---|---|---|---|
| `crb::weapon_tables::class_weapon_proficiency_tests::every_census_class_has_a_known_proficiency_answer` | **defect (D1)** | diabolist and rivethun_emissary have no closure-complete attestation at level 1. The class JSON has not changed since the base (repin.md D1). Open since batch 1 | R6: the attestation in the grant closure. **S-M** |
| `multiclass_sheet_line_details::p1_scan_every_class_line_that_speaks_of_a_base_attack_bonus_is_classified` | moved pin as meant (test redesign) | E4.2 / the operator's "no unsupported mix" (STC-45 §9): an unchained monk now joins a mix, so `READS_CHARACTER_BAB_CLASS_CANNOT_JOIN_A_MIX` no longer holds | Replace the refusal assert with one that the unchained monk 6 + fighter 2 line computes with each class's BAB. **S.** If that line is wrong, it is a defect of E4.2 |
| `sheet_rule_convert_gate.rs::no_fifth_multi_label_weapon_set_family_appears_silently` | moved pin as meant (**confirmed**) | 63 -> 64. The new grant is Pale Stranger's Pistol set (monster chain `17c58c0afb`) | Set 64 at `:361` and update the doc comment's "63". The run stopped at the first assert, so the 27 member sets and the 3 multi-label families are not known yet. `-p codex-ingest --test sheet_rule_convert_gate no_fifth -- --include-ignored` |
| `character_hub::tests::load_saved_character_carries_every_explanation_detail_verbatim` | moved pin as meant (test redesign, D3) | Flat-footed AC is 17 on load: Uncanny Dodge comes from the held set (`a9121b7e3e`), which is right for a Rogue 11. The test's reference (`compute_pilot_with_corpus`, no held set) says 14 | Build the reference through the same held-set path. **S** |

### 1.5 Stage failure that is not a test

| Stage | Verdict | Fix |
|---|---|---|
| `clippy` (desktop `type_complexity`, `apps/desktop/src-tauri/src/pcg_sample_dir_import.rs:83`, `import_oracle_sample`, drone chain `a984f151ae`) | defect | a `type` alias for the return type. **S** |

Count: moved pin as meant: 17 + 8 (ingest) + 4 (desktop) + 3 (slow) = 32. Defect: 5 + 1 + 1 = 7 test lines, plus
clippy.

## 2. The difference table after run 2

### 2.1 Partly closed, unchanged and grown: why the rest is open (from sample rows and the dump)

Shape of a remainder: `awk -F'\t' -v m=<mech> '$5==m{x=$2; gsub(/[a-z0-9_@]+\./,"*.",x); print x,$6,($3=="absent"?"pc-absent":"pc"),($4=="absent"?"cx-absent":"cx")}' $D | sort | uniq -c`.

| Mechanism (run1 -> run2) | Why the rest is open | Owner file, size |
|---|---|---|
| creature-race-not-on-the-sheet (0 -> 198, new) | The sheet holds the dragon's class levels but not the creature race. Rows by family (`awk -F'\t' '$5=="creature-race-not-on-the-sheet"{x=$2;sub(/\..*/,"",x);print x}' $D \| sort \| uniq -c`): spell 52, skill 41, weapon 30, spells 19, ability 19, stat 12, save 6, ac 6, plus 13 single rows. The 71 spell rows were not read one by one | engine scores, size, natural armour and natural attacks from the creature record; SR, DR and fly speed lines; then the spell rows. **L** (long pole). E4.13l1 forbids ruled rows |
| item-spell-numbers (109 -> 113, grew) | All `cx-absent`: `times`, `timeunit`, `casterlevel`, `dc` of item spells (`spell.magicitem.0.levitate.*`, `spell.ringoffeatherfalling.0.featherfall.*`). The engine emits no per-spell use row for an item spell. At-will `SPELLS` on items are not converted (mid-merge §3) | R6 at-will `SPELLS` + R1 `spell_use.rs` rows + R7 book names. **L** |
| per-spell-numbers-no-engine-row (98 -> 92) | wizard 51 (`spell.knownspells.0.<cantrip>.*`: the cantrips, see class-spell-not-imported), medium 10, rogue 8, inquisitor 7, pf_Paladin 5: class spell-like abilities with no `spell_use` row | R1 emitter + R7. **M-L** |
| feat-target-not-resolved (74 -> 74) | **70 are one defect** (section 0): `granted_feats` drops the bracers' Improved Critical when the feat is also chosen. The loop: `for c in $(awk -F'\t' '$5=="feat-target-not-resolved"&&$2~/improvedcritical/{print $1}' $D \| sort -u); do ...` (each has a chosen IC target and 0 granted rows). The other 4: gunslinger Rapid Reload (pistol), psion Expanded Knowledge, sf_mechanic Skill Focus, shifter Improved Natural Attack | R2 `class_shared_core.rs` `granted_feats` / `held_record_rows`: merge the grant's targets into a feat that is already held. **S.** The 4: R5, **S** each |
| drone-file-refused (61 -> 61) | The drone chain imports a companion through its master on the desktop. The root comparison still reads `sf_mechanic_drone.pcg` alone, and that read is refused by name | R7: read the drone file through its master in both comparisons. Check that the engine emits the drone's stat rows. **M** |
| gear-weight-not-read (131 -> 61) | 37 value rows, 23 `cx-absent` (19 sf_mechanic SF gear, 4 sf_soldier), 1 `pc-absent`. 13 are mithral/darkwood at 2x (`awk -F'\t' '$5=="gear-weight-not-read"&&$2~/mithral\|darkwood/&&$4!="absent"&&$4==2*$3' $D \| wc -l`). Also winged boots 2 vs 1, alchemist kit 24 vs 5, dueling gloves 0 vs 0.01 | R5 EQMOD material divisor; SF gear weights in the import. **M** |
| special-ability-no-engine-row (61 -> 56) | resistances to cold/fire/electricity 11, `skilled` 4, rage/standardrage, trapfinding, bonusfeats, chancesavior (E4.13n4's record) | R2 labelled resistance lines (R6 grant edges, mid-merge §3); R7 bookkeeping names. **S-M** |
| weapon-with-no-codex-row (54 -> 54) | splash weapons (acid, alchemist's fire, holy water) and the rest from batch 1 | R3 splash weapon lines + R5. **M** |
| skill-parts-no-engine-row (51 -> 51) | 40 `misc` value rows. Mostly Perception +3 from the bracers (`ability` line of a worn item not folded, unowned §12) | R2 fold of worn `ability` lines. **M** |
| weapon-attack-total (39 -> 50, grew) | The 4 causes in unowned §10 are still open: bracers TOHIT chains summed as enhancement (15), shield enhancement on the bash plus bash nonproficiency (10), two-weapon iteratives read half with the penalty (12), Falcon's Aim ranged +1 (2). The 11 new rows are thrown lines that now match by name and differ by value (kineticist `cold_dagger_iron_thrown.attack.2` 9 vs 10) | R6 WEAPONPROF scopes; R2 shield-bash proficiency; R7 iterative read; R3 shield enhancement. **M** |
| thrown-weapon-line (180 -> 24) | pf_Paladin 16 and pf_Rogue 8: second copies `stake_thrown_wood#2`, `dagger_thrown#2` are `cx-absent`. The copy line exists for #1 only | R3 `damage_total.rs` thrown line per copy. **S** |
| weapon-line-parts-no-engine-row (3 -> 23) | 23 `weapon.<x>_thrown.basedamage` `cx-absent`: the thrown line has no base-damage part row | R3 or R7, **S** |
| weapon-damage-ability (26 -> 32) | 23 are thrown damage (`awk -F'\t' '$5=="weapon-damage-ability"&&$2~/thrown/' $D \| wc -l`): PCGen drops Strength on a thrown dagger, Codex adds it. They are the rows answer 1 was asked about, now renamed out of `thrown-weapon-line`, so the ruling no longer reaches them. Others: composite longbow rating (hunter, marksman), sorcerer greatsword, spiked gauntlet, oil flask | ruled_rows.tsv: scope the thrown ruling to `weapon\..*_thrown\.damage` under weapon-damage-ability (R7, **S**). The rest: R3, **S-M** |
| class-spell-not-imported (30 -> 22) | wizard 20 cantrips (Codex's view does not hold the 0-level list, unowned §9b); psion Detect Psionics (`KNOWNSPELLS`, R6); pf_goldielocks Heal (monster) | R7 cantrips (**S**), R6 KNOWNSPELLS (**M**) |
| total-parts-no-engine-row (29 -> 26) | 22 `attack.ranged.misc` (bracers ranged +1), 4 `ac.dodge` (class AC bonus not in AC parts) | R6 TOHIT.Ranged + R2 fold; R2/R3 AC parts. **S-M** |
| baseline-attack-figure (23 -> 23) | every row is `attack.ranged` 1 lower in Codex: the bracers' ranged +1 | same as above. **S** after the fold |
| casting-total-unattributed (19 -> 19) | Ring of Wizardry 6, arcanist per-day table 4, wizard specialist slot 2 (operator question), hunter known 5, druid 0 per-day 1 (not attributed), vitalist 0 known 1 | R1 (+ R6 for KNOWNSPELLS). **M** |
| armour-and-shield-lines (382 -> 10) | oracle Celestial Armor 6 (the `.COPY=` record lost its EQMOD, unowned §4a); drizzt mithral max Dex and check 2; gunslinger 2; fighter max_dex 5 vs 1 | R6 + `data/corpus/**` (lead grant). **M** |
| class-granted-bonus-feats (108 -> 8) | 7 crit ranges. **5 keen + Improved Critical** (dread, samurai, slayer, swashbuckler, fighter): PCGen stacks them, which CRB Improved Critical forbids, so these are answer-1 candidates. **2** (cryptic light crossbow 17-20 vs 19-20, marksman longbow) wait on the granted IC defect above. Plus alchemist Brew Potion | ruled rows (after the operator rules on answer 1's reach) + R2. **S** |
| class-granted-proficiency-feats (41 -> 5) | 5 `feat.martialweaponproficiency` import rows (aegis, dread, psychic_warrior, samurai, tactician). Not read | R7/R2, **S** |
| combat-maneuver-totals 13, dragon-disciple 9, armour-class-misc 8, AC-total-unattributed 6, AC-dex 4, armour-check-penalty 14, class-speed 14, worn-item-skill 26, armour-or-shield-bonus 6, psionic body 1, natural armour 3 (all unchanged) | Attributed in unowned.md §1-§8 and §12, listed in mid-merge §3 "Items left", and not done in batch 2 | R2 (+ call lines in R3's file), R6. **S-M** each |
| starfinder-ability-names (28 -> 15) | 15 mechanic class features Codex does not import (`combatmaintenance`, `overclocking`, `repairdrone`, ...) | R5 SF class-feature import. **M** |
| second-copy-of-a-weapon (16 -> 13) | pf_Rogue `dagger#2` absent (8); monk/unchained_monk kama #2, soulknife, gunslinger pistol #2: off-hand values | R3/R7. **S-M** |
| special-ability-row-not-read (6 -> 7) | `bomb` (row family), tiefling/aasimar, monkbonusfeat, scribescroll | R7 reader map. **S** |
| natural-attack-as-a-gear-line (5 -> 3), feat-only-codex-holds (0 -> 5, new), spell-only 4, feat-target-only 3 | natural attacks as gear; Extra Bombs "granted by Brew Potion" (wrong `via`, unowned side finding); default-seeded spells and targets | R7 / R2 / R5. **S** each |

### 2.2 Ruled rows under operator answer 1

The ledger holds 137 rows that cite "answer 1, decisions.md §7.11". By mechanism, from `ruled_rows.tsv`:
shield-as-a-weapon-line 91, two-weapon-penalty-not-in-the-weapon-row 26, psionic-manifesting-numbers 9,
casting-no-engine-row 8 (paladin/ranger before 4th, bloodrager, witch -1), class-list-spell-codex-lacks 2,
casting-total-unattributed 1 (bloodrager CL). The report's split: 91 + 26 + 9 + 8 + 2 + 1 = 137.

Rows that fit answer 1 but are not ruled yet:
- the 23 thrown `.damage` rows now under weapon-damage-ability (the question answer 1 actually answered);
- 5 keen + Improved Critical crit rows;
- ninja and shifter two-weapon rows (2; unowned §10, after the iterative read fix);
- wizard specialist slot (2): an operator question, not answer 1.

**Two points need an operator ruling before E4.13n5 or E4.13 can close.** (a) Answer 1 was given for a 10-row
question. Does it reach the other 127 rows (shield bash, two-weapon, psionic, casting)? (b) The G1 check at
`acceptance-and-verification.md:53`, and E4.13n5's acceptance, allow only Q-E1.7-2/4/6/8/9/10 and Q-5c. Either add
`answer 1, decisions.md §7.11` to that regex in both places, or give the answer-1 rows their own Q id.

## 3. The board: the 40 cards not complete

The rule (decisions §7.11): a card is complete when every mechanism it owns has 0 rows or only ruled rows, **and**
the full suite is green. Rows per card:
`awk -F'\t' 'NR==FNR{if(FNR>1)c[$1]=$2;next} FNR>1{n[c[$5]]++} END{for(k in n)print k"\t"n[k]}' docs/stc/stc-47-pcgen-import/artifacts/epic_0/e0.3/mechanisms.tsv $D | sort`.

### 3.1 Can close once the suite is green (and the named check is run)

| Card | Mechanism rows | Acceptance on this branch |
|---|---|---|
| E4.2 | none | Its receipt says `Status: complete` (`artifacts/epic_4/E4.2_cycle_receipt.md`), but the board row still says `todo`. That is board drift: correct the row. D4's re-pin touches its test |
| E4.7 | none | `python3 -I scripts/equipment_name_census.py --out-dir <tmp> --pcgen-data "$PCGEN_CORPUS_ROOT"` prints `list (a): 0 rows of 8119` (run here). The receipt's 4 hub tests were fixed (batch-1 triage §3). **Still to run:** `rules_tables_package --check`, `gen_settled_corpus --check`, the local potion sample |
| E4.8 | none | The same run lists `matched to its base=0`. `item-kept-not-carried` has 0 rows. `python3 -m unittest scripts/tests/test_equipment_name_census.py`: 9 tests OK. **Still to do:** commit the census at `artifacts/epic_4/e4.8/` and run `--check` against it. S |
| E4.13i | none | its run-1 mechanisms (planetouched, racial spell-like, vision) have 0 rows |
| E4.13n2 | none | The receipt's one remainder (`skillRows` in `CharacterSheet.tsx`) is applied (`grep -n skillRows apps/desktop/src/characterHub/CharacterSheet.tsx` -> lines 172 and 532) |
| E5.2 | none | Its awk now prints 10, not 9, because E5.3 added a row. The tests exist in `pf1_adapter.rs`. Close it under E5.3's form, and say so in the receipt |
| E5.3 | none | the awk prints 10; `grep -c 'waits on the operator'` prints 0; `tabled_caster` was not in run 2's desktop failures |
| E5.4 | none | `a_great_wyrm_gold_dragon_imports_with_its_race_kit_and_caster_level` exists (`crates/codex-ingest/tests/pcg_import_monster_race.rs`) and was not among the 13 ingest failures |
| E5.1 | none | Receipt is `partial`: refuters, its UI smoke row, and a name-gate ruling on a Starfinder file name. Closes once those three are done |

### 3.2 Cannot close, with the reason

| Card | Rows left | Reason |
|---|---|---|
| E4.13b | 51 | skill-parts misc (bracers fold) |
| E4.13c | 26 | ranged misc and AC dodge |
| E4.13d | 31 | Celestial Armor, mithral, check penalty, item AC bonus |
| E4.13e | 97 | gear weight 61, load 36 |
| E4.13f | 89 | weapon-attack-total 50, line parts 23, base-weapon names 16 |
| E4.13g | 151 | granted-IC defect 70 + 4, special abilities 56, feats 21. Chance Savior is still a row |
| E4.13h | 122 | per-spell 92, class spells 22, casting 4, spell-only 4 |
| E4.13j | 61 | CMD/AC parts, worn-item skill, natural armour |
| E4.13k | 24 | class speed 14, dragon disciple 9, psionic body 1 |
| E4.13l1 | 198 | creature race on the sheet. No ruled row allowed. Also needs E4.4's `STILL_REFUSED` test, which does not exist |
| E4.13l2 | 61 | the comparison still reads the drone alone. Needs E4.4's test and the "drone with no mechanic" Import Errors test |
| E4.13m | 17 | SF class features 15, bulk/credits 2 |
| E4.13n1 | 23 | every row is the bracers' ranged +1 |
| E4.13n4 | (1 row under E4.13g) | `pf_Paladin ability.chancesavior` is still listed. No trait record in `data/` (`git grep -il 'chance_savior' HEAD -- data/` finds nothing) |
| E4.13n5 | 0 own rows | the G1/E4.13n5 awk prints 137, not 0 (section 2.2) |
| E4.13o | 99 | weapon-damage-ability 32, splash weapons 54, second copies 13 |
| E4.13p | 113 | item spell numbers |
| E4.13q | 1 | psionic-manifesting-numbers: 1 row left, not read |
| E4.13 | 53 own + all | thrown 24, casting-unattributed 19, row-not-read 7, natural attacks 3; plus every card above; plus G1 |
| E4.4 | — | No work on the branch: `every_committed_character_imports_with_no_import_errors` and `STILL_REFUSED` are not in `src`, `apps`, `crates` or `scripts` (`git grep -l -F`). **L**, plan step first |
| E4.5 | — | no `import_report_` test. After E4.4. **M** |
| E4.6 | — | no `pcg_import_notes` test. After E4.4. **M** |
| E4.11 | — | no `the_two_new_books_items_resolve` test, and no Armory 2 or Toolbox data. **M** |
| E4.12 | — | no starter-seed test for the drow ranger; `grep -qi 'starter character' docs/governance/ogl-pi-blacklist.md` fails. **M** |
| E5.MC, E4.MC, E7.1-E7.5 | — | gates after the cards above. `monster_class_census.py --check` was not run here (it needs `--tsv`) |

## 4. Batch 3 work list, partitioned by file

One writer per file. Tiers follow CLAUDE.md: opus for engine and judgment work, sonnet for well-specified mechanical
work, haiku for re-pins and generated files. Re-pins go last, after the defects that move the same pins. Row figures
are upper bounds: a row closes only when the new value equals PCGen's.

| # | Files (only this packet writes them) | Defects / work | Rows (upper bound) / tests | Tier |
|---|---|---|---|---|
| P1 | `src/rules_core/pilot_compute_corpus.rs`, `src/rules_core/damage_total.rs` | **Twin melee defect** (`:653`, 5 tests, S). Call lines for P2's CMD/AC functions. Shield enhancement off the bash attack. Thrown line per copy (#2) and its base-damage part. Splash weapon lines | 5 tests; 24 + 23 + 10 + ~54 | opus |
| P2 | `src/rules_core/pilot_compute/class_shared_core.rs`, `combat.rs`, `feat_pillar_and_pool_aggregation.rs`, `feat_effects.rs`, `feat_skill_bonus_sheet_rules.rs`, `class_monk.rs` | **granted_feats merge** (70 + 2 crit rows, S). CMD/AC parts and monk CMB (unowned §1: 13 + 8 + 6 + 4). Dragon Disciple boost 9. Psionic Body 1. Shield bash as a martial weapon (3). Fold worn `ability` lines into skills and the ranged attack (with P3: 20 + 22 + 23 + 2). Class speed 14. Resistance lines 11. Re-aim `race_weapon_proficiency_reaches_the_melee_total` | ~200 rows; 1 test | opus |
| P3 | `crates/codex-ingest/src/pcgen_import/sheet_rule/**`, `data/sheet_rules/**` (one regeneration); `lst_parser/equipment.rs` + `data/corpus/**` **only with the lead's grant** | **D1** (1 test, S-M). **D2** (1 test, S). `TOHIT.Ranged/Melee` (S). Bracers `WEAPONPROF` scopes (15). Class `KNOWNSPELLS:<name>` (6). At-will item `SPELLS` and Ring of Wizardry `SPELLCASTMULT` (with P4). Celestial Armor `.COPY=` (9) | 2 tests; ~30 + the spell rows with P4 | opus |
| P4 | `src/rules_core/pilot_compute/spellcasting.rs`, `class_casting_tables.rs`, `spellcasting/spell_use.rs`, `class_wizard_prepared_spellbook.rs`, arcanist file, `class_occult_and_psionic.rs` | Per-spell `spell_use` rows for item spells and class spell-like abilities (113 + 92). Ring of Wizardry doubling (6). Arcanist per-day table (4). Druid 0 (1). Unchained summoner concentration/level (2). The psionic row (1) | ~220 rows | opus. **L**: the largest bulk after the monster file |
| P5 | `crates/codex-ingest/src/pcg_import/**` | Gear weights (EQMOD material divisor 13, SF gear 23, the rest 25). SF mechanic class features (15). Extra Bombs `via`, default-seeded spells and targets (12). Rapid Reload, Expanded Knowledge, Skill Focus, Improved Natural Attack targets (4). Martial weapon proficiency (5) | ~95 rows | opus |
| P6 | `apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs`, `crates/codex-ingest/tests/pcg_import_parity.rs`, `scripts/oracle_harness/pcg_import_parity/**` | **ruled_rows.py defect** (S): build ledger rows from the dump's raw differences, or keep owned rows that the new lists do not contradict, plus a unit test that a second run keeps them. Two-weapon iterative read (12). Drone read through its master (61). Wizard cantrips in the Codex view (20). `bomb_*`, race and bookkeeping names (7). Natural attacks not gear (3). SF name fold. The thrown-damage ruling scoped to weapon-damage-ability (23). Item spell book names (with P4) | ~130 rows + the ledger | sonnet, one opus read of the diff |
| P7 | `apps/desktop/src-tauri/src/character_hub.rs`, `pf1_adapter.rs`, `pcg_sample_dir_import.rs`, `print/**` | clippy alias (S). D3 test redesign (S). The 2 dagger pins once the hand question is answered. The creature-race sheet lines (with P8) | 3 tests, 1 stage | opus (defects), haiku (pins) |
| P8 (chain, after P2 and P7 merge) | creature-race engine path (a new file under `src/rules_core/pilot_compute/`, plus call lines that P2 and P7 hand over) | Apply the creature race's ability scores, size, natural armour, natural attacks, senses, DR, SR and fly speed. Then read the 71 spell rows. Shares files with P2 and P7, so it runs serially | 198 rows | opus. **L** |
| P9 | re-pin files: `feat_budget.rs`, `class_bard_skald.rs`, `class_cleric.rs`, `class_inquisitor_warpriest.rs`, `tests/character_records/*`, the 5 ingest test files, `tests/class_levels/multiclass_sheet_line_details.rs`, `sheet_rule_convert_gate.rs` | the 28 re-pins in section 1, after P1-P3 | 28 tests | haiku (sonnet for D4's redesign) |
| P10 | generated, integration step only | `CODEX_WRITE_F6A_WIRE=1`; `SF_SHEET_FIXTURES_WRITE=1` after D2; test inventory; the lists, table, `ruled_rows.py` (fixed); the oracle-validation reports | 2 tests | haiku |
| L1 | lead and operator | Rule on answer 1's reach and fix the G1/E4.13n5 regex (section 2.2). The wizard specialist slot. The dagger hand question (1.3). Correct the E4.2 board row. Grant the `data/corpus` write for Celestial Armor | — | lead |
| F1 | the feature cards with no rows: E4.4 (L, plan first), E4.5, E4.6, E4.11, E4.12, E4.13n4 (S) | Work these files: `character_hub.rs` import loop (it collides with P7, so it runs after P7), `LoadCharacterScreen.tsx`, `pcg_import/map.rs` notes (it collides with P5), book data, starter seed | not row work | opus |

### 4.1 Is one more batch enough?

**Not for 0 rows, and not for every card.**

- **Rows.** P1-P6 together name about 700 rows as upper bounds. This is an estimate summed from the table above,
  not measured. The monster file (198, P8) and the spell rows (205, P4) are new engine features. Batch 2 cut
  1073 rows (2290 -> 1217) with 8 packets and two chains. Even if batch 3 matched that, at least the creature race
  or the spell-use remainder would be left.
- **Green full run.** This is in reach for batch 3, but not certain. Today's 7 defect lines come from 3 causes, all
  S or S-M, plus 28 re-pins. But every engine packet above moves pins again, and run 2 still went from 193 to
  39 failures, not to 0. One full run takes about 7.1 h (25624 s), so a second full run inside the batch is
  affordable and likely needed.
- **0 unowned rows.** By the checker this is already met: every row has a mechanism and a card
  (`check_difference_table.py` OK). By cause, these are still not attributed: druid 0 per-day, SF bulk and credits,
  dread/rogue stealth +5, Disable Device, the 3 Perform rows, the 5 martial-proficiency import rows, and the 71
  monster spell rows. One read pass in batch 3 is enough for those.
- **The long pole** is E4.13l1, the creature race on the sheet: 198 rows, no ruled escape, and a serial chain after
  P2 and P7. Close behind it: E4.4 (the import-errors loop, L, unstarted). E4.5, E4.6, E4.12, E4.13l1 and E4.13l2
  all depend on E4.4's acceptance, and no row count shows that.
- **Honest estimate (not measured):** batch 3 can reach a green full run and cut rows to roughly 400-500. Rows to 0
  and every card complete needs a batch 4 (creature race, spell use, the E4.4-E4.12 feature cards), plus the
  operator's two rulings in section 2.2.

## 5. Checks run here, and what was not checked

Run (read-only, no tree change; `git status --porcelain` stayed empty):
- `python3 scripts/oracle_harness/check_difference_table.py ...` -> `1217 rows, 45 mechanisms, 17 cards: OK`.
- `python3 ruled_rows.py --check` -> exit 1, `0 ruled rows` in both ledgers.
- `python3 -I scripts/equipment_name_census.py --out-dir <scratchpad> --pcgen-data "$PCGEN_CORPUS_ROOT"` -> list (a) 0
  of 8119; `matched to its base=0`.
- `python3 -m unittest scripts/tests/test_equipment_name_census.py` -> 9 OK.

Not checked:
- No cargo test was run. The twin-path cause comes from reading the code and the fixture (Str 16, Weapon Focus),
  not from a run. The claim that 4 of 5 tests pass after the fix is a prediction.
- What drifted in `class-facts-wire.json`; the WeaponSet member-set and multi-label counts after 64.
- Whether a Dagger bought beside a Longsword should be off hand (an operator question, 1.3).
- `rules_tables_package --check`, `gen_settled_corpus --check`, `monster_class_census.py --check`, `--release`,
  ui-smoke, and the local samples (E4.7, E4.8, E5.MC).
- The 71 monster spell rows, the psionic row, the 5 martial-proficiency rows, and the druid 0 per-day row.
- Whether the 23 thrown-damage rows would be reached by scoping the existing thrown ruling's `fields` regex. The
  ruling's text fits; the mechanism name does not.
