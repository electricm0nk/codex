# Lane receipt: dragon_empires_gazetteer (pilot, CODEX-203)

Converted: 42 records in `data/corpus/dragon_empires_gazetteer/` (ability 8, deity 14, domain 1, language 6,
race_trait_generic 5, template 8), plus `LICENSE.json` and `book.json`.
Counts: `find data/corpus/dragon_empires_gazetteer -mindepth 2 -name '*.json' ! -name LICENSE.json | wc -l` prints 42;
inventory `units` 42 (`python3 scripts/book_inventory_producer.py` with the book as a row of `BOOK_DIRS`). 28 records
carry a redaction or neutral name (deities 14, templates 7, others 7): `records_redacted` in `LICENSE.json`.
Check: `python3 scripts/pcgen_residue_gate.py --check` PASS; every record has `license`. The lane check of B1 does not exist yet.
Todo entries: none. Not done (join, D-5): sheet-rule package, 78 `.MOD` rows into other books, licence-matrix row.
Measures and the tool list: `p0-pilot.md`. Card CODEX-203.
