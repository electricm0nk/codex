# Scout: E4.13a (read-only)
SHA read: cadb95e2e152277945eacd6349cf35546397ee97 (origin/tranche-47). No branch origin/stc47/e4.13a exists yet.
Dependencies: E0.MC complete (kanban). Row E4.13a todo.

## Still holds
- Mechanisms owned by E4.13a (e0.3/mechanisms.tsv): the 8 named on the card.
- Code plan of STC-45 scout (sections 2-6) holds in shape: codex_view reads no class_feature/race/multiclass row, no class_spell.* row, no senses row, no combat.weapon_iterative_attack row, no DR row; class key not folded (`class_chassis.<class>` raw segment); SKILL arm uses skill_key; sidecar `["FEAT", _, "NAME"]` arm inserts feat_fields unconditionally; engine id `combat.weapon_iterative_attack.<slug>.<step+1>` (feat_pillar_and_pool_aggregation.rs:3200) so engine .n = PCGen attack.<n-1>, engine .1 skipped; ENGINE_ROWS table + `PCG_PARITY_OUT` writes `<build>.rows.tsv` (:487-492); test-inventory rows :45 and :465; slow-tier precedent :374; `mod pcg_import_parity_desktop` at character_hub.rs:26570.
- Traps 1-11 and rulings (dodge -> E4.13c, Knowledge (Untrained) = 0-rank total) unchanged; D-14 defaults stand.

## Moved (6 claims) - command: card population awk over e0.3/mechanisms.tsv x epic_0/difference-table.tsv
1. Population is 661, not 659: special-ability-row-not-read 427 (card 425). The 2 added rows: `alchemist ability.bomb`, `sorcerer ability.dragonbite` (comm of sa rows vs STC-45 table). Other 7 mechanisms match (147,36,31,10,6,2,2). All 661 keys are present in the two lists (comm = 661): sheet 9448 rows, import 1545 rows.
2. difference-count.txt = 10993 (card says 10735); epic_0/difference-table.tsv has 10993 data rows (awk 'FNR>1&&NF').
3. Table path is now docs/stc/stc-47-pcgen-import/artifacts/epic_0/difference-table.tsv; mechanisms at artifacts/epic_0/e0.3/mechanisms.tsv (card/scout cite epic_1/e1.7). Check script board arg must be the STC-47 kanban.
4. Line numbers in apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs: codex_view :288 (was :277), skill_key :188, pcgen_view :195, SKILL arm :246, casting closure ~:330-341, PCG_PARITY_OUT :487, two-weapons test :712-713 (was :649). Sidecar crates/codex-ingest/tests/pcg_import_parity.rs: FEAT arm :242 (was :229), pcgen_view(text, starfinder) :119.
5. Gate column: row now `diff (fold)`; card writes no list/count/table/owner-map (fold does, D-8/D-10), except the new-mechanism-row rule.
6. slow-tier.tsv row for a new #[ignore="slow"] test: precedent :374 still right; inventory rows :45/:465.

## Files (card's own)
- apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs (codex_view, pcgen_view SKILL arm/skill_key, doc comment "Does not cover" :35)
- crates/codex-ingest/tests/pcg_import_parity.rs (FEAT arm)
- docs/testing/test-inventory.tsv (+ render test-inventory.md), scripts/slow-tier.tsv
- Fold-only (diff token): tests/fixtures/pcg_characters/differences-{sheet,import}.tsv, difference-count.txt, epic_0/difference-table.tsv, e0.3/mechanisms.tsv.
- Run files_you_own.py for: codex_view, pcgen_view, skill_key, ENGINE_ROWS.

## RED
Lead's: the acceptance awk (no output, exit 1; reproduced here: prints 661 != 0 -> exit 1). Test REDs: sidecar `assert!(!pcgen_view("FEAT.0.NAME=\n", false).0.contains_key("feat."))` fails today; desktop slow test `pcg_import_parity_desktop_reads_abilities_casting_senses_iterative_attacks_and_damage_reduction`: aegis ability.astralrepair=held, vision=Darkvision (60 ft.), dr=3/-; alchemist spells.alchemist.1.dc=13; antipaladin weapon.gauntlet_spiked.attack.1=4 and .attack.0=9. Values from the old table/STC-45 scout, not re-verified here (no dump read).

## Open questions (D-14 defaults)
- Dodge 6 rows: default to E4.13c (fold moves owner).
- Knowledge (Untrained): total of a Knowledge skill with 0 ranks; 8 part rows -> E4.13b.
- The 2 new special-ability rows and the post-dump remainder (special-ability-no-engine-row, E4.13g) are knowable only after a PCG_PARITY_OUT dump (~1500-1700 s per gate run): not checked.
- Not checked: engine row shapes (senses, DR detail, class_spell ids), no cargo run, whether another B card edits pcg_import_parity_desktop.rs first (E4.13b/c/f depend on this one; E4.9 touches map/diff only).
