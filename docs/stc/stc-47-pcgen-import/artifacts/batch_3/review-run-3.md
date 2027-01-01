# STC-47 batch 3: damage review of the batch-3 diff

This is a read-only review. Tree `/home/ubuntu/workspace/repos/codex/.worktrees/stc47-batch1`, branch `stc47/batch1` @ `04700a151b`
(= `origin/stc47/batch1`). Diff read: `git diff eb1d69d4d8...origin/stc47/batch1 -- src crates apps scripts`, code only
(`':!*.tsv' ':!*.json' ':!*.jsonl'`, 8035 diff lines; 47 commits by `git log --oneline eb1d69d4d8..origin/stc47/batch1 | wc -l`).
Also read: `batch2/review-2.md`, `artifacts/batch_3/integration-report-3.md`, `batch3/repin-3.md`, `batch3/closeout-3.md`,
`batch3/held-set-census.md` (head). I ran no cargo and wrote no repo file.

Severity is as in runs 1 and 2. **High** means a wrong number or line on screen or print. **Medium** means a wrong twin, a
broken guard, a wrong attribution or a false claim in shipping code. **Low** means hygiene or a weak test. Before keeping
each finding I tried to refute it against the code. The refuted ones are in section 4.

---

## 1. Run-2 findings still open, at `04700a151b`

| ID | Status | Evidence |
|---|---|---|
| F-2 residue (corpus path melee holds weapon terms) | **Closed** | `pilot_compute_corpus.rs` `compute_combat_baseline_from_corpus`: `melee_attack_bonus = base_attack_bonus + strength_modifier + size_armor_class_modifier` (diff +7361). `pf1_adapter.rs:839-843` reads only `baseline_attack_rows`; the corpus melee row write was deleted (`upsert_corpus_aware_combat_explanations`, test `the_corpus_substitution_writes_no_melee_row_with_weapon_terms`). Fighter Weapon Training moved onto the weapon lines on both paths (`corpus_weapon_attack_rows`, `ground_per_weapon_combat_totals`). |
| F-6 EQMOD item AC lines may double count | **Unchanged: a risk, not confirmed** | No engine fold of EQMOD `BonusTarget::Ac` was added. The one new `Ac` reader is `creature_natural_armor` (`class_casting_tables.rs:299`), and it takes only `monster`/`internal_flag` ids. Not re-checked on a concrete item. |
| F-7 SF Envoy `skill_expertise` | **Still true** | `sf_sheet_print.rs:415` test red (closeout §2, D2). The fixture is correctly not regenerated. |
| F-12 package names in code | **Still true; no growth in the count** | `git grep -n "STC-47\|stc-47\|stc47" <rev> -- src crates apps scripts ':!*.tsv' ':!*.md' ':!*.json' \| awk 'END{print NR}'` gives 40 at `eb1d69d4d8` and 40 at `04700a151b`. The diff does add 22 lines that cite this package's ruling ids (`Q-E1.7-1`, `D-42`, `decisions.md §…`) in 11 code files: `awk '/^\+[^+]/ && /Q-E1\.7-\|D-4[0-9]\|E[0-9]+\.[0-9]+[a-z]?[:)]\|decisions\.md/' <diff> \| awk 'END{print NR}'`. Those ids name no package, and a reader cannot resolve them from the code (`damage_total.rs` 4, `pilot_compute_corpus.rs` 4, `test_ruled_rows.py` 4, …). |
| N-1 census 73 -> 74 cause | **Closed as an estimate** | `verify-baselines.env:4497-4506` now says "CAUSE IS AN ESTIMATE" and names the measured fact. Residue (low): `combat.rs` still refuses the whole headless receipt on `combat.baseline_weapon_proficiency_unknown` (claim-blocking), but no headless total reads proficiency any more (ruling Q-E1.7-1). The refusal now guards no number it computes. |
| N-2 Uncanny Dodge on one twin | **Closed** | `class_shared_core.rs` `keep_dexterity_on_the_flat_footed_row`, which `compute_pilot_base_chassis` calls last. Tests: `uncanny_dodge_keeps_the_headless_flat_footed_row_at_the_armor_class_as_the_corpus_path_does` and `the_headless_receipt_and_the_corpus_path_agree_on_every_defense_and_maneuver_total` (8 class/levels). |
| N-3 bought second weapon takes half Strength | **Closed for damage; a twin remains (R3-3)** | `damage_total.rs:1106` `recorded_off_hand_copies` (ruling D-42). The hub reads it at `character_hub.rs:3178`. |
| N-4 dead migrate-and-save block; merge without cap | **Closed** | The hub block was deleted (`character_hub.rs:3091`). `skill_allocation.rs:1066-1073` merges a family rank into a held untrained record. Test `an_old_family_rank_merges_into_a_held_untrained_record_and_the_cap_reads_the_sum`. |
| N-5 casting-id exemption too wide | **Closed** | `tests/common/mod.rs:47,69-78`: exact shapes, gated on `CASTING_CLASSES`. The limit is stated in repin-3 §2: it is a hand copy of a crate-private list. |
| N-6 held-set widening uncensused | **Closed by measurement; one residue** | `batch3/held-set-census.md`: the widenings add 8671 (pair, record) pairs over 44 records and remove 0. Residue (named there, not fixed): `core_rulebook:class_feature:equipment_heavy_armor_grants_gauntlet` is now held by every character. Its gate text is "while wearing armorprofheavy armor", a converter artifact. If it prints, it is a stray conditional line on every PF sheet. Owner: converter/data. |
| N-7 granted casting levels summed twice | **Closed** | `class_casting_tables.rs` `held_numbers_in` de-dups one statement across a grant chain. Test `a_casting_grant_restated_by_the_row_a_race_grants_counts_once`. |
| N-8 weakened hub test; stale ledger comment | **Closed** | `character_hub.rs` (test `enhancement_rows_a_bought_sword_goes_in_hand_and_counts_there`) now asserts each copy's own line (`(Some(plain), Some(plain + 1))`). `feat_effects.rs:1827` comment fixed, and the two feats are in no table row. |
| N-9 literal oracle path; green when absent | **Half closed** | The literal path is gone (`pcg_sample_dir_import.rs:81-86`, `PCGEN_REPO_DIR` only, with a test). The pass-when-absent behaviour is still true: `import_oracle_sample` prints `SKIPPED` and returns `None`, so `a_great_wyrm_gold_dragon_saves_with_no_import_error` passes. The door passes no environment to a guest (integration-report-3 §1), so these tests are green without running on every guest run. The same holds for `fighter_/wizard_pilot_pcgen_parity` (repin-3 "Run directly"). |

---

## 2. New findings (batch-3 diff)

### R3-1 (high, CONFIRMED): class AC bonuses are added whatever the character wears
`class_shared_core.rs:1786-1816` `class_armor_class_bonuses`. Both twins read it: `combat.rs:1258,1388-1390`, and the
corpus path at diff +7380. It adds Brawler AC Bonus, Swashbuckler Nimble, Gunslinger Nimble, Wilder Elude Attack and Shifter
Defensive Instinct to AC, flat-footed AC and CMD (`armor_class_bonuses_to_cmd`) with no armour, shield or load check. The
comment `// shortcut: the light-armor / no-shield conditions are not read (no armor-weight consumer exists)` does not hold
for the Shifter. The Shifter's condition is *any* armour or shield, and the corpus path already holds the worn armour
(`effects.max_dex_cap`, `effects.armor_class_delta`, the per-item tags).
- Scenario: a Shifter 10 in hide armour. The record text (`data/corpus/ultimate_wilderness/class_feature/shifter/defensive_instinct.json`)
  says: "When unarmored, not using a shield, unencumbered, and conscious, the shifter adds …". The sheet AC, flat-footed AC
  and CMD each still carry Defensive Instinct. A Swashbuckler or Gunslinger in a breastplate keeps Nimble ("while wearing
  light or no armor", the hand row's own words at `class_hunter_cavalier_swashbuckler.rs:1346-1348`). Four of the five
  classes (Swashbuckler, Gunslinger, Wilder, Shifter) were explanation-only before this diff, so for them this is a new
  overstatement. The Brawler is new on the corpus (sheet) path.
- Also unchecked: archetypes that replace the feature. Only the Gunslinger's `GunslingerNimble` slot is checked
  (`:1797`); no Swashbuckler, Wilder or Shifter archetype is.
- Shifter magnitude (PLAUSIBLE): PCGen states the bonus as two halves, `VAR|ShifterACBonus|ShifterACWisBonus/2` once ungated
  and once gated on no armour, no shield and unencumbered (same record). Codex adds `level/4 + Wis/2` ungated
  (`shifter_features.rs:18-23`). In that reading an unarmoured shifter gets the whole bonus, an armoured one half, and Codex
  gives one fixed figure to both. Not resolved: `ShifterACWisBonus`'s own expression (`data/converted/record_vars.json`) was not evaluated.
- Unit tests cannot see this. `class_armor_and_maneuver_tests` builds every class on the census fixture, which wears one
  chain shirt, and asserts only that the bonus is present.

### R3-2 (medium, CONFIRMED): the ring-of-wizardry "defect" is in the test, not the engine
`spellcasting.rs:1080-1092` `a_worn_ring_of_wizardry_doubles_the_base_slots_of_its_level`: the test reads 19 and expects 13.
`with_ring_terms` takes `rows(input)`, which is `build_pilot_headless_receipt` (`:926-928`). That call already runs
`explain_casting_blocks`, which now applies `worn_item_slot_terms` with the live package (`:980-984`). The live
`core_rulebook:equipment:ring_of_wizardry_i` carries `FactDeclare SpellCastMultiplier "Arcane|1|2"`
(`data/sheet_rules/core_rulebook/equipment/ring_of_wizardry_i.json`, regeneration `5ad16d6c2b`). The test then applies the
hand package's term a second time: 7 + 6 + 6 = 19. The engine gives 13, which is right.
- Effect: closeout-3 §2 and integration-report-3 §3 name the engine (`spellcasting.rs` / `class_casting_tables.rs`) as the
  owner. A fix aimed there would break a correct engine. The fix is the test: assert `rows()` alone reads 13, or build the
  plain rows with no ring worn.
- Refutation tried: does the engine apply the term twice for one class? `granted_casting_levels` leaves out every class
  the character has levels in (`class_casting_tables.rs:250-253`), so `class_levels.chain(granted)` holds each class once.

### R3-3 (medium, CONFIRMED): two predicates for the off hand, one per twin
Damage reads only a *recorded* off hand (`recorded_off_hand_copies`, ruling D-42). The two-weapon attack rows read the
slot assigner's slot: `character_hub.rs:3503-3519` (`hand` uses `held[..].slot == BodySlot::WieldOff`).
- Scenario: Longsword in hand, a Dagger bought EquippedActive beside it. The assigner places the dagger in `WieldOff`, but
  no hand is recorded. The sheet writes the two-weapon rows for the pair (main with the -4/-2 penalty, off-hand line).
  The dagger's damage takes full Strength because "swung alone". So the sheet offers a two-weapon full attack whose
  off-hand damage is overstated by half the Strength bonus. Under D-42 the pair has no recorded off hand, so either the
  two-weapon rows should not appear, or the dagger's damage in them is half Strength.
- `weapon_damage_an_off_hand_copy_adds_half_strength` (`character_hub.rs:16146-16166`) checks damage only, never the
  two-weapon rows.

### R3-4 (medium, CONFIRMED): the worn-item ranged-attack fold has no caller
`feat_skill_bonus_sheet_rules.rs:135` `worn_item_ranged_attack_bonus`:
`git grep -n worn_item_ranged_attack_bonus -- src apps crates` finds the definition and 2 test lines only. Its
`// shortcut: an Attack line here reaches the ranged total only` claims a fold that nothing reads.
- Scenario: Bracers of Falcon's Aim worn (APG Aspect of the Falcon, +1 competence on ranged attacks). The test
  `worn_bracers_fold_perception_three_and_ranged_attack_one_and_carried_ones_nothing` is green, yet no ranged weapon line or
  ranged baseline gains the +1. Under the no-stub doctrine this is shipped code that claims an effect it does not have.
  Either wire it into the ranged lines (`baseline_attack_rows` `worn` term or the per-weapon rows) or delete it and its
  claim.

### R3-5 (high, CONFIRMED, already known as D4): an unchained monk in a mix prints a wrong flurry count
This diff lifted the refusal (E4.2, `READS_CHARACTER_TOTAL_BAB`), so the mix now prints the isolated monk line: unchained
monk 4 + fighter 2 shows "2 attacks at a total base attack bonus of 4" where the total is 6, so 3 attacks
(`multiclass_sheet_line_details::unchained_monk_flurry_in_a_mix_reads_the_total_base_attack_bonus` red). Before, the
character was refused; now it shows a wrong line. Listed by repin-3 and closeout-3 as a defect, not pinned. It is kept
here because the lift and the defect ship together.

### R3-6 (high, CONFIRMED, already known; now bounded): book-order shadowing by the two new books
`SheetRulePackage::find` resolves a non-CRB slug to the lexicographically first book. The two new books shadow four slugs
that a later book also holds (python over `data/sheet_rules/*/<kind>/<slug>.json`, first book in sorted order ∈ {AA2, MTT},
CRB absent): `feat:aquatic_spell`, `feat:one_eye_open`, `feat:aquatic_combatant`, `spell:vine_strike`. Only
`aquatic_combatant` loses a number: MTT's record is `Text`, while UW's targets `Skill swim`. The other three are `Text` in
both books. So the closeout's aquatic-combatant defect is the whole population today. The mechanism stays open for the
next book whose name sorts early.

### R3-7 (high, pre-existing, CONFIRMED): a Created creature race lacks the ability adjustments an Import bakes in
Import adds `creature_ability_adjustments` to the saved scores (`pcg_import/map.rs:539-545`, called at `:1450`). Create
(`character_hub.rs:1997-2014` `build_create_input`) inserts only the racial hit dice. The race picker now offers a Monster
group (`ui-smoke/spec.json` row `create-character-race-picker-monster-group`, Couatl). Couatl's record states Str +10,
Con +10, Wis +8, Dex/Int/Cha +6 (`data/sheet_rules/bestiary/monster/couatl.json` `#bonus1..6`). A Couatl Created from
base 10s reads Str 10; the same base imported reads Str 20. Natural armour, new in this diff, is engine-side
(`creature_natural_armor`), so it agrees on both paths. Ability scores do not. This was not traced in run 2 (its §5).

### R3-8 (low, CONFIRMED): a re-pin states a figure the artifact contradicts
`crates/codex-ingest/tests/fighter_pilot_pcgen_parity.rs` (comment) and repin-3 row `fighter_pilot_pcgen_parity` both say
"PCGen 4 = Codex 4 (4 = 1 + 3)". The regenerated `artifacts/oracle_validation/parity_report_pf1-crb-human-fighter-level1.md`
reads `combat.baseline_melee_attack_bonus | 5 | 5`, and the fixture's heavy load of 300 lb means Str 18 (+4): 1 + 4 = 5.
The test asserts only equality, so it passes either way. Fix the figure (AGENTS rule 9).

### R3-9 (low, PLAUSIBLE): the import-errors loop
`character_hub.rs:9489-9503` with `leave_out_what_the_engine_refuses` (`:9301-9334`) and `refusal_names` (`:9287`).
- **Can it hide a refusal? I found no way.** A blocking line that names no element ends the loop with `Blocked`, and
  nothing is saved. A named element is removed, written under `## Import Errors`, counted in the status line
  (`pcgImportedStatus`) and offered to the report prompt. A class level is never removed.
- Over-removal: one blocking message that names two elements removes both (the unit test does exactly this with
  'Haste', `feat:dodge` and `item:wand` in one message). Spells are matched by `spellId` alone, so a refused spell is
  removed from every class that lists it. I found no live message that names a valid element beside a refused one,
  so this is not confirmed.
- Notes order: the player's notes now come before the import block (`map.rs:2971-2972`). `import_error_lines` and
  `add_import_errors` take the *first* `## Import Errors` heading. A player note whose text holds that heading line puts
  its own `- ` lines into `report.import_errors`, and so into the report the prompt offers to send. The prompt shows the
  text first and asks, so the impact is low, but its claim "It holds no name, notes or file name" would then be false.

### R3-10 (low, PLAUSIBLE): Psionic Body counts on a different population from its record
`feat_effects.rs:121-136` counts psionic feats among `selected_feats` only. The converted record
(`ultimate_psionics/feat/psionic_body.json`) counts `HeldCount{pool: feat, Tag Psionic}`, which includes granted feats,
behind a `Compare` gate. So a granted psionic feat is counted by the record but not by the HP total. If `conditional_notes`
lists this gated `Hp` rule (`conditional_notes.rs:117`), the sheet shows it as a note beside a total that already holds
it. Not traced to a screen.

### R3-11 (low, CONFIRMED): `ruled_rows.py` keeps a ledger row after its ruling is withdrawn
`ruled_rows.py` `merged` keeps every ledger row whose (build, field) the table does not measure, and a ruled row leaves
the table once it is ledgered. Turning a mechanism's status from `ruled` to `fix` therefore never removes its rows. The
gate then still excuses those differences, as long as the values do not move. The integration run already removed 23
stale rows by hand for the same blind spot (integration-report-3 §1).

---

## 3. Lenses checked with no new finding

- **Twins.** For CMB, CMD, AC parts, touch and flat-footed, the headless and corpus paths read one function
  (`class_armor_class_bonuses`, `armor_class_bonuses_to_cmd`, `class_combat_maneuver_bonus`), and the twin test covers
  8 class/levels. The melee line now has one producer (`baseline_attack_rows`). The `expect` in `pf1_adapter.rs:843` cannot
  fire: the corpus path refuses on the same `race_size_for_race_token` that `baseline_attack_rows` returns empty on
  (`pilot_compute_corpus.rs:595-601` vs `:953`). The encumbrance classification (`exact_heavy_load_lbs`) and the printed
  thresholds (`thresholds_with_size_multiplier`) are the same algebra before flooring (`table*(n+a*d)/d`).
- **Double counting.** Brawler's AC Bonus is now added only through the shared list (`combat.rs:1388-1390`). The Swashbuckler,
  Wilder and Shifter hand rows (`class_hunter_cavalier_swashbuckler.rs:1341`, `class_occult_and_psionic.rs:2900,3537`)
  are explanation rows that no total sums. The bracers' Perception +3 comes once, through the granted ability. The item
  states no bonus (`ultimate_equipment/_settled/equipment.json`: `stated_bonuses []`), and the census-wide test checks
  "only Perception +3". `worn_item_stated_bonuses` now also reads the copy's modifiers' stated bonuses
  (`equipment_effects.rs:215-217`); I did not find a record whose own stated bonuses already include its EQMOD's, but did
  not scan for one. The Dragon Disciple boost goes through `apply_human_ability_bonus` from `input.chosen.ability_scores`,
  so no reader chains it twice.
- **Creature race, non-creature character.** `creature_natural_armor` reads only `monster`/`internal_flag` `NaturalArmor`
  rules. The only `internal_flag` ones are the crocodile's (`bestiary:internal_flag:racial_traits#natarmor1`, granted
  only by `bestiary:monster:crocodile`) and True Dragon Defaults (granted by the true-dragon racial traits).
  `grep -l '"NaturalArmor"' data/sheet_rules/*/internal_flag/*.json` finds 2 files, so a non-creature character gains no
  natural armour.
- **spell_use rows.** The caster level and DC of an item spell come from its own line's `also` (`CasterLevel`, `SaveDc`).
  The class spell-like rows keep their line's `CasterLevel`. The diff changes only the label: the spell record's name,
  found by the `#spell<n>_<slug>` suffix. The spell record's book does not matter for the label (the shadowed `vine_strike`
  is `Text` in both books).
- **Saved-file shape.** `PcgImportReportDto.import_errors`, `BioWire.languages` and `.biography` are all `#[serde(default)]`.
  Old imports keep their "Biography"/"Languages" custom feats, and nothing migrates them. That is a display difference,
  not a load failure.
- **Other rule systems.** No file of the third rule system is in the diff. The SF changes are `starfinder_pick` (core slot first) and the drone
  Import Errors line. SF suites are red only on D2 (pre-existing). The new class/creature AC code is PF-only
  (`compute_pilot_base_chassis`).
- **Stubs, empty handlers.** `grep -n "^+.*\(todo!\|unimplemented!\|would have\|=> {}\)"` on the diff finds 0. The one false
  claim is R3-4.
- **Re-pins (repin-3 §1, closeout-3 §1)** checked against their named change. The cleric, bard and inquisitor melee
  pins keep their job: Touch of Good and Justice still move the line by 1 (5 vs 4). Celestial Armor 9 = Chainmail 6 + its
  printed +3. CMD +1 = Dodge (CRB: dodge bonuses apply to CMD). The description pins add up (5414 - 24 + 193 + 63 = 5646).
  The ammunition and container pins and the market, picker and feat-catalog counts follow from `1766d2d0c5`/`2a70a072c2`
  by their stated arithmetic. The wizard parity's PCGen 4 = BAB 0 + Str 4. Exceptions: R3-2 (a red test called an engine
  defect) and R3-8 (a wrong figure). I did not re-derive the per-PRE-kind split (5259 -> 5419) or the 31-collision set.
- **Ruled rows, sample of 23 across 9 decisions** (`explained_desktop.tsv`, `explained.tsv`):
  - thrown cold-iron dagger: aegis, alchemist, bard;
  - buckler: bloodrager attack.0, basedamage, category, crit (corpus `core_rulebook/equipment/arms_armor/buckler.json`:
    "You can't make a shield bash with a buckler.");
  - bloodrager 3 caster level 0 and concentration;
  - paladin CL and concentration (the build is Paladin 2, `paladin.pcg` `CLASS:Paladin|LEVEL:2`);
  - ranger CL (Ranger 1);
  - Improved Critical with keen: dread kukri, fighter glaive, samurai katana, slayer falchion;
  - psion per-day ×2;
  - cleric domain list: Bless Weapon, Heat Metal;
  - two-weapon: summoner, unchained rogue;
  - spiked gauntlet weight (CRB Table 6-4: 1 lb);
  - SF soldier armour check penalty on acrobatics.

  Each row's value agrees with the rule its citation names. Only the buckler text is in the corpus; the Improved
  Critical, thrown, paladin and bloodrager texts are stripped from the corpus records, and I checked those against the
  book wording as I know it, not against a file.
- **Package names.** See F-12. The starter's real-world character name is covered by the operator's exception, which
  the code cites (`character_hub.rs:2512`).

## 4. Refuted (checked, not kept)

- "`pf1_adapter.rs:843` `.expect` can panic the load." It cannot: same size predicate (section 3).
- "The engine doubles the ring of wizardry." The engine is right; the test double-applies (R3-2).
- "The bracers' Perception is folded twice." The item states no bonus of its own.
- "`creature_natural_armor` gives natural armour to an ordinary race." Only crocodile and true-dragon rows qualify.
- "The two new books shadow many records." 4 slugs, 1 with a number (R3-6).
- "The chain de-dup in `held_numbers_in` merges two real grants." No concrete pair found. The couatl's 8 + 1 still adds
  (test). Kept as a watch item only.
- "Brawler AC Bonus wrongly denied when flat-footed." It is a dodge bonus, and its record names no flat-footed exception
  (`combat.rs:1497-1499`). The old comment had borrowed the Unchained Monk's sentence.

## 5. What I did not read or check

- Generated data: `data/**`, the regenerated package, the difference TSVs, `starter_drow_ranger.import.json`, goldens.
- In full: `pcg_import_parity_desktop.rs` (+208), `pcg_sample_dir_import.rs` beyond lines 60-135, `convert.rs` (+246),
  `internal_flag.rs` (+95), `ir_converter.rs`, `spell_catalog.rs`, `equipment_catalog.rs`, `feat_catalog.rs`, the
  `cache_gen`/`feat_gap*` changes, `ingest_spells.rs`, the two new `spell_list.rs`, `class_summoner_witch.rs` (the arcanist
  table split), `LoadCharacterScreen.tsx` beyond the import-report hunk, and the TS tests.
- Whether the two-weapon rows (R3-3) reach print, and whether the gauntlet line (N-6 residue) prints.
- The `ShifterACWisBonus` expression (R3-1 magnitude) and the archetypes that replace Nimble, Elude Attack or Defensive
  Instinct.
- Whether any live claim-blocking message names a valid element beside a refused one (R3-9).
- Whether a record's own `stated_bonuses` already hold an EQMOD's bonus that `on_the_copy` now adds again.
- No cargo was run. Every figure above comes from code reading, from `git grep`/`awk`/`python3` over the tree as given,
  or from the cited handoff files.
