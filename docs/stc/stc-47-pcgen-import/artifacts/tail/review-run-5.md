# STC-47 tail: damage review of the tail diff

Read-only review. Tree `/home/ubuntu/workspace/repos/codex/.worktrees/stc47-batch1`, branch `stc47/batch1` @ `3dc9117b4c`
(= `origin/stc47/batch1`, tree clean). Diff read: `git diff 2373ca0e61...origin/stc47/batch1 -- src crates apps scripts`
(1126 lines, all read; 14 commits by `git log --oneline 2373ca0e61..origin/stc47/batch1 | wc -l`), plus the
`tests/` part of the same diff (census comment, `difference-count.txt`, 72 lines of `differences-sheet.tsv`). Also read:
`batch4/review-4.md`, `tail/merge-tail.md`, `tail/closeout-tail.md`, `tail/B-feat-names-that-move.tsv`, the tail of
`tail/B-proof2.log`. No cargo, no repo write. Severity as in runs 1 to 4: **high** = a wrong number or line on screen or
print; **medium** = a wrong twin, a broken guard, a false claim in shipping code; **low** = hygiene or a weak test.

---

## 1. Run-4 findings and R3-6 at `3dc9117b4c`

| ID | Status | Evidence |
|---|---|---|
| R3-6 book-order shadowing | **Closed for feats whose first book is dated; residue declared** | `sheet_rule.rs:1392-1404` `find`: Core first, else for `feat` the newest dated printing. The `shortcut:` at `:1401` keeps the first book when that book is undated (mythic, unchained, core_essentials) and for every other kind. So the 21 names where `mythic_adventures` sorts first still resolve to the mythic record (merge-tail §4, "needs a lead ruling"). 7 names moved (`B-feat-names-that-move.tsv` rows whose old winner is not `mythic_adventures`: aquatic_combatant, aquatic_spell, desert_dweller, extended_animal_focus, feral_combat_training, one_eye_open, tribal_hunter). New finding on one of them: T-3. |
| R4-1 two loads | **Closed on the load path and Recompute; still true on the mutation responses (T-1)** | `character_hub.rs:3190` holds the sheet load for the whole of `load_saved_character_and_weapon_copies_at_root`; `push_armor_and_shield_rows` (`:3354`) and `push_skill_total_rows` (`:3759`) run inside it. `recomputeCharacter.rs:116-118` holds it too. `pilot_compute_corpus.rs:1149` falls back to the engine's own weighing when nothing is held, and the mutation commands hold nothing. |
| R4-2 carried item counts as worn | **Closed** | `pilot_compute_corpus.rs:1077` promotes only `is_weapon_in_hand || is_bash_line`. Test `a_carried_bow_s_line_takes_only_the_bow_in_hand` (`:1981`) puts the bracers in the backpack. No other carried-to-worn promotion in shipping code (`git grep "active_state: ActiveState::EquippedActive, ..selection.clone()"`: one hit, this line). |
| R4-3 named armour | **Closed on the corpus path and the speed row; the headless twin still reads the old way (T-2)** | `class_shared_core.rs:1807-1850` falls back to the resolved record, then the base item, reads `ArmorProf<weight>` first, and reads the record's own mithral EQMOD. Only when `corpus` is `Some`. `combat.rs:1261` passes `None`. Barding: see §3. |
| R4-4 Psionic Body caller | **Closed** | `character_hub.rs:3906-3914` passes `granted_feats(..)`; test `hit_points_max_counts_a_granted_psionic_feat_for_psionic_body`. Residue (pre-existing, low): Toughness reads selected feats only (`feat_effects.rs:124`), so a granted Toughness adds nothing. |
| R4-5 item spell DC lowest level | **Still true (needs a ruling)** | `spell_use.rs:171` unchanged. |
| R4-6 headless reads a light load | **Closed for the load gate** | `combat.rs:1260` reads `sheet_load()`; `pilot_compute_corpus.rs:192-196` holds its own load around the base chassis. Test `the_twins_agree_on_the_class_armor_class_bonus_of_an_encumbered_character`. The armour-reading half of the same twin is T-2. |
| R4-7 "Adds to size category" | **Closed** | `sheet_rule_catalog.rs:154-157`; the only `"Adds to"` producer in `src` and `apps` (`git grep -n '"Adds to\|Adds to {'`). Fine 0 to Colossal 8 matches PCGen's ordinals (Medium 4). |
| R4-8 name guard allow entry | **Closed** | `name_term_guard.py:79-82` ends the allowed hunk at the first line that is not a hunk, context, `+`, `-` or `\` line; test `test_the_allowed_hunk_ends_at_the_next_commit_header_of_a_log_stream`. |
| R4-9 heartbeat | **Closed** | `run_tests.sh:177` `kill -0 "$$"` (`$$` stays the door's PID in the subshell); test `test_a_killed_door_leaves_no_beating_lock_behind`. |
| R4-10 old Created creatures | **Still true** | No migration in the diff; adjustment still only at Create (`character_hub.rs:2018`). |
| R4-11 every-attack line, ranged only | **Still true (declared)** | `feat_skill_bonus_sheet_rules.rs:134` `shortcut:` unchanged. |
| R4-12 converter test filter | **Still true** | `crates/codex-ingest/tests/rules_core_equipment_record_via_converter.rs:403-405` unchanged. |

---

## 2. New findings (tail diff)

### T-1 (high, CONFIRMED by code reading): a mutation's response still computes the Armor Class from the second load, and the sheet shows it
The load is held only in `load_saved_character_and_weapon_copies_at_root` and `recompute_character_at_root`. Every
mutation command computes its snapshot with nothing held: `pf1_adapter.rs:1156`
`mutate_saved_character_gated_at_root` -> `resolve_unified_pilot_snapshot` -> `compute_combat_baseline_from_corpus` ->
`carried_load` (`pilot_compute_corpus.rs:612`), which then weighs with no sizes, pieces, weight overrides, containers or
created items (`:1149-1155`). Level-up, add feat, set skill allocations and the other callers of
`toCharacterMutationRefresh` (`CharacterSheet.tsx:2993, 3050, 3066, 3266, 3356, 3938`) put that response's `snapshot`
in `detail` (`characterSheetRefresh.ts:95`), and the AC tile reads it (`CharacterSheet.tsx:3963`
`recomputed?.baselineArmorClass ?? snapshot?.baselineArmorClass`; `recomputed` is cleared on every `detail` change,
`:2932-2934`). `refreshEngineRecords` (`:3853`) reloads only the explanations, not the snapshot.
- Scenario: pf_Rogue (Halfling, 36.91 lb against a light limit of 37, the run-4 case the tail closed). Open the sheet:
  AC 27, touch 20 (one load, light). Add a skill rank: the AC tile shows 24 (the engine weighs her Small gear at Medium
  size and caps Dex at 3) while touch, flat-footed and the skills, reloaded from `load_saved_character`, stay at the light
  load. Before the tail both read 24; now one screen holds both loads until the sheet is reopened.
- Same shape, not traced to a screen: create, clone and import responses (`character_hub.rs:2357, 2454, 9182`;
  `buildCreateCharacterOutcomeSurface.ts:109` prints the response's Armor Class), the draft preview's load
  (`character_hub.rs:2284`).
- Refutation tried: does any mutation path re-read the snapshot from `load_saved_character`? Only the equipment ones
  (`CharacterSheet.tsx:3798, 3811, 3897`). Does a hold leak in from an outer frame? No: the hold is thread-local and only
  the two functions above take it.
- Fix at the source: hold `sheet_load_at_root` inside `mutate_saved_character_gated_at_root` (and create/import), or
  have the mutation responses carry the reloaded snapshot. No test covers a mutation's AC under a near-limit load.

### T-2 (medium, CONFIRMED by code reading): the CMD row's own words state a class bonus its number does not hold, for the named armour R4-3 fixed
`combat.rs:1261` `worn_defense(input, None, encumbered)`: the headless path never gets the corpus fallback, the
record's own mithral EQMOD, or the base item. It writes `defense.combat_maneuver_defense` with detail
"... (+{armor_class_bonuses_on_cmd}, ...) = {total}" (`combat.rs:1568-1585`). `upsert_corpus_aware_combat_explanations`
(`pf1_adapter.rs:1005-1030`) replaces the **value** with the corpus path's (which reads the fallback) and keeps the
headless **detail** on purpose ("`CharacterSheet.tsx` renders `detail` verbatim as a rules citation").
- Scenario A: Brawler 18 in Dwarven Plate (`core_rulebook/equipment/dwarven_plate.json` tags `['LesserMajor']`). Corpus:
  heavy armour, AC Bonus off AC and CMD. Headless: nothing worn, so its CMD words say "+4 ... = N+4" beside the value N.
- Scenario B: Swashbuckler 14 in Breastplate of Vanishing (tags `Armor, ArmorProfMedium, Medium`; mithral only in its
  own EQMODs). Corpus: light, Nimble +3 stays. Headless: medium, so the words leave out +3 and state a total 3 lower than
  the value beside them.
- Before the tail both twins read "nothing worn" / "medium" alike; the tail moved only the corpus twin. The twin tests
  (`class_shared_core.rs:4692`, `:4786`) call `worn_defense(.., None, ..)` on both sides, so they cannot see it.
- Fix: pass the corpus to the headless path, or make the class-bonus reader take the corpus path's `WornDefense`.

### T-3 (medium, PLAUSIBLE, needs a ruling): Feral Combat Training now resolves to a third-party book's different feat
`find("feat", "feral_combat_training")` moved from `ultimate_combat` (2011-01) to `ultimate_psionics` (2013-12)
(`B-feat-names-that-move.tsv`; `BOOK_SOURCE_DATES`, `sheet_rule.rs:969-1007`). The two records are not a reprint:
`diff` of the two JSON files shows the benefit text adds "as well as effects that augment an unarmed strike", and the
Ultimate Psionics record has none of the Ultimate Combat record's `granted_by` entries (Swashbuckler bonus feat choice,
Brawler Martial Flexibility). So a Paizo character holding the feat prints the third-party benefit line; no test pins the
text. Whether a bonus-feat pick or the held set reads the resolved record's `granted_by` was not traced. The
"newest printing" rule treats a later publisher's variant as a reprint; the census of the 7 moved names has only this one
across publishers.

### T-4 (low, CONFIRMED): the onboarding checker's race places now key off our own output
`book_onboarding_check.py:202-203` drops `race` from the oracle's kinds when `data/corpus/<book>/race` is absent. A
book whose race records the oracle lists but whose conversion wrote none is no longer faulted on `race_corpus_books`;
the test now asserts exactly that (`test_book_onboarding_check.py:127`). This is ruling D-52 as quoted in closeout-tail
§4; it is still a guard that cannot see the failure it was built for. Not checked whether another place catches a book
with no race folder.

### T-5 (low, CONFIRMED): Recompute can now write the sets file
`sheet_load_at_root` (`character_hub.rs:3146-3156`) calls `equipment_sets_at_root`, which saves a Default set for a save
that has none (`:6751-6753`). `recompute_character_at_root`'s doc says it "never mutates"; it now can, for an old save
opened by Recompute before any load. The write is the same one the load path makes, so no number changes.

### T-6 (low, PLAUSIBLE): barding worn by the character now reads as armour
The new fallback reads a record's base item for any record lacking `Armor`/`Shield`. Barding records carry
`['Barding', 'Mount']` (e.g. `adventurers_guide/equipment/hellknight_half_plate_barding.json`); if one is
`EquippedActive` on the character, the class gate drops Brawler AC Bonus and the speed row slows. On a mount it projects
`Absent` (`equipment_sets.rs:423-431`), so this needs a character who marks barding worn; not checked whether the slot
rules or the import allow it.

### Pre-existing, kept for the record
- Label shadows slug in the feat prerequisite index (merge-tail §4): 6 Mythic Adventures names whose real feat gate is
  never checked. The new test skips them with a `shortcut:` (`feat_prereqs.rs:666`). Medium, pre-existing.

---

## 3. Lenses checked with no new finding

- **One load, containers / created items / no sets file / old saves.** `sheet_weighing` (`character_hub.rs:3098-3135`) is
  the old inline weighing moved verbatim (pieces, sizes, overrides, factors, created items by active set), and the load
  row, the speed row (`:3336-3337`), the armour rows and the skills now read the same `encumbrance.level`. A save with no
  sets file gets its Default set before weighing (as before). The belt case (Strength raised by a worn item) is weighed
  from `sheet_input` and tested (`the_armor_check_penalty_row_and_the_skills_read_one_load_with_a_strength_belt`). Nested
  holds restore the outer value (test in `encumbrance.rs`). No thread spawn on the compute path (`thread::scope` uses in
  `ability_budget.rs` are test-only). Residue: T-1.
- **Speed reader.** `worn_armor_weight` now calls `worn_defense(.., Some(corpus), false)`; Elven Chain reads light for
  speed (CRB "treated in all ways as light armor"), named suits read their base item. Copy-modifier mithral is now
  matched by the `Material ~ Mithril ~ Armor` prefix, not by the modifier record's `Mithral` grant; the data's armour
  mithral forms are all that prefix (`git grep -h -o -i '"Material ~ Mith[a-z]* ~ [^"]*"' -- data`).
- **Carried-weapon promotion.** Splash and thrown items have damage dice so stay promoted; ammunition and gear do not.
- **Psionic Body.** `granted_feats` excludes chosen feats by its contract, so no double count.
- **Feat lookup order.** Moved names: 7 (above). Only Aquatic Combatant changes a number (pinned by
  `a_feat_two_books_print_resolves_to_the_newer_printing_and_its_swim_bonus`); text changes for 6 with no pin, of which
  only T-3 is not a same-publisher reprint. Prereq index now follows `find` (test `the_prerequisite_index_keeps_...`).
- **Re-pins**, each against its named fix: Fighter eligible 547 -> 545 (only Extended Animal Focus's 2 rows leave: the
  newer printing needs Animal Focus); parity lists 504 -> 436 (the 70 removed rows are all armour check, max Dex, AC and
  Dex/armour-check skill rows of pf_Rogue, summoner, brawler, fighter, skald; the 2 changed rows are pf_Rogue Disable
  Device losing exactly 3); `verify-baselines.env` five floors raised to run 5's counts, none lowered (later assignment
  wins). Each follows from its fix; none asserts less.
- **Tests weakened or deleted.** Removed assert lines in the diff: 3, each the re-pin or a signature change
  (`worn_defense` gained an argument). 13 tests added. `test_book_onboarding_check` expectation change is T-4.
- **Stubs.** `grep -nE "^\+.*(todo!|unimplemented!|would have|=> \{\}|#\[ignore)"` over the diff: 0.
- **Name guard / door / census.** As in §1; census `mode_dir` is defined before use (`equipment_name_census.py:395`).

## 4. Refuted (checked, not kept)

- "The CMD number is wrong for named armour." The adapter replaces the value with the corpus path's; only the words are
  wrong (T-2).
- "The mythic names moved." The shortcut keeps an undated first book, so they did not; the tsv lists candidates.
- "Recompute reads a different load from the sheet." Same weighing, same raised input.

## 5. What I did not read or check

- Docs diffs, generated data, the parity tables, run logs other than `B-proof2.log`'s tail, `arch-claims.md`.
- Whether create, clone or import responses' Armor Class reaches a screen other than the create outcome surface (T-1).
- Whether the held set or bonus-feat picks read the resolved record's `granted_by` (T-3); whether barding can be worn
  by the character (T-6); the print path's source for AC after a mutation.
- No cargo run. Every figure comes from code reading, `git grep`/`awk`/`python3`, or the cited handoff files.
