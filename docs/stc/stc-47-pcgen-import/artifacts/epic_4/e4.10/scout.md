# E4.10 scout (read-only)
SHA read: cadb95e2e152277945eacd6349cf35546397ee97 (origin/tranche-47); base check b7de7a56a5 is ancestor: OK.
Kanban: E4.10 row `todo`; its dependency E0.MC is `complete` (dc730155bf). Lead note D-26..D-32 read; D-14 applies.

## Holds (checked at the SHA)
- `scripts/book_onboarding_check.py` absent (RED matches the lead's: ls exit 2). `scripts/tests/test_book_onboarding_check.py` absent.
- closure.rs:34 `EXTRA_BOOK_DIRS` = 13 rows (awk count); `BOOKS_RELATIVE` closure.rs:30; `load_for` loop closure.rs:460; test asserting 13 at closure.rs:1071.
- `BookRegistry`/`PerSystem::pathfinder_only` in src/rules_core/game_system.rs (~:172-190).
- 38 held book folders: `git ls-tree -d --name-only origin/tranche-47 data/sheet_rules/ | grep -v '/_' | awk 'END{print NR}'` = 38 (card text says 38 too).
- license-matrix.md rows NR95-131 = 37; no Player Companion row; ogl-pi-blacklist.md §4 template at :178, per-book overrides from :195.
- Frozen inventory: 37 distinct `units[].book`. `docs/work-inventory.starfinder-1e.json` and its producer
  (docs/stc/stc-37-starfinder-1e/artifacts/epic_0/sf_work_inventory.py) exist; no `docs/work-inventory.pathfinder-1e-added.json` yet.
- 57 source files name adventurers_guide (card command, same output).
- BOOK_DIRS in scripts/supersession_register_gate.py:86 = 38 keys; book_census.py reads `FileFinder.BOOK_DIRS` (:193);
  `census_independent.discover_book_dirs` :257.
- Hand lists: race_resolver.rs:553 RACE_CORPUS_BOOKS; gen_equipment_gap_tables.rs:450 BOOK_INPUTS = 28; gen_feat_gap_tables.rs:110 = 19;
  equipment_gap_tables.rs:23 EXPECTED_PER_BOOK = 28 (keyed by book code); race_catalog.rs:146 `book_code`; spell_lane_dump.rs:168 `book_specs`.
- data/stubs: 33 json + .gitkeep.

## Moved (4 claims)
1. `sheet_rule/mod.rs`: `read_inventory` (:106) now also filters by `system_books::CONVERTED_BOOKS` (STC-46); Pathfinder's list is empty so the filter is skipped. The added-book file must be read before/along this branch, still keyed `book`, and must not hit the filter for Pathfinder.
2. `corpus_full.rs:41` `BOOKS` and `ingest_spells.rs:138` `BOOKS` are now `BookRegistry` (scout said plain arrays). The one-table design should be the same shape (`BookRegistry`, `pathfinder_only`).
3. The scout's "own table beside BOOK_PCCS": `system_books.rs:42` `BOOK_PCCS` is the Starfinder `.pcc` registry (`SystemBook`); `EXCLUDED_BOOK_PCCS`/`CONVERTED_BOOKS` live there too. A Pathfinder book table is a different shape (id + dir), put it in a new sibling file or a TSV beside it, not inside `BOOK_PCCS`.
4. Scout's "37 stale -> 38" is now settled in the card text itself (38).

## File list (candidate, lane books, root cargo, no tokens)
- new: scripts/book_onboarding_check.py, scripts/tests/test_book_onboarding_check.py, the producer scripts/<pathfinder inventory producer>.py (+ test), the book table beside crates/codex-ingest/src/pcgen_import/system_books.rs (+ its Rust test).
- edit: crates/codex-ingest/src/pcgen_import/sheet_rule/closure.rs (table read, test :1071), sheet_rule/mod.rs (read added inventory), docs/governance/license-matrix.md, docs/governance/ogl-pi-blacklist.md, docs/testing/test-inventory.tsv/.md.
- possibly: scripts/supersession_register_gate.py BOOK_DIRS (read or prove equal to the table).
- Run `python3 scripts/files_you_own.py ...` first (closed list). Not touched: data/**, hub/sheet/gate files.

## RED
- `ls scripts/book_onboarding_check.py` -> exit 2, "No such file or directory" (matches lead's).
- `python3 -m unittest scripts/tests/test_book_onboarding_check.py` -> ModuleNotFoundError / file missing.
- Rust: closure.rs:1071 rewritten to assert the table has 38 rows equal to old 25-dir subtree + 13 extras; fails to compile before the table exists.
- Not run here (read-only): `sheet_rule_convert -- --check` before/after; builder runs it, never `--write`.

## Open questions and D-14 defaults
- Player Companion row: one line row with shared evidence, not a 38th book (matrix pins "of 37"); per-book rows come with each book. Default: lead default (A).
- Table location: TSV beside system_books.rs with `include_str!`, Python reads the text; else a Rust const only and the checker proves equality with BOOK_DIRS. Default: smallest, the TSV (one source for Rust and Python).
- Checker is not a verify stage (no `gate` token); receipt names E4.11 and STC-48 as runners.
- Checker run on 38 held books: faults are expected for kind-conditional places (race books, code-keyed gap tables, stubs 33 of 38, LICENSE.json missing in 7 corpus dirs); receipt must explain each.
- Does not cover: the checker list is a floor; receipt states how many of the 57 files it classes.
