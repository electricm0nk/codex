# STC-47 batch 2: damage review of the batch-2 diff

Read-only review. Tree `/home/ubuntu/workspace/repos/codex/.worktrees/stc47-batch1`, branch `stc47/batch1` @ `eb1d69d4d8`
(= `origin/stc47/batch1`). Diff read: `git diff 0f53bbbb23...origin/stc47/batch1 -- src crates apps scripts`, code only
(generated `*.tsv` / `*.json` data skipped; 63 files, +2983/-528 by `--stat`). Also read: batch-1 `review.md` (F-1..F-13),
`artifacts/batch_2/integration-report-2.md`, `batch2/repin.md`. No cargo was run; no repo file was written.

Severity as in run 1: **high** = wrong number or line on screen/print; **medium** = wrong twin, broken guard, unmet
ruling, unexplained baseline; **low** = hygiene / weak test. Each kept finding was tried against the code first;
refuted ones are listed at the end.

---

## 1. Run-1 findings at this head

| ID | Status | Evidence (file:line at `eb1d69d4d8`) |
|---|---|---|
| F-1 converted table ignores `applies` | **Closed** | `class_casting_tables.rs:128-130` checks `evaluate_applies(...).includes()`; test `a_converted_class_row_counts_only_where_its_gate_passes`; repin.md §3 D5 reports the proof test green (lib2.log). |
| F-2 headless vs sheet melee | **Half closed; residue still true** | Headless now BAB+Str+size (`combat.rs:1166-1170`) = the sheet's `baseline_attack_rows`. But the corpus path's `CorpusAwareCombat.melee_attack_bonus` still adds Weapon Focus, Weapon Training and the -4 (`pilot_compute_corpus.rs:636-659`). It is the third twin: read as the snapshot fallback (`pf1_adapter.rs:842`) and written as the row when none exists (`pf1_adapter.rs:1070-1074`). 5 `ingest-full` tests red on it (report §3: "corpus path 5, fixed path 4"). Fix the source (drop the weapon terms there), not the 5 pins. |
| F-3 `item:shield` resolves to one shield | **Closed** | `equipment_resolver.rs:153-179` `the_one_identity` answers none for several identities; legacy stage runs after exact keys (`:589-591`, `:434-439`); two tests. Market Quickdraw side effect not re-checked. |
| F-4 granted feats / senses unread | **Closed** | Feats tab `CharacterSheet.tsx:2460-2465` + `grantedLinesModel.ts`; print `print/blocks/feats.rs:75-78`; Vision `core.rs:77-90` and `CharacterSheet.tsx:4016`. Tests in `grantedLinesModel.test.ts`, `AbilitiesTab.test.ts`, `print_pf_blocks.rs:567`. |
| F-5 stale tests (Dodge part, 7 parts, carried base-damage row) | **Closed** | `pf1_adapter.rs:1727-1729` (dodge 1, misc 0); `print_pf_blocks.rs:1744-1753` 8 parts; carried note on `weapon_base_damage` (`damage_total.rs:2148-2151`, hub `character_hub.rs:3216-3221`). |
| F-6 EQMOD item AC lines may double count | **Still a risk, not confirmed** | Still no engine fold of `BonusTarget::Ac` (only `conditional_notes.rs:122`, catalog label). B1's lines now append after the item's own (`convert.rs:1586-1590`). No concrete item checked to print as a Conditional Bonus over an AC already holding it. |
| F-7 SF Envoy `skill_expertise` | **Still true** | repin.md D2 open; `sf_sheet_print.rs:415` test red; fixture rewrite correctly not committed. Rule-text check still not done. |
| F-8 casting past 20 / second caster-level row | **Closed** | `spellcasting.rs:708-710` (`level > 20` skip); `casting_key` maps `partial_caster.effective_caster_level` (`:820-822`); tests `a_class_past_its_twentieth_level_has_no_casting_block`, `a_partial_caster_keeps_its_own_caster_level_row_and_gains_no_second`. |
| F-9 skill migration on one path | **Closed** (see N-4 for the dead code it left) | `local_store.rs:172-175` migrates on every PF load. |
| F-10 engine reads a test fixture | **Closed** | `multiclass_fold.rs:237` reads `data/class_saves/declared-prestige-save-shapes.json`; script writes there (`declared_prestige_save_shapes.py:39`); test `the_declared_prestige_save_table_ships_under_data`. |
| F-11 non-independent ACP check | **Closed by naming** | `rules_core_equipment_record_via_converter.rs:237-241` now says it proves only that the map is read and points at `ir_converter::tests::every_armor_check_override_is_the_number_its_record_prints` (exists). The deleted TEMPBONUS+`BONUS:COMBAT|AC` negative control is not restored. |
| F-12 package names in code | **Partly closed** | Guard passes (report §2); `ruled_rows.py:24-25` globs `stc-*-pcgen-import`. Still 40 lines naming STC-47 under src/apps/scripts (`git grep -n "STC-47\|stc-47\|stc47" origin/stc47/batch1 -- src crates apps scripts ':!*.tsv' ':!*.md' \| awk 'END{print NR}'`), mostly comments from E4.1/E4.2/E5.1 (e.g. `contract.rs:551`, `race_resolver.rs:1367`, `class_dispatch.rs:71`, `trait_effects.rs:1011`). This diff adds one more prose mention: `verify-baselines.env:4497` "batch 2 integration". |
| F-13 print sums ranks | **Closed** | `print/blocks/skills.rs:42` reads `skill.ranks.<slug>`; hub writes a ranks row for every allocation (`character_hub.rs:3727-3733`). |

---

## 2. New findings

### N-1 (medium, CONFIRMED): the census baseline 73 -> 74 is re-pinned on a cause the code contradicts
`scripts/verify-baselines.env:4497-4501` says exalted now computes because "the headless melee line no longer
carries the weapon proficiency term". But `combat.rs:1130-1158` still pushes `combat.baseline_weapon_proficiency_unknown`
with `claim_blocking: true` whenever a melee weapon is in hand and the verdict is Unknown, which is the diagnostic the
old comment (`:4488-4496`) named as exalted's blocker. Removing the term from the sum does not remove that refusal.
- Scenario: the next reader trusts the comment and treats "proficiency unknown no longer blocks" as settled. In
  fact something else changed exalted's verdict or its census loadout. The same run turned diabolist and
  rivethun_emissary **to** Unknown (repin.md D1). One mechanism (the closure attestation, or the new
  `automatic_feat` / `always_held` paths in `held_set`, N-6) may move proficiency answers both ways.
- AGENTS rule 9: a figure carries its command. The number has its command; the cause is inferred ("not isolated",
  repin.md §5) and written as fact. Re-derive the cause (run the census for exalted at 42828530df^ and at HEAD and
  diff its diagnostics) or mark it an estimate in the comment.

### N-2 (medium, CONFIRMED): Uncanny Dodge reaches one twin only
`pilot_compute_corpus.rs:757-766` keeps flat-footed AC = AC when `keeps_dexterity_when_flat_footed`. The headless
twin, `combat.rs:1511-1525` (`defense.flat_footed_armor_class` in `receipt.computation`), does not read it.
- Scenario: Rogue 11 (Aldric's test character): the sheet says flat-footed 17, `receipt.computation` says 14. This
  is repin.md D3 (`load_saved_character_carries_every_explanation_detail_verbatim` red). The repin calls it a test
  redesign. It is the same twin defect as F-2: every reader of the headless receipt (pilot view model,
  `contract.rs` printed-cell map, the parity/oracle comparators) reads 14.
- Fix at the source: call the same predicate in `combat.rs` (both paths already share `flat_footed_armor_class`).

### N-3 (medium, PLAUSIBLE): any second one-handed weapon in hand takes half Strength on every damage line
`character_hub.rs:3131-3137` marks a copy off-hand when its held row's slot is `WieldOff` and it is EquippedActive.
`damage_total.rs:2007-2008` then gives that copy half Strength. Its damage row, its total and the print all carry the
halved number.
- Scenario: Longsword in hand, Dagger bought EquippedActive beside it. The slot assigner puts the Dagger in
  `WieldOff`, so the Dagger's damage reads Str/2 (4 vs 6 in the two red desktop tests
  `weapon_damage_total_and_range_of_a_second_weapon`, `..._holds_weapon_specialization_for_its_weapon`). A
  character who attacks only with the dagger (no two-weapon fighting) prints a lower damage than the rule gives.
  CRB p.187 halves Strength "when you hit with a weapon wielded in your off hand", meaning an off-hand attack in
  two-weapon fighting. Holding the item in the second hand is not that.
- The unit tests set `off_hand` by hand (`damage_total.rs:4326`) or wear the dagger deliberately
  (`character_hub.rs:15893`), so none of them covers the buy path. This needs a ruling: PCGen prints primary-hand
  damage on the weapon line and the off-hand figure only in the two-weapon rows. Do not re-pin the two tests before
  that ruling.

### N-4 (low, CONFIRMED): the hub's "save the migrated shape" is dead code, and its test asserts nothing about the file
`SavedCharacterStore::load` already migrates (`local_store.rs:174`). So in `character_hub.rs:3039-3047` the copy
`saved_allocations` is taken **after** migration, the second migration is a no-op, the `!=` never holds, and
`save_and_mirror` never runs. The test lines at `character_hub.rs:19213-19221` read the save back through
`SavedCharacterStore::load`, which migrates again, so they pass whether or not the file was rewritten.
- Effect today: none for readers that go through the store. Any reader of the raw file (mirror, export) still sees
  `skill:perform`. Either delete the hub block or test the file bytes.
- Same area: `skill_allocation.rs:1056-1061` renames without merging. A save holding both `skill:perform` and
  `skill:perform_untrained` gets two allocations with one id and summed ranks, with no cap check. The print now
  de-dups lines for this case (`skills.rs:21-28`), but nothing validates the sum against the level.

### N-5 (low, CONFIRMED): the 102 multiclass controls' new exemption matches by id shape, not by "this class casts"
`tests/common/mod.rs:49-77` `is_held_casting_block_id` exempts `class_chassis.<any class>.{class_level,caster_level,concentration}`
and any `class_chassis.<c>.<...>.<kind>.spell_level_<n>` at any depth. That is wider than `casting_key`
(`spellcasting.rs:815-844`, which takes exactly 3 or 4 segments).
- Scenario: a fold bug that pushes `class_chassis.fighter.class_level` into a Fighter mix, or
  `class_chassis.druid.animal_companion.spells_known.spell_level_1`, passes all 102 controls. repin.md §4 states
  the limit ("does not prove no casting-shaped id outside casting_key's shapes leaks"). Here the helper is wider
  than the shapes it says it mirrors. Gate it on `casting_stat(class).is_some()` and on the exact segment counts.

### N-6 (low, PLAUSIBLE): two shared `held_set` widenings have no census, and Starfinder reads `held_set`
`sheet_rule.rs:2609` grants from every `always_held` (Default) record, `:2624` treats an always-held granter as
held, and `:2651-2655` holds any feat a rule or class grants regardless of the feat's own `applies`. The tests
cover Uncanny Dodge, Stunning Fist and the bracers only. No count was taken of the records newly held across the
PF package (Default grants many tracker-gated records). Starfinder's readers call the same function
(`sf_drone_print.rs:99,135`, `sf_defense::held`, `sf_sheet_print.rs:834`).
- What I checked: SF suites passed in run 2 except D2, which predates this change (run-1 F-7). So no SF break is
  shown. This is unmeasured, not refuted. A one-shot diff of `held_set(...).rules.len()` over the census fixtures
  at `0f53bbbb23` vs HEAD would settle it. It may also explain N-1.

### N-7 (low, PLAUSIBLE): granted casting levels for one class now add instead of taking the greater
`class_casting_tables.rs:254-268` sums every `SpellcastingLevels(class)` grant. The de-dup in `held_numbers`
(`:316-325`) is per record (`record target expr applies`), so the same grant stated by a race record **and** by a
racial-traits row it grants counts twice. The old code took `max`. The only test is the couatl (8 + 1, correctly
summed per PCGen `PCLEVEL`). I found no concrete record that states it twice. Not confirmed.

### N-8 (low, CONFIRMED): a weakened hub test and a stale engine ledger comment
- `character_hub.rs:15444-15458` (market sword enhancement): every melee assert is now `== before.melee`. The
  test's own question, which weapon is swung when both are in hand, is no longer asserted. The sword's line is
  checked only after stowing. Re-aim it at `combat.weapon_attack_bonus.<line>` of each copy.
- `feat_effects.rs:1808-1812`: the ledger comment now says the table below "still names Gnome Weapon Focus and Tree
  Hanger, which now move a number". The doc drift is written down instead of fixed. Move the two rows out of the
  deferred table.

### N-9 (low, CONFIRMED): new oracle-sample tests cite the oracle by literal path and pass when it is absent
`pcg_sample_dir_import.rs` `import_oracle_sample` falls back to `$HOME/workspace/repos/pcgen` and returns `None`,
and the test returns early ("SKIPPED"), when the sample is missing. AGENTS.md: "never write
`~/workspace/repos/pcgen` literally into new docs or scripts" (the pattern already occurs 94 times in these trees,
so this is one more, not a new class). A run with no oracle reports both new tests green. The same file fails
`clippy` (`type_complexity` at `:83`, report §2).

### Known, not repeated here
- `ruled_rows.py` `merged()` drops ruled ledger rows whose mechanism left the table. Integration report §1 names
  it; `ruled_rows.py --check` still exits 1, and `verify.sh` does not run it.

---

## 3. Lens results with no new finding

- **Typed fold over held lines / double counting.** No engine fold sums held `Save`, `Ac` or `Ability` targets
  into totals (`grep -rn "BonusTarget::Save(\|BonusTarget::Ac\b"`: only `conditional_notes.rs:119-122` and the
  catalog). Antipaladin Unholy Resilience is added once, in hand code (`feat_pillar_and_pool_aggregation.rs:815-834`).
  Its converted record (`antipaladin_unholy_resilience.json`, `Save` targets, `applies: Always`) is not folded,
  and an `Always` rule is no conditional note. Creature ability adjustments are added once, at import
  (`pcg_import/map.rs:1357`), and no engine path re-adds them.
- **Weapon line ids per copy, all readers.** Weapon rows now skip a buckler (`damage_total.rs:1987`). The attack
  producers already did (`is_weapon_in_hand`, `is_bash_line`, `pilot_compute_corpus.rs:829-851`), so
  `weapon_copy_lines` and the attack rows still count the same copies. Thrown and Hand-of-the-Acolyte lines of a
  named copy are renamed on both attack and damage rows (`character_hub.rs:3313-3315, 3503-3519`). Print `gear.rs`,
  `weaponsTabModel.ts` and the parity reader are unchanged in id logic. The third rule system's adapter reads none of the changed
  symbols (run-1 check still holds; no file of that system is in this diff).
- **Saved-file shape.** No serde struct gains a field in this diff. The only new struct (`GrantedFeat`) is not
  persisted. The one persisted change is the skill migration (N-4). `old_save_loads_unchanged.rs` moved misc->dodge
  with AC 16 unchanged, which is the batch-1 Dodge ruling.
- **Stubs / empty handlers.** None in the added lines (`grep -n "^+.*\(todo!\|unimplemented!\|would have\|=> {}\)"` on
  the diff: 0). The drone-onto-mastery import says plainly what it does not cover (`pcg_sample_dir_import.rs`, drone
  level 0).
- **Print sums.** `core.rs` `sense_text` formats the rows. `skills.rs` reads `skill.ranks.*`. `feats.rs` reads
  `feat.granted.*`. Nothing is summed in print.
- **Re-pins (repin.md §2) checked against their named change:** the 39 melee pins = class level + 4 for Fighter
  (Str 18) and BAB + Str for Wizard 3 (`wizard_chassis_computes.rs`: 1 - 1 = 0), so they follow from Q-E1.7-1. The
  cantrip DC ids, druid `FLAT_LEVEL_ONE` 2 -> 3 and the multiclass caster-level rename follow from packet C. The
  `conditional_notes` Hp/Fort/Ref/Will/Ac drops follow from the `.MOD` dedupe (`closure.rs:968-975, 1041-1044`). Only
  the per-list split of the 196 was not re-derived by me. `body_slots` 7656-150 = 7506 is consistent.
  `old_save_loads_unchanged` follows from the Dodge part. Exceptions: N-1 (baseline cause), N-5 (exemption breadth),
  N-8 (job lost).
- **Per-weapon -4 still pinned.** The headless baseline lost its exact -4 test. The per-weapon line keeps one
  (`combat.rs:1978-1994`).

## 4. Refuted (checked, not kept)

- "`is_shield_with_no_bash` drops the Buckler Gun's weapon line (name contains 'buckler')." Its TYPE has no Shield
  (`data/corpus/ultimate_combat/equipment/buckler_gun.json`), so `is_shield` is false.
- "Creature kits admit any dragon's count for any dragon." The age kits in `b1_kits_race.lst:1748-1793` are generic
  (`PRERACE:1,RACETYPE=Dragon`, one per age). Admitting racial HD + any kit's levels is the rule.
- "Antipaladin Unholy Resilience double counts with its converted Save rules." No fold reads `Save` targets (see §3).
- "Twin melee still disagrees on the sheet." The sheet overwrites the corpus row with `baseline_attack_rows`
  (`pf1_adapter.rs:916-920`). The residue is the corpus struct field (F-2 row).

## 5. What I did not read or check

- Generated data (`data/**`, the regenerated PF package, the parity TSVs, `class_feature_labels.json`, print golden).
- In full: `pcg_import/map.rs` (I read the default-row pruning, creature adjustments and companion import),
  `pcg_import_parity_desktop.rs`, `ir_converter.rs`, `internal_flag.rs`, `fixtures_tests.rs`, the test diffs under
  `tests/` beyond the melee/wizard/druid re-pins, `pcg_import_parity.rs`, `pcg_import_sf.rs`,
  `pcg_import_monster_race.rs`.
- Whether Create gives a monster race the same ability adjustments the import now bakes into the scores (Create
  does not call `creature_ability_adjustments`; the report's 198 `creature-race-not-on-the-sheet` rows suggest
  neither path does for the gold dragon). Not traced.
- Whether `convert_onto_master` (reads the file the companion's `MASTER FILE` names, via `with_file_name`) can read
  outside the import folder when that field is an absolute path. Not tested.
- Whether the bought dagger's `WieldOff` slot is the slot assigner's intended default (N-3), the SF skill-expertise
  rule text (F-7), and any concrete EQMOD AC line printing as a conditional note (F-6).
- The size of N-6 (records newly held through Default). No cargo was run.
