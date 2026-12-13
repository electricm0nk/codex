# STC-47 batch 4: damage review of the batch-4 diff

Read-only review. Tree `/home/ubuntu/workspace/repos/codex/.worktrees/stc47-batch1`, branch `stc47/batch1` @ `2373ca0e61`
(= `origin/stc47/batch1`). Diff read: `git diff 04700a151b...origin/stc47/batch1 -- src crates apps scripts ':!*.tsv'
':!*.json' ':!*.pcg' ':!*golden_digests.txt'` (3751 diff lines, all read; 56 commits by
`git log --oneline 04700a151b..origin/stc47/batch1 | wc -l`). Also read: `batch3/review-3.md`,
`artifacts/batch_4/integration-report-4.md`, `batch4/repin-4.md`, `prefix-4.md`, `closeout-4.md`, the head of `Q5-drone.md`,
the new rows of `explained_desktop.tsv`, `ruled_rows.tsv`, and the sheet difference list rows of seven builds.
No cargo was run and no repo file was written.

Severity is as in runs 1 to 3. **High**: a wrong number or line on screen or print. **Medium**: a wrong twin, a broken guard,
a false claim in shipping code. **Low**: hygiene or a weak test. I tried to refute each finding before keeping it (section 4).

---

## 1. Run-3 findings at `2373ca0e61`

| ID | Status | Evidence |
|---|---|---|
| R3-1 class AC bonuses whatever is worn | **Closed for plain armour; residues are new findings R4-3 and R4-6** | `class_shared_core.rs:1815` `worn_defense`, `:1847` onward: Brawler, both Nimbles light-or-none, Brawler and Swashbuckler archetype slots checked (`BrawlerACBonus` is replaced by Exemplar, Mutagenic Mauler, Strangler; `SwashbucklerNimble` by Mysterious Avenger, all in `data/rules_tables/acg/archetype_tables/archetype_swap_tables.json`). Shifter magnitude now matches the record's two halves (`BONUS:VAR|ShifterACBonus|ShifterACWisBonus/2` once gated, once not; `ShifterACWisBonus = max(WIS,0)`, `data/corpus/ultimate_wilderness/class_feature/shifter/defensive_instinct.json`). Still unchecked: Shifter and Wilder archetypes that replace the feature. |
| R3-2 ring of wizardry test double-applies | **Closed** | `spellcasting.rs` test now reads `rows()` once (diff 3109-3118); hand package deleted. |
| R3-3 two off-hand predicates | **Closed** | `character_hub.rs` `push_two_weapon_attack_rows` takes `recorded_off_hand` (diff 74-93); test `a_dagger_worn_beside_the_longsword_has_no_two_weapon_rows_until_its_off_hand_is_recorded` also checks the print's Weapons block. |
| R3-4 ranged fold had no caller | **Closed for the effect; low residue** | The lines are wired through `worn_item_attack_terms` (`pilot_compute_corpus.rs:829`, `feat_pillar_and_pool_aggregation.rs:2952`, `damage_total.rs` thrown lines, `baseline_attack_rows`). The `pub fn worn_item_ranged_attack_bonus` wrapper (`feat_skill_bonus_sheet_rules.rs:135`) still has test callers only (`git grep -n worn_item_ranged_attack_bonus -- src apps crates`: definition + 2 test lines). New defect in the wiring: R4-2. |
| R3-5 unchained monk flurry in a mix | **Closed** | `multiclass_fold.rs` rebuilds `UNCHAINED_MONK_FLURRY_ATTACK_COUNT` from the total BAB (diff 3062-3068). Run 4: every run-3 failed test passed (integration-report-4 §3). |
| R3-6 book-order shadowing | **Still true** | `sheet_rule.rs` `SheetRulePackage::find` unchanged; `every_skill_bonus_feat_is_counted` red (closeout-4 §2, stopped under D-49: 62 names change a number). No lookup-order change shipped, so no number moved from it in this diff. |
| R3-7 Created creature lacks ability adjustments | **Closed** | `character_hub.rs:2015-2024` adds `creature_ability_adjustments` when the race has no Create record; test `a_created_creature_race_has_the_ability_scores_an_import_of_it_has` compares Create and Import. Residue: R4-10. |
| R3-8 wrong figure in a re-pin comment | **Closed** | `fighter_pilot_pcgen_parity.rs:521` now "5 = base attack 1 + Strength 18's 4". |
| R3-9 import-errors loop | **Notes-order part closed; over-removal part unchanged** | `import_block_start` (`character_hub.rs`, diff 302-333) and `pcg_sample_dir_import.rs:29` read only the import's own block; test `import_errors_skip_a_players_note_of_the_same_heading`. One message naming two elements still removes both (not re-checked). |
| R3-10 Psionic Body population | **Still true** (now R4-4) | `hp_bonus_from_held_feats` exists but no production caller passes granted feats: `git grep -n hp_bonus_from_held_feats` finds the definition, the wrapper at `feat_effects.rs:117` (passes `&[]`) and 4 test lines; the hub calls `hp_bonus_from_feats(&input.chosen.selected_feats, ..)` at `character_hub.rs:3860`. |
| R3-11 ledger rows outlive a withdrawn ruling | **Closed** | `ruled_rows.py` `withdrawn_decisions` and `--stale` (diff 1569-1628); 3 new tests. Residue (low): "withdrawn" means a `fix` row still carrying the old decision text verbatim; edit that text and the ledger rows stay. |
| F-6 EQMOD item AC double count | **Unchanged: a risk, not confirmed** | No AC fold added. The new `eqmod_referenced_converted_records` read in `worn_item_stated_bonuses` (`equipment_effects.rs:215-223`) has a population test (`no_record_states_a_bonus_its_own_modifier_states`) for stated bonuses only. |
| F-7 SF Envoy `skill_expertise` | **Closed** | repin-4 R4/R5: the print was right; `seed-features.md` 116 -> 117 rows and `SF-Envoy-3.json` regenerated after the test was green. |
| F-12 package names in code | **No growth; ruling ids reduced** | `git grep -n "STC-47\|stc-47\|stc47" <rev> -- src crates apps scripts ':!*.tsv' ':!*.md' ':!*.json' \| awk 'END{print NR}'` = 40 at `04700a151b` and 40 at `2373ca0e61`. Added code lines citing `Q-E1.7-`, `D-4x`, `decisions.md`, `STC-4x` or a card id: 0; removed: 20 (`awk` over the diff above). The ledger TSVs still cite `decisions.md §7.11` (data, outside this count). |
| N-6 residue (heavy-armour gauntlet on every PF character) | **Mostly closed** | `prereq.rs` `PREARMORTYPE` now also requires an `ArmorProf<weight>` tag among held gear (diff 1427-1445). Residue named in its own `shortcut:` line: armour carried, not worn, opens the gate. |
| N-9 green when the oracle file is absent | **Still true** | `pcg_import_parity_desktop.rs:920-923` (`sample`) and `:1075-1077` (operator file) print `SKIPPED` and return. integration-report-4 §4: whether the operator test and the pilot parity tests compared or skipped on the guest was not checked. |

---

## 2. New findings (batch-4 diff)

### R4-1 (high, CONFIRMED): two loads on one sheet; the skills, max Dex and AC read a load the sheet does not print
`pilot_compute_corpus.rs:1141` `carried_load` weighs `input.chosen.equipment_selections` with no copy sizes, pieces, weight
overrides, container factors or created items (`compute_encumbrance(.., &[], &[])`; its own `shortcut:` line names only
pieces and containers). The sheet's printed load is the hub's `carried_load` (`character_hub.rs:3154`), which passes all of
them. Since `e458063eae` and `27b1b07aea` the engine load feeds:
- `armor_check_penalty_from_corpus` (`:1163`, every Str/Dex skill), `max_dex_cap_from_corpus` via `compute_combat_baseline_from_corpus`
  (`:608`, the sheet AC, touch, flat-footed), the class AC gate (`:657`, `worn_defense(input, load != Light)`), and
- the hub's `defense.max_dex_bonus` row (`character_hub.rs:4231`),
while the land speed row reads the printed load (`character_hub.rs:3292-3295`).

Scenario, from the committed lists (`tests/fixtures/pcg_characters/differences-sheet.tsv`): `pf_Rogue` is a Halfling, Str 12,
carrying 36.91 lb against a light limit of 37 (`scripts/oracle_harness/pcg_import_parity/exports/pf_Rogue.txt`:
`RACE=Halfling`, `WEIGHT.LIGHT=37`). The sheet's load row agrees with PCGen (no `carried.load` row), yet the sheet has
`armor_check 0/-3`, `max_dex 6/3`, `ac 27/24`, `ac.touch 20/17` and every Dex/armour-check skill 3 lower: the medium-load
values. The engine weighs her Small gear at Medium weight. The same shape with no load row: `summoner` (`armor_check 0/-3`,
`max_dex 6/3`), `brawler`, `skald`, `fighter` (`skill.*.misc` 3 lower). So one sheet prints "Load Light", an unslowed speed,
and medium-load AC and skills. This is the cause integration-report-4 §1 left untraced ("pf_Rogue -3 shape") and most of
the growth of `skill-parts-no-engine-row`, `worn-item-skill-bonus` and `armour-check-penalty`; the classifier names these
rows under the wrong mechanisms.
- Fix at the source: compute the load once (the hub's, with sizes, pieces, overrides, factors, created items) and pass it to
  the engine readers, as the shortcut line itself asks. Unit tests cannot see this: `sheet_terms_the_load_and_a_multiclass_
  fighter_s_armor_training_...` calls the engine `carried_load` on a Medium character with no sets file.

### R4-2 (high, CONFIRMED): a carried or stowed item counts as worn on every carried weapon line
`pilot_compute_corpus.rs:1065-1076` `carried_weapon_combat_rows` builds `held` by setting **every** `SelectedInactive`
selection to `EquippedActive`, not only weapons. The new worn-item attack terms read `EquippedActive` on that input
(`worn_item_attack_terms`, `feat_skill_bonus_sheet_rules.rs:201-203`, called at `pilot_compute_corpus.rs:829` and
`feat_pillar_and_pool_aggregation.rs:2952`). Since `ba6576aaf3` the hub also turns `Absent` copies inside a container left
behind into `SelectedInactive` (`character_hub.rs` `weapon_input`, diff 27-33), and that input feeds this function.
- Scenario: a Longbow carried (not in hand) and Bracers of Falcon's Aim in the backpack, or Greater Bracers of Archery in a
  saddlebag on the mount. The bow's carried line gains +1 (+2) "worn items on ranged attacks", though nothing is worn. The
  in-hand lines and the ranged baseline are right. Tests `worn_falcon_s_aim_moves_the_ranged_baseline_and_a_bow_line_by_one_once`
  and `worn_falcon_s_aim_adds_one_...` put the bow in hand, so they cannot see it.
- Refutation tried: does the carried path keep only weapons? No: the filter at `:1072` is on state only.
- Fix: promote only the weapon selections, or compute the worn terms from the real input and pass them in.

### R4-3 (high, CONFIRMED): the class AC gate misreads named armour
`class_shared_core.rs:1815-1836` `worn_defense` reads the worn item's own package record tags (`:1821`), falling back to
`equipment_types.json` only when no record exists, and takes the weight from the bare `Heavy`/`Medium` tag.
- 29 specific armour or shield records whose base item is armour or a shield carry neither `Armor` nor `Shield` (python over
  `data/corpus/*/equipment/**` `BASEITEM` joined to `data/sheet_rules/<book>/equipment/<slug>.json` tags), e.g. Dwarven
  Plate, Demon Armor, Adamantine Breastplate, Rhino Hide, Dragonhide Plate, Mithral Full Plate of Speed (tags
  `['GreaterMajor']`), Lion's Shield, Absorbing Shield (the rest are barding). Worn, each reads as **nothing worn**: a
  Brawler in Dwarven Plate keeps AC Bonus on AC and CMD; a Shifter with a Lion's Shield gets the unarmoured Wisdom half.
- Elven Chain (`core_rulebook/equipment/elven_chain.json` tags `Armor, Medium, ArmorProfLight`; CRB "treated, in all ways,
  like light armor") reads Medium: a Swashbuckler or Gunslinger in it loses Nimble. The converter's own new `PREARMORTYPE`
  reading uses the `ArmorProf<weight>` tag (`prereq.rs`, diff 1436), so the two readers already disagree on one item.
- Mithral: the engine knows it only from a copy modifier string `"Material ~ Mithril ~ Armor"` (`:1825`); the hub's speed
  reader `worn_armor_weight` also reads the record's own EQMODs by their `Mithral` grant (diff 126-154). A stock mithral
  record would be light for speed and medium for Nimble. Not checked on a concrete stock record.
- Fix: read the `ArmorProf<weight>` tag, and the base item's tags when the record has none.

### R4-4 (medium, CONFIRMED): Psionic Body's granted-feat count ships with no caller
`62a325cbb9` "fix(rules): Psionic Body can count the psionic feats a held record grants" adds `hp_bonus_from_held_feats`
(`feat_effects.rs:122`), but nothing passes granted feats (R3-10 row above). A character granted a psionic feat by a class
feature still gets the selected-feats count on screen and print; the commit's claim is test-only (no-stub doctrine).

### R4-5 (medium, PLAUSIBLE): item spell DCs take the lowest level on any later book's list
`spell_use.rs:171` `lowest_spell_level` takes the minimum over every class list, occult and psionic power lists included
(`class_spell_levels.rs:86-87`). Helm of Telepathy (CRB) Detect Thoughts reads DC 11 because an Occult Adventures list has
it at 1st; on the CRB lists it is 2nd (DC 13). The ruled rows `druid`, `mesmerist`, `paladin`, `psion`
`spell.helmoftelepathy.0.detectthoughts.dc 10 / 11` rest on this. The cited rule ("the spell's level") does not say which
list; the code's answer moves a CRB item's DC whenever a later book prints the spell lower. Needs a lead ruling, not a fix.

### R4-6 (medium, PLAUSIBLE): the headless receipt reads a light load for the class AC gate
`combat.rs:1260` `worn_defense(input, false)` (its `shortcut:` line); the corpus path reads the load. An encumbered Shifter
gets a different AC and CMD on the two twins. `the_twins_agree_on_the_class_armor_class_bonus_of_a_character_in_armor`
covers only unencumbered characters. Not traced to which screen reads the headless value.

### R4-7 (medium, CONFIRMED): a size template's line reads "Adds to size category"
The converter now writes a template's `SIZE:` as a `Number` line on `Other("size category")` (`convert.rs`, diff 1339-1358);
37 template files carry it (`grep -l '"size category"' data/sheet_rules/*/template/*.json | wc -l`). The generic catalog
wording is `"Adds to {target}"` (`sheet_rule_catalog.rs:154`), so the reference library serves the Medium template as
"Value: 4; Adds to size category" (quoted in repin-4 R7). The line sets an ordinal; it adds nothing. The lines are
`print: true`; whether a creature's held template line also reaches its sheet was not traced.

### R4-8 (low, CONFIRMED): the name guard's allow entry is wider than one file's diff
`name_term_guard.py:78`: once the allowed file's hunk starts, every line is skipped until the next `diff --git`, bypassing the
`in_hunk` reset at `:84`. In a `git log -p` stream (the docstring's stated use) the next commit's header and message are
unscanned. The pre-push hook scans one `git show` per commit with the message first, so the hook is not affected. The
exemption is one 1-line file under `data/starfinder-1e/sheet_rules` (hash match over `git ls-files`), skipped whole for
every future regeneration.

### R4-9 (low, PLAUSIBLE): the door's heartbeat can hold a lock forever
`run_tests.sh:174-178`: the beat loop runs while the lock folder exists; only `cleanup` (EXIT trap; INT/TERM trapped) kills
it. If the door dies untrapped (SIGKILL; a parent killed alone under `nohup`/`setsid`), the orphan keeps `beat` fresh, so
the "older than its limit" message never appears and the guest stays held until someone looks. **Two runs cannot take one
guest:** a lock is taken only by `mkdir`, and a stale lock is reported, never taken (`:154-160`).

### R4-10 (low, CONFIRMED): Created creatures saved before `dfb17bea87` keep unadjusted scores
The adjustment is baked at Create only; no load-time migration. A Couatl Created in batch 3 reads Str 10 where a new one
reads Str 20. Not checked: whether the ability budget rows count baked adjustments as bought points (Import has the same
shape).

### R4-11 (low, CONFIRMED, declared shortcut): an item's every-attack line reaches ranged lines only
`feat_skill_bonus_sheet_rules.rs:134` `shortcut:`; this diff spreads it to every ranged weapon and thrown line, so an
item ability on `Attack` now makes ranged and melee lines disagree by its value on more lines than before.

### R4-12 (low): a converter test's filter was widened
`crates/codex-ingest/tests/rules_core_equipment_record_via_converter.rs:403-405` skips every `WEAPONPROF=` chain typed other
than Enhancement. Plausibly needed for the bracers' Proficiency/Competence chains; it also removes any future typed chain
from that check without a count.

---

## 3. Lenses checked with no new finding

- **Re-pins** (repin-4 §3, prefix-4, closeout-4 §1), each against its named change: R1 (book list appended: the two
  `book_status` rows), R2 (16 kit prices, the only `data/rules_tables` change), R3 (trait line now `Text`, the spell on
  `#spell0_ill_omen`, DC 13), R4/R5 (Q1-D2), R6 (11 rows closed by the grown size; the 5 left include a carrying capacity
  that is still wrong on screen, biped ×16 against PCGen's quadruped ×24, listed, not hidden), R7 (property kept with a
  still-bare record), description pins (UE 565 -> 587, ISG 136 -> 138, total 5646 + 22 + 2 = 5670), Elowen Fly 8 -> 7 (her
  printed load is Medium and -3 is worse than the chain shirt's -2: CRB Table 7-4), hub max Dex 4 -> 5 (Armor Training 1),
  the two two-weapon hub tests (now record the off hand, as the new predicate requires), census 28 -> 30 gap tables.
  Each new value follows from its change. None asserts less than before.
- **Ruled rows, sample of 22 across 5 mechanisms** (all 26 new `explained_desktop.tsv` rows but 4): item-spell DCs (Feather
  Fall 11, Fly 14, Freedom of Movement 16 = 10 + level + level/2; Detect Thoughts, see R4-5); arcanist 10 per day 2nd-5th
  `5 5 5 3` (`arcanist_spells_per_day(10)` = 4/4/4/2 plus Int 20's bonus spells; PCGen's 4/3/2/1 is the Prepared table);
  splash weapons (acid, alchemist's fire, oil, holy water: printed die, no Strength; alchemist +Int); thrown stake and
  shuriken (+Str). Each value agrees with the rule its citation names, R4-5 aside. The stale row was removed by `--stale`.
- **Creature race path.** `creature_size` and `creature_speed_rows` return nothing without a monster row
  (`creature_race.rs` `monster_race(..)?`), and Create applies adjustments only when the race has no Create record, so a
  non-creature character is unchanged. Every size reader moved to `character_size` together (receipt, corpus path, sheet,
  print, damage, CMB/CMD, `pf1_adapter.rs:936`), so the `expect` in `pf1_adapter.rs` still cannot fire.
- **D-47 lines.** A stowed copy's damage row is `in_hand: false`; two-weapon rows read the recorded slot, so a stowed weapon
  is never wielded. A same-kind copy in hand wins its id (`carried_weapon_combat_rows` filter). Only R4-2 found.
- **spell_use rows.** Class SLA lines keep their line's own caster level and DC; the class key comes from the holding
  class. The label-dedupe (`"Fly (Fly)"`) is a declared shortcut and changes only words.
- **Saved-file shape.** No serde change; `weapon_line_states` is read-only. Old saves: R4-10.
- **Other rule systems.** No file of the third rule system in the diff. SF: the import's skill-pick read (`offered_skill_picks`) is SF-package
  only; the regenerated SF package passed run 4 apart from nothing SF-specific. The class AC and load changes are PF-only.
- **verify.sh.** `--no-fail-fast` on the desktop stage runs more suites; the stage still fails on any red one.
- **Stubs.** `grep -nE "^\+.*(todo!|unimplemented!|would have|=> \{\})"` on the diff: 0. Six new `shortcut:` lines; R4-1 is
  one of them reaching a screen.
- **Drone.** No drone code changed (Q5-drone.md §1); waits on a ruling.

## 4. Refuted (checked, not kept)

- "A template's size moves an ordinary PC's size." `creature_size` needs a monster row.
- "The Spriggan is always Large." Its Size Alteration template is not granted (only `_tokens.json`, `_vars` and its own
  files name it).
- "The Shifter's new magnitude is wrong." It matches PCGen's two halves (section 1).
- "Two door runs can share a guest." `mkdir` only; stale locks are never taken.
- "A lookup-order change moved numbers nobody pinned." None shipped (closeout-4 §2).
- "The ruled_rows `--stale` drop can remove a live row." It drops only rows the gate names stale, matched on all four cells.

## 5. What I did not read or check

- Generated data (`data/**`, regenerated packages, difference TSVs beyond the rows quoted, goldens, `.pcg` fixtures,
  `spec.json`), `Q1-*.md`, `Q3b-lookup-order.md`, `mid-merge-4.md`, `d49count.py` and its lists, the run-4 logs.
- Whether R4-7's lines reach a creature's sheet or print; whether a stock mithral record exists for R4-3's mithral point;
  which screen reads the headless AC (R4-6); Shifter and Wilder archetypes; whether any classifier row other than those
  quoted belongs to R4-1.
- No cargo run. Every figure comes from code reading, `git grep`/`awk`/`python3` over the tree as given, or the cited
  handoff files.
