# Scout E4.1 (Run B1), read-only
SHA read: cadb95e2e152277945eacd6349cf35546397ee97 (origin/tranche-47). Base check b7de7a56a5 is an ancestor: OK.
Kanban at that SHA: E0.MC complete (dc730155bf); E4.1 todo, deps met. Lead note read; D-14 defaults per card (Q1 a, Q2 a, Q3 a, Q4 a).
Read-only run: census output and split scripts are in this folder (csl-now.tsv, split1.py, split2.py); nothing written in any tree.

## RED (reproduced)
The lead's command, run as given: prints `264 []`, exit 1. Matches.

## Still holds (each re-derived at this SHA; oracle at its pin)
Census `python3 scripts/class_spell_census.py --out $HAND/csl-now.tsv` -> rows=63330 (denominator; awk `!/^#/ && NR>1{n++}`).
- population (absent, held, base=yes): 24681 (card awk). distinct (class,spell) 20337. any-grant-kind 32960.
- `# total`: absent_held_base=24681 ours_only=1597 rule_refuses=389 (389 is the script's own figure, as the card says).
- Split script of the STC-45 plan (split1.py): S1 1594, S2 308, S3 4865, S4 8117, S5 9797 = 24681.
- split2.py: 3277 distinct (table,key), clashes 0; per table wizard 621 sorcerer 620 witch 411 cleric 365 bard 293 druid 234 inquisitor 226 shaman 138 ranger 129 alchemist 128 paladin 70 bloodrager 42; followers 12792.
- Hunter rows with level>6 in the population: 73. base=no held absent: 8279 = 5692 + 2332 SPELLLEVEL + 114 CLASSES + 141 CLASSES.MOD (awk on $9=="no"). Adept base=no rows: 72 total (card says 67 unconditional SPELLLEVEL; not split here, estimate).
- Line anchors all say what the plan says: class_bard_skald.rs 1980/1996/3492; class_spell_levels.rs 64/75/97/168/198/307/322/395/427; class_oracle.rs 452; character_ledger.rs 310; character_hub.rs 19098/19109; rules_data_package.rs 1054; control_tests.rs 338; feat_pillar_and_pool_aggregation.rs 550/599; print/blocks/spells.rs 50; golden_digests.txt 321/428; golden_tests.rs 604 (423 + 6); acg/hunter_spell_list.rs:15 (ceiling 6); class_barbarian.rs 1623; census.py 185 (Engine) / 215 (class_spell_level); desktop class_spell_levels.rs 333/431.
- Pinned-test counts: `git grep -l "_SPELL_LIST.len()"` 12 files; `count_at(` 7; `SPELL_LIST.iter().any(|entry| entry.key` 9. Same as the plan.
- Census self-test scripts/tests/test_class_spell_census.py exists with its inventory row (test-inventory.tsv:559). E2.12 map/apply script and map exist under the STC-45 artifacts (epic_2/e2.12/class_spell_lists.py, class_spell_lists_map.tsv); its docstring still says: map then apply, then `rules_tables_package --write`.
- STATIC_CLASS_SPELL_LISTS.json has 23 index rows.

## Moved (4 claims), with the command
1. `class_casting_tables.rs:205` of the plan: the file is not under rules_catalog; it is `src/rules_core/pilot_compute/class_casting_tables.rs` (`git ls-tree -r --name-only origin/tranche-47 | grep class_casting`). Lines 203-207 there call `class_spell_level` for a known-per-level count, not a "tabled casters" count: a reader of the dispatcher, follows with no edit; its output moves for the classes that gain a list.
2. The plan's "E4.1 is not on the board": it is now (row E4.1, lane spells, token data, Run B).
3. The plan's "committed census is stale (epic_0/class-spell-lists.tsv)": STC-47 holds no such file (`git ls-tree -r --name-only origin/tranche-47 docs/stc/stc-47-pcgen-import/artifacts | grep -E 'epic_0.*(spell|census)'` lists only e0.1 census_independent files). The card's own population awk names `$S/artifacts/epic_0/class-spell-lists.tsv` with S the STC-47 package; that path does not exist. Run the awk on the fresh `artifacts/epic_4/e4.1/class-spell-lists.tsv` instead (the card's acceptance does the same).
4. `character_ledger.rs:971-979` (a test) also lists `classes_with_spell_lists().chain(["class:oracle"])`: a second Oracle special case beside :310, not in the plan. Two more control-list rows name the two functions (`control_tests.rs:348, 351`); `rules_data_package.rs:1149` has a projection row for `classes_with_spell_lists`. The new tables register at :1054 and REPLACED at control_tests.rs:338 as planned.
Not found in this STC's tree: no `artifacts/epic_4` dir yet (the build makes it).

## Files (the build's list; `files_you_own.py` is the closing check)
data: data/rules_tables/{crb,apg,acg}/*_spell_list/*.json (12 tables, S4 rows); new tables magus, antipaladin, adept, oracle (S5) under the class's book folder; class_spell_levels/STATIC_CLASS_SPELL_LISTS.json; licence stamp by `rules_tables_package --write`.
engine: src/rules_core/rules_catalog/class_spell_levels.rs (union table class -> [lists] replacing casts_from_the_sorcerer_and_cleric_lists); rules_data_package.rs; schemas/rules/rules_tables.schema.json; control_tests.rs; the new table modules; class_oracle.rs:452 (call class_spell_level); class_bard_skald.rs (bare-table calls 1996, 3492 per Q2); class_barbarian.rs:1623; the Hunter/Inquisitor/Sorcerer unmet_*_known_spell_conditions.
desktop: apps/desktop/src-tauri/src/character_ledger.rs (:310 and test :979), src/class_spell_levels.rs tests (:333, :431); character_hub.rs helper :19109 only if Oracle's list differs from Cleric (hub token not held).
pinned: golden_digests.txt, golden_tests.rs only if a table joins the transcripts, docs/governance/pi-sweep-baseline.tsv, the 12 per-table tests.
instrument: scripts/class_spell_census.py + scripts/tests/test_class_spell_census.py. Map script and map file under docs/stc/stc-47-pcgen-import/artifacts/epic_4/e4.1/ (not read by app code; no package name in code or data).

## Open questions (D-14 defaults, all taken from the card)
Q1 base=yes only. Q2 (a) bare-table rules call class_spell_level. Q3 (a) NPC/prestige/monster lists in this card. Q4 (a) census drops the psionic discipline list (15 kineticist rows) as power_lists() does.
New: Q5 (scout default, no ruling needed): the second Oracle special case in the ledger test is removed with :310.

## Does not cover
No cargo run: which pinned tests go red is inferred from source. S1 "cleared by the census alone" is an upper bound until the fixed census runs. Adept's SPELLLEVEL-only list (base=no) stays outside the predicate (card's own width).
