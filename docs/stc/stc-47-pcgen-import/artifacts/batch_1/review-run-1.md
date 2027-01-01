# STC-47 batch 1: damage review of the merged diff

Read-only review. Tree `/home/ubuntu/workspace/repos/codex/.worktrees/stc47-batch1`, branch `stc47/batch1`
@ `0f53bbbb23`. Diff read: `git diff origin/tranche-47...origin/stc47/batch1 -- src crates apps scripts`
(77 files, +5901/-662; 9288 diff lines). Also read: `plan.md`, `decisions.md` §7.10-§7.11,
`integration-report.md`, and the failure text in `verify-logs/{slow,desktop}.log`. No cargo was run. No file in
the repo was written.

Lens: what the per-packet unit tests did not see. I tried to disprove each finding. A finding that did not
survive is listed under "Refuted" at the end.

Severity: **high** means a wrong number or a wrong line that ships to the screen or print. **medium** means a
wrong label, a broken guard, or a ruling that is not met. **low** means hygiene.

---

## Findings

### F-1 (high, CONFIRMED): the converted casting table ignores each rule's `applies` gate, and the shipped known rows use it
`src/rules_core/pilot_compute/class_casting_tables.rs:110-131` (`converted_class_table`) adds up every held
`SpellCell`/`SpellsKnown` line for the class. It never evaluates `rule.applies`. Its consumer is
`spellcasting.rs:741-744`: "Known: the hand table, else the converted class record's". So any casting class with
no hand known-table prints known-spell counts that include cells gated on a higher class level.
- Scenario: a class whose record has `#spells_known_N` lines that apply from level 4. At level 1 those lines are
  still summed into `spells_known.spell_level_*`, so the Spells tab and the print show too many known spells.
- Evidence: the proof test `converted_table_proof_tests::every_class_with_a_converted_cast_or_known_table_equals_its_hand_table`
  fails with 1936 departures (integration report §5, the root-full table).
- Why the unit tests missed it: packet C's tests ran classes that have a hand table, so the `else` branch was
  never taken. The report files it as a C defect, but it does not say the defect is in a shipped path. It is.

### F-2 (high, CONFIRMED, already in the report): the headless twin and the sheet disagree on melee
`apps/desktop/src-tauri/src/pf1_adapter.rs:831-849` now builds the sheet's melee from `baseline_attack_rows`,
which has no weapon term (ruling Q-E1.7-1). `src/rules_core/pilot_compute/combat.rs:1048`
`compute_combat_baseline` (the headless path) still counts the weapon.
- Scenario: a Fighter 3 with a longsword gets headless melee 8 and sheet melee 7
  (`no_required_gear_both_twins_read_the_same_loadout`, left `(8, 13)`, right `(7, 13)`).
- Every reader of `receipt.computation` gets a different `combat.baseline_melee_attack_bonus` from the one the
  player reads. AGENTS.md says "A magnitude is not wired until it moves on the twin the player reads".
- This was left open on purpose (A3 -> A2 needsOtherFiles, not applied). It must close before any re-pin.

### F-3 (high, CONFIRMED): seeds and old saves carry an Absent `item:shield`, which now resolves to `Shield (Heavy/Steel)`
`src/rules_core/equipment_resolver.rs:~150-165` (e4.7, merged in P0) adds a fallback. A legacy `item:<slug>`
resolves to the record whose identity normalizes to the same slug; when several match, the lexically least wins.
- Scenario: the starter seeds (and any old save) hold `item:shield` as Absent. It now answers
  `Shield (Heavy/Steel)`. `enhancement_rows_every_armor_and_shield_offer_reaches_the_sheet_corpus` reports "a
  record answering it would list a shield they do not hold", and `corpus_fixtures` returns
  `Some("Shield (Heavy/Steel)")` where it expects `None`.
- Side effect on the market: `Shield (Light/Steel/Quickdraw)` and `Shield (Light/Wooden/Quickdraw)` no longer
  resolve (`worn_vs_carried_every_market_row_resolves_on_the_sheet_corpus`).
- "Least identity wins" turns a generic slug into one specific item with no data behind the choice. The
  report puts this on the base (P0/e4.7) but did not confirm it there. It is in this merge, so it ships with
  the batch.

### F-4 (medium, CONFIRMED): ruling Q2 ("show it as granted") is met only in the comparison; no screen or print block reads the new rows
`src/rules_core/pilot_compute/class_shared_core.rs:117-219` (`held_record_rows`) emits `feat.granted.<feat>`
("granted by the worn <item>") and `senses.<sense>`. The hub adds them at `character_hub.rs:3110/3948`.
- Readers: none in `apps/desktop/src/**` (TS) or `print/blocks/**`. Command:
  `grep -rn "feat\.granted\.\|senses\." apps/desktop/src apps/desktop/src-tauri/src/print` finds only a test.
  The Feats panel and print `feats.rs` read selected feats and budgets. The vision cell (`core.rs:70-76`,
  `CharacterSheet.tsx:3997`) still reads only the Minesight row.
- Scenario: a character wearing the bracers gets a row the comparison counts as closed (166 rows on Q2), but
  the player sees no granted Improved Critical line. The same goes for darkvision from goggles. Decisions §7.11
  Q2 says "The sheet shows a granted feat line that names the item". Today only the parity reader sees it.

### F-5 (medium, CONFIRMED): two failures the report triaged as "defect" are stale tests; the code is right
- `pf1_adapter.rs:1726-1730` asserts `(armor, dex, misc, deflection) == (4, 1, 1, 0)`, so Dodge in misc. The log
  shows `misc 0`, `dodge 1`. That is the intended A1 change (`ArmorClassPart::Dodge`). The report says "Aldric's
  Dodge +1 is in neither dodge nor misc", which is false.
- `print_pf_blocks.rs:1702` `PARTS: [..; 7]` has no `Dodge`, so its own sum is 15 against AC 16. The print block
  `core.rs:179` prints 8 labels including Dodge. The report says "the AC box still prints 7 labels", which is
  false. It is a moved pin.
- `worn_vs_carried_a_carried_item_moves_no_number_on_the_sheet` (Heavy Wooden Shield): diffing the logged
  left/right JSON shows the only extra row is `combat.weapon_base_damage.heavywoodenshield`. The bash line is
  not the cause, as the report guessed. `character_hub.rs:3199-3202` emits `weapon_base_damage` for every
  breakdown, carried ones included, without `CARRIED_WEAPON_ROW_NOTE`. So the test's carried filter
  (`character_hub.rs:13510-13523`) cannot drop it. This is a small real defect (an unmarked row for a stowed
  item). It is not the bash line.
- Effect: the "61 defects / 132 moved pins" count is off by at least 2. Fixing to the report's guesses would
  rework correct code.

### F-6 (medium, PLAUSIBLE): B1's item armour lines (EQMOD `BONUS:COMBAT|AC`) and the corpus enhancement may both reach the sheet
B1 lowers built-in EQMOD armour bonuses into `Ac`-targeted sheet lines (`convert.rs`, the "EQMOD" arm). The
corpus path already folds armour enhancement into `defense.armor_class.armor`. The note B1 -> A1 "item AC lines
must not double-count the corpus enhancement" was not applied (report §2).
- What I checked: no engine fold sums `BonusTarget::Ac` (`grep -rn "BonusTarget::Ac\b"` finds only the catalog
  label and `conditional_notes.rs:122`). So the AC number is not doubled today. But
  `conditional_notes_census` moved Ac 178 -> 188, so up to 10 item AC lines can now appear as Conditional
  Bonuses entries when their line has a condition. A player could add them on top of an AC that already holds
  them.
- I did not confirm a concrete item that prints this way. This is the F6 double-count risk the plan named.
  F6 itself (the widened typed fold) was **not built**: no diff touches `feat_skill_bonus_sheet_rules.rs` or
  `equipment_effects.rs`. So the main double-count hazard in the brief did not land in this batch.

### F-7 (medium, CONFIRMED): Pack B (Starfinder) output moved because of B1's regeneration
`data/starfinder-1e/sheet_rules/core/ability/skill_expertise.json` gains
`granted_by: core:ability:envoy_class_feature_expertise`. SF-Envoy-3 now prints `core:ability:skill_expertise`,
which the print's grant check says is not granted (`sf_sheet_print.rs:415`), and the frontend SF fixture is
stale (`sf_adapter.rs:1289`).
- Scenario: every SF Envoy sheet changes. Whether the new grant is right (Expertise grants a Sense Motive
  expertise automatically) needs a rule-text check before the fixture is re-pinned. Re-pinning would make
  whichever side is wrong permanent.
- The Pack B adapter (`the Pack B adapter file`) reads none of the changed shared symbols
  (`ArmorClassPart`, the weapon line producers, `held_record_rows`, `multiclass_member`, `SPECIALTY_FAMILIES`).
  I found no break there.

### F-8 (medium, CONFIRMED, already in the report): casting rows past level 20 and a second caster-level row
Packet C emits `class_chassis.<class>.*` at level 21 (45 failures plus
`no_caster_level_is_grounded_above_pf1s_twentieth_level`), and the paladin gains a second caster-level row.
These are wrong rows on a shipped path (C's emitter). I note them here only because a bulk re-pin of the 102
"moved pin" multiclass rows next to them could swallow them.

### F-9 (medium, CONFIRMED): the old-save skill migration runs on one load path only and is not persisted
`skill_allocation.rs:1053-1062` `family_ranks_to_one_specialty` is called only at `character_hub.rs:3043`
(`load_saved_character_and_weapon_copies_at_root`). There are 164 `SavedCharacterStore::load(` sites in the hub
(`grep -c`).
- Scenario: an old save with ranks on `skill:perform`, then a level-up (`level_up_character_at_root`) or any
  path that reads the envelope directly. That path still sees `skill:perform`, a family id that no longer has a
  sheet row (`specialty_family("skill:perform") == None`). Those ranks can be counted in the budget but shown
  on no row, or written back beside the migrated `skill:perform_untrained` ranks once the dialog saves.
- I did not trace the level-up path to a wrong number. The migration is the only guard, and it sits on one
  entry point.

### F-10 (low, CONFIRMED): the engine reads a test fixture at compile time
`src/rules_core/pilot_compute/multiclass_fold.rs:244`:
`include_str!("../../../tests/fixtures/rules_core/declared-prestige-save-shapes.json")`, written by
`scripts/declared_prestige_save_shapes.py` from the oracle. Prestige save shapes in a shipped build come from a
`tests/fixtures` file. The no-stub doctrine bars "fixture-only data in production paths". The file belongs under
`data/`, with its provenance kept. This came in with E4.2 in P0.

### F-11 (low, CONFIRMED): a check that is not independent
`crates/codex-ingest/tests/rules_core_equipment_record_via_converter.rs:240-253` checks the converter's armour
check penalty against `data/armor_check_overrides/armor-check-penalties.json`. The converter reads that same
map, so the check proves nothing about the map's values. The negative control
`a_records_own_bonus_combat_ac_chain_outranks_the_tempbonus_fallback` was deleted. That is fair, since the
fallback is gone. No test now covers a record that has both `BONUS:COMBAT|AC` and `TEMPBONUS`.

### F-12 (low, CONFIRMED): package names in code
94 added lines in 34 files name `STC-47` or "batch 1" (awk over the diff:
`awk '/^\+\+\+ /{f=$2} /^\+/&&!/^\+\+\+/&&/STC-47|stc-47|batch 1/{n++;fs[f]++} END{print n; for(k in fs)c++; print c}'`).
Most are comments, which the guard does not count. Three are in string or data and one is a package path
(`pf1_adapter.rs:2071,2102`, `print_pf_blocks.rs:811`, `ruled_rows.py:22`), and those fail
`package-name-guard`. This breaks the standing rule "code must not reference packages".

### F-13 (low, nit): print page-1 Skills still sums ranks itself
`print/blocks/skills.rs:37-42` sums `skill_allocations` for the "Ranks with no Skills panel total" note. The
breakdown block was cleaned (it reads `skill.ranks.<s>` now). Page 1 was not. This only affects the fallback
note, and no total is summed. The AC box, the Melee/Ranged lines and the skill breakdown print engine rows
only (lens 7 otherwise clean).

---

## Lens results with no finding

- **(2) Weapon row id change, all readers.** The first copy keeps `<slug>`, and further copies are
  `<slug>.<n>`. The readers (`weaponsTabModel.ts`, `print/blocks/gear.rs`, the hub `copy_row`, the parity
  `Tail::Weapon`) all switched to the line id. Iterative rows are `<line>.<k>` with k from 1, so
  `dagger.1` (copy 0, attack 1) and `dagger.1.1` (copy 1, attack 1) do not collide in exact-id lookups.
  `corpus_weapon_attack_rows`' cursor relies on `compute_equipment_effects` keeping selection order, and it
  does (`equipment_effects.rs:487`). Not proven: the engine numbers per producer (table path by stat-block
  key, corpus path by record key), while the hub numbers per breakdown (`weapon_copy_lines`). They agree when
  every same-kind copy goes through one producer. I found no input where they split, but no test covers a
  kind held as one table copy plus one corpus variant of the same normalized name.
- **(3) Saved-file shape.** Only one serde change: `RaceCreationChassisDto.monster` with `#[serde(default)]`.
  That is backward-compatible. No persisted structure stores explanation or weapon row ids
  (`grep` over `saved_character*` and `character_custom.rs`).
- **(5) Stubs.** No empty handlers, `todo!`, `unimplemented!`, or "would have" strings in the added lines
  (grep over the diff).
- **(6) Weakened tests.** Pins that moved with a ruling (Q-5b multiclass saves, Q-E1.7-1 melee) changed their
  messages to name the ruling. That is acceptable. See F-11 for the one non-independent check.
  `load_saved_character_carries_every_explanation_detail_verbatim` (220 vs 67) is a partition allow-list that
  lacks the new hub rows. When it is re-pinned, widen it by named prefixes, not by count, or it stops guarding.

## Refuted (checked, not kept)

- "The total-part rows go stale after worn items move a total." `move_parts_with_worn_custom_totals`
  (`character_hub.rs:3503`) moves melee/ranged/initiative misc and the iterative rows. The pf1 adapter calls
  `upsert_total_part_rows` after the worn-item save and attack adds (`pf1_adapter.rs:931`).
- "`skill.misc` misses traits or worn items." The `skill.trait_modifier` rows go in before
  `push_skill_total_rows` (hub 3194 then 3233), and misc is `total - ranks - ability`.
- "The custom Dodge bonus lands in misc." `ArmorClassPart::of_bonus_type("Dodge")` now maps to Dodge, so
  `character_custom.rs:612-618` follows it.
- "The A1 fold double counts." The fold was not widened (see F-6), and the new A1 rows (`feat.granted`,
  `senses`, DR, total parts) have value 1, a range, or are derived from totals. None of them feeds a total.

## What I did not read or check

- Generated data (`data/**`, 8969 SF rule files, the PF regeneration) apart from the three envoy records.
- `character_hub.rs` diff in full (1079 lines). I read the weapon line assembly, the skill parts, the worn-item
  part moving and the load-time migration. I did not read the armour and shield line rows
  (`push_armor_and_shield_rows`), level/SR rows, or slowed speed.
- `spell_use.rs`, `class_occult_and_psionic.rs`, `class_sorcerer_wizard.rs`, `race_resolver.rs`,
  `race_creation.rs`, packet D's `pcg_import/map.rs`, packet E's `make_build_characters.py`,
  `rename_equipment_records.py`, the TS dialogs (`SkillAllocationDialog.tsx`, `CreateCharacterForm.tsx`).
- The desktop integration suites (`apps/desktop/src-tauri/tests/*`, e.g. `old_save_loads_unchanged.rs:183`,
  which filters `defense.armor_class.*` by prefix and will count the new `base` row as a part). They did not run
  in the full run either.
- Whether the SF skill_expertise grant is rule-correct (F-7), and whether any EQMOD AC line prints as a
  conditional note (F-6).
