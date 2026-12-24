# P0 pilot receipt (CODEX-203): two books on today's tools

Books: `dragon_empires_gazetteer` (inventory row 10, 289 `.lst` lines, median) and `pathfinder_society_field_guide`
(row 15, 1307 lines, largest). The inventory (`content-unit-inventory.md` section 2) names these two as the pilot lanes;
the dispatch text said "first two rows unless unusually small or large". Rows 10 and 15 were taken because the table
itself names them and the largest book gives the peak memory D-9 needs. Rows 1 and 2 (414 and 478 lines) are not run.

## 1. What B1 needs (top of the receipt)

Every place the old tools forced a touch of a shared file or a whole-tree run (tool, file, what happened, how this run
kept it out of the commit: `git checkout --`, or never staged):

| # | Tool | Shared file touched or whole-tree effect | Needed for a one-book lane |
|---|---|---|---|
| 1 | `book_inventory_producer.py --out docs/work-inventory.pathfinder-1e-added.json --book <id>` | rewrites the shared added inventory (`books=13` then `14`); the book must first be a row of `BOOK_DIRS` in `crates/codex-ingest/src/pcgen_import/system_books.rs` | output to the lane folder; book given in memory |
| 2 | `scripts/ingest_ability.py` | reads only `docs/work-inventory.json` (the frozen one); has no `--book`; **`--help` is not an option: it ran and rewrote 2344 tracked files in `data/corpus` of every book** (retro incident, key `old-tool-rewrites-shared-files`) | `--book`, `--inventory`, a real `--help` |
| 3 | `scripts/ingest_race_trait_generic.py`, `scripts/ingest_generic_kind.py` | read only the frozen inventory plus a shape-ledger file; `--book` exists only in `--remediate` mode | same |
| 4 | `scripts/ingest_simple_filename_kinds.py` | none: has `--inventory`, `--book`, `--out-root`. The model for the others | - |
| 5 | `gen_equipment_gap_tables`, `gen_feat_gap_tables` (no arguments) | rewrite every book's gap tables; run rewrote 7 held books' `data/rules_tables/equipment_gap_tables/*.json` and `crates/codex-ingest/src/pcgen_import/feat_gap_prereq_tokens.rs`; the new book needs a `BookInput` row in each | one-book mode; no shared row |
| 6 | `gen_cache_equipment_gap`, `gen_cache_feat_gap` | whole-tree, no-clobber (touched no held book this run); read the compiled gap tables, so the book needs: `book_routing` arm (`equipment_gap.rs`), `BookSpec` (`feat_gap.rs`), a `RuleSetId` variant (`src/rules_core/rules_catalog/mod.rs`), static + chain entries in `equipment_gap_tables.rs`, `feat_gap_tables.rs`, `feats_all.rs`, three registry lines in `src/rules_core/rules_data_package.rs`, an arm in `src/bin/v06_content_state_dump.rs` | table row from `book.json` (B2) |
| 7 | `ingest_spells <id>` | takes an id (good, wrote only `data/rules_tables/<id>/spell_list/`); needs a `BookInput` row in `ingest_spells.rs`, a hand-copied `src/rules_core/rules_catalog/<id>/{mod,spell_list}.rs`, `pub mod` in `rules_catalog/mod.rs`, a registry line, `spell_resolver.rs` (book code, import, chain), `spell_lane_dump.rs` (import, `BookSpec`) | B2 generates these |
| 8 | `gen_cache_class_feature` | writes all 33 books unless `--coordinates <file>`; needs `BOOK_PRIMARY_FILES` row and `CLASS_FEATURE_INVENTORY_JSON=<added inventory>`; the coordinates file was made from the inventory | one-book mode |
| 9 | `gen_cache_spell_lane_dump` | needs the compiled spell list of the book (item 7) | - |
| 10 | `gen_settled_corpus` (no book argument) | whole-corpus write; touched no held book (`drifted=0`) | `--book` |
| 11 | `enrich_member_typing` (no book argument) | **rewrote 94 files of 15 held books** (`git status` after; restored with `git checkout -- data/corpus`) | `--book` |
| 12 | `enrich_equipment_raw_tokens`, `enrich_class_raw_tokens` | whole-corpus; `enrich_equipment_raw_tokens` needs the book in its hard-coded `books` list (`enrich_equipment_raw_tokens.rs`); touched no held book | `--book` |
| 13 | `book_census.py --output` | writes the shared census TSV unless the output is a scratch path (scratch path used) | in-memory book |
| 14 | `LICENSE.json` | no generator exists: hand-written per `docs/governance/ogl-pi-blacklist.md` section 5. Here made by a scratch script from the records (counts only) | a tool step (counts) plus one judgement line |

Not run, because they write shared whole-tree files and are the join's (D-5): `sheet_rule_convert` (the 78 `.MOD`
rows of DEG and 2 of PFSFG edit other books), `rules_tables_package --write`, the `license-matrix.md` row, count pins
(`closure.rs` 50 -> 52 rows, feat totals, `EXPECTED_PER_BOOK`), `ingest_races`, `gen_class_feature_grants`.
Enrichers `enrich_spell_raw_tokens` not run (neither this book nor the last added book is in its `TARGET_BOOKS`).

## 2. Steps by judgement

No human judgement (a lane tool can do them from `book.json` and the PCGen path): inventory for one book; the kind
ingests (ability, template, deity, domain, language, race trait generic, feat, equipment, class feature, spell); the
census row and counts; the `LICENSE.json` counts; every table row of item 6 and 7 (they are a function of the book id,
the `.lst` file names and the book code); restoring shared files.

Needs judgement (or a rule B1 must state): the `.lst` file names per kind (`pfsfg_equip.lst`, `pfsfg_equipmods.lst`,
`pfsfg_feats.lst`, `pfsfg_abilities_class.lst`, `pfsfg_spells.lst`; there is no naming rule: DEG files are `deg_*`, BOTB
has a `support/` folder); the short book code (`PFSFG`); `needs` (this run: from the `.pcc` `PRECAMPAIGN` lines, matched
to ids by hand: DEG needs `advanced_players_guide`, `inner_sea_world_guide`, `ultimate_combat`); the
`LICENSE.json` text for PI; what to do with a file the producer does not enumerate (kits).

## 3. Measures

Each row: the command, wall time, maximum resident size (`/usr/bin/time -f '%e s %M KB'`, log in the session scratchpad;
the list is copied here). Host: 24 cores, 122 GB.

| Step | Wall | Max RSS |
|---|---|---|
| inventory producer, one book (2 runs, 12.99 s and 11.47 s) | 12.99 s | 205 MB |
| DEG: `ingest_simple_filename_kinds` (29 records) | 0.40 s | 25 MB |
| DEG: `ingest_ability` via a scratch wrapper (8) | 0.48 s | 28 MB |
| DEG: `ingest_race_trait_generic` via a scratch wrapper (5) | 0.22 s | 29 MB |
| DEG: LICENSE.json + book.json (scratch script) | 0.12 s | 17 MB |
| PFSFG: `ingest_ability` (387) | 1.81 s | 28 MB |
| PFSFG: `ingest_spells <id>` | 0.07 s | 8 MB |
| PFSFG: `gen_equipment_gap_tables` / `gen_feat_gap_tables` | 0.41 s / 0.13 s | 9 MB / 6 MB |
| PFSFG: `gen_cache_equipment_gap` / `gen_cache_feat_gap` | 4.40 s / 1.33 s | 68 MB / 50 MB |
| PFSFG: `gen_cache_class_feature --coordinates` / `gen_cache_spell_lane_dump` | 0.11 s / 0.91 s | 11 MB / 10 MB |
| PFSFG: `gen_settled_corpus` / `enrich_equipment_raw_tokens` / `enrich_class_raw_tokens` | 1.47 s / 0.50 s / 0.01 s | 44 / 4 / 2.5 MB |
| PFSFG: `enrich_member_typing` | 7.18 s | 471 MB |
| `book_census.py` | 5.08 s | 16 MB |
| `pcgen_residue_gate.py --check` (whole tree; DEG alone, then both books) | 91.9 s / 92.1 s | 97 MB |
| **cargo build, cold, 3 bins** (`CARGO_TARGET_DIR=$HOME/cargo-target/stc50-P0`, release) | **201 s** | **2.3 GB** |
| cargo build, 5 more bins, incremental | 71.5 s | 1.3 GB |

The largest generator run is 471 MB (`enrich_member_typing`, whole corpus); a one-book generator run is under 70 MB. The
cargo build is the memory peak: 2.3 GB per build. 8 lanes at once is not limited by generator memory on this host;
cargo builds are (the lane tool is built once, section 4.1 of the workflow instruction).

Agent time (worktree created 23:28:11 UTC, `stat -c %w .worktrees/stc50-P0`; last measured step 23:42): DEG about 5
minutes after the first read, PFSFG about 10 minutes (5 of them waiting for the cold build), reading and setup about 4;
about 14 minutes wall to a committed-ready tree for both. Old tools needed one agent session with all of item 6 and 7
done by hand: that hand work is what B1/B2 remove. Time-box starting value of 45 minutes per lane (D-9) is not
tested by these two books; on today's tools the hand edits dominate, not the generator runs.

## 4. Checks run (and what they do not cover)

- `python3 scripts/pcgen_residue_gate.py --check` after both books: `live_hits=0 ... verdict=PASS`.
- Every record of both books parses and carries `license` (python loop in the session: DEG 42, PFSFG 518, 0 missing).
- `python3 scripts/book_census.py --output <scratch>`: PFSFG equipment 54 = 54, feat 1 = 1, spell 13 = 13, class_feature
  48 vs 49 held (the producer's one `mod_only_rescue`, `jq`-free check: inventory `books[].mod_only_rescue = 1`); DEG all 0.
- `git status --short` showed no tracked file changed after the restores; staged paths are only the D-5 paths.
- NOT run: the converter (`sheet-rules-check`), `corpus-sweep`, `pi-sweep`, `corpus-bundle`, any `cargo test`
  (the picker names 128 tests for the corpus data and FULL for `rules_catalog/mod.rs` and `rules_data_package.rs`;
  both Rust files stay uncommitted). The PR check is the gate. The proof does not cover: the sheet-rule package of either
  book, `.MOD` rows that change other books, the engine reading the new tables (uncommitted Rust).

## 5. Todo entries

1. PFSFG `pfsfg_kits.lst` (135 lines) is not enumerated by the inventory producer: no kit kind, no record. Where:
   `data/corpus/pathfinder_society_field_guide/book.json`. Command: `python3 scripts/book_inventory_producer.py --out /dev/stdout --book pathfinder_society_field_guide | grep files_not_enumerated`.
2. `ingest_ability.py --help` rewrites every book's `ability` records (see item 2): fix in B1's tool, not here.

Card CODEX-203. Commit: the one that carries this file.
