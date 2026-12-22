# Lane receipt: pathfinder_society_field_guide (pilot, CODEX-203)

Converted: 518 records in `data/corpus/pathfinder_society_field_guide/` (ability 387, class_feature 49, equipment 68
(54 items + 14 modifiers), feat 1, spell 13), `_settled/equipment.json`, `LICENSE.json`, `book.json`.
Counts: `find data/corpus/pathfinder_society_field_guide -mindepth 2 -name '*.json' ! -name LICENSE.json -not -path '*/_settled/*' | wc -l` prints 518; inventory `units` 518; `python3 scripts/book_census.py --output <scratch>`: equipment 54/54, feat 1/1, spell 13/13, class_feature 48 PCGen vs 49 held (1 `.MOD` rescue). 43 records carry a redaction or neutral name.
Check: `python3 scripts/pcgen_residue_gate.py --check` PASS; every record has `license`. The lane check of B1 does not exist yet.
Todo entries: `pfsfg_kits.lst` (135 lines) has no kit kind (in `book.json`). Not done (join, D-5): gap-table JSON,
spell-list JSON and the Rust registration (made here, never committed, they are shared files), sheet-rule package, count pins.
Note: the gap tables `data/rules_tables/{equipment,feat}_gap_tables/PATHFINDER_SOCIETY_FIELD_GUIDE_*.json` and
`data/rules_tables/pathfinder_society_field_guide/spell_list/SPELL_LIST.json` were made by the generators and are not
in D-5; the join regenerates them.
Measures and the tool list: `p0-pilot.md`. Card CODEX-203.
