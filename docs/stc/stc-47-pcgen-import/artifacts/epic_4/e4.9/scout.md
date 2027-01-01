# E4.9 scout (read-only)

SHA read: cadb95e2e152277945eacd6349cf35546397ee97 (origin/tranche-47). Base check b7de7a56a5 is an ancestor: OK.
Kanban row (origin/tranche-47): E4.9 todo, Depends on E0.MC = complete (dc730155bf). No stc47/e4.9 branch on origin (git ls-remote empty). Cleared to build.

## What still holds (checked with git show/grep at the SHA)
- map.rs: `custom_item` :1126, `custom_record` :1662 (the only `CustomRecord {` constructor), `enhancement_key` :1822, `MAX_NAME` :179, `MAX_STATS` 40 :181, EQMOD/ALTEQMOD split on '.' pattern :909-915.
- wire.rs: `CustomRecord` struct :167 (no `bonuses`); `CustomStat` follows at :182.
- character_custom.rs: `CustomBonusDto {target, bonus_type, value}` camelCase :95; `apply_to_snapshot` :574; `apply_to_sheet` :586; `validate_custom` :297; `validate_records` :241 (refuses value 0, |v|>100, unknown target, type outside BONUS_TYPES; "Armor" and "Shield" are in BONUS_TYPES :60-63); FLAT_TARGETS :56 has "ac", no check-penalty target.
- apply_to_sheet writes the AC part rows (:611-618) and a per_item row `custom:<id>` with `armor_class_bonus: Some(v)`, `armor_check_penalty: None` (:653-671).
- character_hub.rs `place_pcg_create_items` :8951 sets worn/slot (do not set worn in the converter). Load calls :3051/:3154/:3192. recomputeCharacter.rs :113/:134.
- print/blocks/gear.rs `armor` :251 builds block "Armor and Shields" (:282).
- encumbranceTabModel.ts `buildAcBySourceRows` :117 keeps every per_item row with an armorClassBonus.
- Tests exist: crates/codex-ingest/tests/pcg_import_unmapped.rs (helper `record()` :34, `unmapped_create_item_keeps_its_customization` pins "EQMOD <v> kept as text" Notes wording); apps/desktop/src-tauri/src/import_writes_equipment_sets.rs (helper `import` :36, `row_named` :53, test `import_create_items_are_held_and_weighed` :103).
- Fixtures present: pcg_unmapped.pcg, pcg_custom.pcg, pcg_notes.pcg, pcg_stacks.pcg. `pcg_own_item.pcg` is ABSENT (new file, not a test file, no inventory row; the new tests live in existing test files).
- D-8: the 6 E1.7 rows go to E4.13d (kanban: E4.13d todo, depends E4.8). They do not go through custom_item; E4.9 must not claim them.

## What moved (3 claims) 
1. "Import Errors" does not exist: `git grep -n "Import Errors" origin/tranche-47 -- crates/codex-ingest/src | awk 'END{print NR}'` prints 0. E4.4 (owns the section) is todo, and E4.9 does NOT depend on it (kanban Depends = E0.MC only). The existing heading for NoteKind::Item is "Items with no Codex record" (map.rs:320; `custom_item` writes `"{name}: no Codex record for {base}"` at ~:1144 and the same into report.warnings and the record description).
2. The STC-45 plan's "E4.9 depends on E4.8, E4.8 on E4.4" is gone: kanban row now depends on E0.MC only (E4.8 todo, E4.4 todo).
3. The card's acceptance wording "item's line is under Import Errors with the words above" cannot be met literally in this card's tree (see Q1).

## File list (FILES YOU OWN to be closed by files_you_own.py before first write)
- crates/codex-ingest/src/pcg_import/wire.rs (CustomBonus + `bonuses`, serde default + skip_serializing_if Vec::is_empty, camelCase)
- crates/codex-ingest/src/pcg_import/map.rs (custom_record sets empty; custom_item reads EQMOD/ALTEQMOD split on '.', enhancement_key -> `Special Ability ~ +N ~ Armor|Shield` -> {ac, Armor|Shield, N}; Notes wording)
- crates/codex-ingest/tests/fixtures/pcg_own_item.pcg (new; BASEITEM unknown so read_item (map.rs:868-872) misses; EQUIPSET puts it in the Armor place)
- crates/codex-ingest/tests/pcg_import_unmapped.rs (converter test: bonuses == [{ac, Armor, 3}])
- apps/desktop/src-tauri/src/import_writes_equipment_sets.rs (per_item row `custom:pcg-equipment-1` armor_class_bonus == Some(3); AC explanation row; "Armor and Shields" block)
- fold-only (not written here): difference list, owner map.
Likely test-pinned wording: unmapped_create_item_keeps_its_customization (Notes "kept as text"); check no other test pins the whole-set wording: `git grep -n "kept as text" origin/tranche-47 -- crates apps tests`.
Token: map (card row). Nothing in character_custom.rs, character_hub.rs, gear.rs needs change.

## RED command (matches the lead's RED)
for f in crates/codex-ingest/src/pcg_import/wire.rs; do test -s "$f" || { echo "missing input $f: not a RED"; exit 0; }; done; awk '/pub struct CustomRecord/{f=1} f&&/bonuses/{b=1} f&&/^}/{exit} END{exit !b}' crates/codex-ingest/src/pcg_import/wire.rs
-> exit 1 at cadb95e2e1 (struct lines 167-178 hold no `bonuses`). Not re-run on a tree (read-only stage); derived by reading wire.rs at the SHA: confirmed absent.
Real RED for the build: converter test fails (compile: no field `bonuses`, then value assertion).

## Traps (still true)
- Weapon `+N` stays text (apply_to_sheet adds damage to EVERY weapon, attack to both base rows).
- No check-penalty target: validate_custom refuses it and the whole custom.json restore fails.
- Split EQMOD value on '.' before enhancement_key (it matches one whole eqmod).
- Same-type stacking `beside` (character_custom.rs ~:494-505): fixture must wear NO catalog armour or the +3 is netted.
- Value 0 or >100 refused: only emit N in 1..=5 (enhancement_key already bounds it).
- Cap bonuses at MAX_STATS (40).
- Saved-character rule: add a test loading a custom.json written without `bonuses` (serde default) .
- Comparison census must stay `list (b): 0 lines not matched of 892` (no committed character reaches custom_item).

## Open questions and D-14 defaults
Q1. Import Errors section is E4.4's and absent. Default (D-14, lead): write the Notes line with the words "not in our books: kept as your own item" under the existing NoteKind::Item heading; E4.4 moves it into the Import Errors section when it lands. Record as a lead default in the receipt; do not make a second section.
Q2. Check penalty / damage of an own item: stay as text stat lines (lead default, card text). Receipt says so.
Q3. Does the E4.4-less Notes wording keep `unmapped_create_item_keeps_its_customization` green? Default: keep the existing "<name>: EQMOD <v> kept as text" line for non-numeric parts; for a part read as a number, say it is read as a bonus (update that test only if it pins an armour EQMOD; it uses MWORKW.BANE, so it should not).
Not covered: a real file's own item; real-file yield of +N ~ Armor|Shield EQMODs in the 12 sample lines is uncounted and may be 0.
