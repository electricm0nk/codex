# Tool fix: monster, monster ability and companion records from the generated lists (todo T-7, T-9)

Branch `stc50/fix-monsters` from `origin/tranche-50` (bd00293914). Final state.

## What was wrong

A book a lane brought in got no `monster`, `monster_ability` or `companion` records at the join. Four places
each wanted a hand-written row per book:

1. `scripts/transcribe_monster_tables.py`: the `BOOKS` row (book -> PCGen folder), and the units only from
   `docs/work-inventory.json`, which holds no lane book.
2. `scripts/classify_companion_rows.py` `companion_units`: the added-books inventory was read only for the files
   named in `ADDED_BOOK_COMPANION_FILES` (one book), never for its own `companion` units.
3. The chassis book lists `data/rules_tables/{monster,companion}_chassis/*_BOOKS.json` and the package registry
   in `src/rules_core/rules_data_package.rs` (the normaliser deletes a table file no registered table owns).
4. `crates/codex-ingest/src/bin/gen_book_cache.rs`: a `MonsterBookSpec` / `CompanionBookSpec` row.

## The fix (no row per book)

- Both transcribers take a book from the added-books inventory
  (`docs/work-inventory.pathfinder-1e-added.json`: its `books[].dir` and its own units), take several books per
  run, add the book's row to its chassis book list when it has none (`ensure_index_row`, written once), and take
  `--no-normalise` so a join normalises once after registering.
- `scripts/book_registry.py`: three new generated lists in `rules_data_package.rs`, `monster_data_package`,
  `companion_data_package`, `companion_classes_package`; `--join` gives a book the rows when the transcriber's
  table file is on disk (`needs: file:data/rules_tables/<id>/...`), so a book the transcriber refused is never
  registered.
- `gen_book_cache`: a book with no spec row gets one derived at run time (`derived_monster_book_spec`,
  `derived_companion_book_spec`): folder from its `data/corpus/<id>/book.json` `pcgen_path`, files from the
  files its transcribed table rows cite (each citation is still re-read and checked by
  `verified_citation_line`). The companion corpus roots now read `PCGEN_CORPUS_ROOT` as the monster roots do.

Decisions (made without the operator):

1. The spec is derived at run time, not generated as a Rust list: a generated list in `gen_book_cache.rs` would
   need the file list in `book.json` and one more build of the binary after the second `--join`; the table
   citations already name the files.
2. The derived licence words are the lane's own (`scripts/book_lane.py` LICENSE.json wording); they reach a
   record only when the book's LICENSE.json has no `license_declaration` (every lane book has one).
3. The held books' hand rows stay as they are (no rewrite of held data).

## Tests (TDD)

| Test | Red (before) | Green (after) |
|---|---|---|
| `scripts/tests/test_transcribers_write_the_data_package.py` 4 new (`AnAddedBookRunsThroughTheMonsterTranscriber`, `...CompanionTranscriber`) | 3 errors (no `book_relative`, no `ensure_index_row`), 1 failure (`[] != ['Companion (Zz)']`) | `python3 -m unittest scripts/tests/test_transcribers_write_the_data_package.py scripts/tests/test_transcribe_monster_tables.py scripts/tests/test_classify_companion_rows_book_dirs.py scripts/tests/test_book_registry.py` OK |
| `scripts/tests/test_book_registry.py::test_join_registers_the_monster_and_companion_tables_a_transcriber_wrote` | `KeyError: 'monster_data_package'` | same command, OK |
| `gen_book_cache` `a_book_with_no_spec_row_takes_its_folder_from_book_json_and_its_files_from_its_citations` | `error[E0425]: cannot find function derived_book_files` | `CARGO_TARGET_DIR=$HOME/cargo-target/stc50-fix-monsters scripts/run_tests.sh -- cargo test --locked -p codex-ingest --bin gen_book_cache`: 9 passed, 0 failed |

No new test file, so no inventory row: `python3 scripts/test_inventory.py check` -> `ok: 1448 units = 1448 inventory rows`.
`python3 scripts/package_name_guard.py --baseline scripts/package_name_guard_baseline.json` -> exit 0.

## Proof on real books (not committed)

Oracle `$HOME/workspace/repos/pcgen/data` at the pin 7f818006e3 (`git -C ~/workspace/repos/pcgen rev-parse HEAD`).
The three books are on `origin/tranche-50`, so nothing was checked out from the lane branches.

```
export PCGEN_CORPUS_ROOT=$HOME/workspace/repos/pcgen/data
python3 scripts/transcribe_monster_tables.py andoran_birthplace_of_freedom dark_markets --no-normalise
python3 scripts/transcribe_companion_tables.py aquatic_adventures --no-normalise
python3 scripts/book_registry.py --join andoran_birthplace_of_freedom dark_markets aquatic_adventures && python3 scripts/book_registry.py --write
cargo run --locked -q -p codex-ingest --bin gen_book_cache -- andoran_birthplace_of_freedom
$CARGO_TARGET_DIR/debug/gen_book_cache dark_markets            # the same build, run without cargo (cargo slot wait)
$CARGO_TARGET_DIR/debug/gen_book_cache companion:aquatic_adventures
```

Table rows (`python3 -c "import json,sys;print(len(json.load(open(sys.argv[1]))['rows']))" <file>`):

| Book | Table | Rows | book.json `pcgen` |
|---|---|---|---|
| andoran_birthplace_of_freedom | MONSTERS / MONSTER_ABILITIES | 6 / 32 | 8 / 32 |
| dark_markets | MONSTERS / MONSTER_ABILITIES | 4 / 21 | 4 / 21 |
| aquatic_adventures | COMPANIONS / COMPANION_ABILITIES | 3 / 5 (8 units) | 8 |

Andoran 6 of 8: the transcriber's PI screen drops 2 monster rows that declare `NAMEISPI:YES` (its own note:
"PI screen dropped 2 monster row(s) ...: ... (NAMEISPI:YES)"), and it redacts the descriptions of 7 ability rows that
declare `DESCISPI:YES`. `gen_book_cache` printed, per book: `andoran_birthplace_of_freedom cache generated: 6 new monsters ..., 32 new monster
abilities`; `dark_markets ...: 4 new monsters ..., 21 new monster abilities`; `aquatic_adventures companion cache
generated: 3 creatures, 5 abilities`, each exit 0, no PI stop. Files: `ls data/corpus/<id>/{monster,monster_ability,companion} | wc -l`
-> 6 + 32, 4 + 21 (`grep -c json` over both folders: 25), 8. Each record cites its `.lst` path, sha256 and line
(the proof file `dark_markets/monster/aluum.json`, removed after: `dm_races.lst` line 7, size L, CR 10, `license` OGL).

Five records compared with the PCGen line by hand (`sed -n <line>p <file> | tr '\t' '\n'`):

1. `Fellsig` (`abof_races.lst:9`): `FACT:BaseSize|M` -> size M, `MOVE:Walk,20`, `CR:3`, `TYPE:Undead`,
   `MONSTERCLASS:Undead:5`, `NATURALATTACKS:Lava Ball,...,1d6` and `ABILITY:Internal|AUTOMATIC|Slam` -> Lava Ball 1d6,
   Slam no dice. Matches.
2. `Fellsig ~ Molten Heart` (`abof_abilities_race.lst:33`): name, `TYPE:SpecialQuality...` -> facet
   SpecialQuality, DESC text, owner Fellsig. Matches.
3. `Aluum` (`dm_races.lst:7`): `SIZE:L`, `MOVE:Walk,30`, `CR:10`, `RACETYPE:Construct`, `MONSTERCLASS:Construct:12`,
   attacks `Slam plus Paralysis` 2d10 and `Touch` 0. Matches.
4. `Aluum ~ Immunity to Magic` (`dm_abilities_race.lst:7`): DESC text verbatim. Matches.
5. `Companion (Dolphin (Oceanrider Orca))` (`aqua_races_companion.lst:7`): `SIZE:L`, `MOVE:Swim,80`,
   `MONSTERCLASS:Companion:2`, `RACETYPE:Companion`, bite from `ABILITY:Internal|AUTOMATIC|Bite`. Matches.

Then the proof paths were removed: `git checkout -- data/corpus/{andoran_birthplace_of_freedom,dark_markets,aquatic_adventures} data/rules_tables/monster_chassis data/rules_tables/companion_chassis src/rules_core/rules_data_package.rs`,
`git clean -fd data/rules_tables/{andoran_birthplace_of_freedom,dark_markets,aquatic_adventures} data/corpus/{andoran_birthplace_of_freedom,dark_markets,aquatic_adventures}`, and the empty marker blocks put back
(`python3 scripts/book_registry.py --check` -> current).

## How a join uses it

After the added inventory holds the batch (`python3 scripts/book_inventory_producer.py --out docs/work-inventory.pathfinder-1e-added.json --book <ids>`), with the oracle env set:

```
python3 scripts/transcribe_monster_tables.py <ids with monster or monster_ability units> --no-normalise
python3 scripts/transcribe_companion_tables.py <ids with companion units> --no-normalise
python3 scripts/book_registry.py --join <ids> && python3 scripts/book_registry.py --write   # registers the tables on disk
cargo run --locked --release --bin rules_tables_package -- --write      # normalise once (rebuilt with the registry)
for id in <monster ids>; do cargo run --locked --release -p codex-ingest --bin gen_book_cache -- $id; done
for id in <companion ids>; do cargo run --locked --release -p codex-ingest --bin gen_book_cache -- companion:$id; done
python3 scripts/book_lane.py run --id <id> --pcgen-path <path>; python3 scripts/book_lane.py check --id <id>
```

The ids per kind: `python3 -c "import json;[print(m['id']) for m in [json.load(open(f'data/corpus/{i}/book.json')) for i in '<ids>'.split()] if m['kinds'].get('monster',{}).get('pcgen') or m['kinds'].get('monster_ability',{}).get('pcgen')]"` (and `companion`).
What moves: `MONSTER_BOOKS.json` / `COMPANION_BOOKS.json` gain one row per book; `rules_data_package.rs` gains the
generated rows (so `TABLE_IDS` and `schemas/rules/rules_tables.schema.json` grow; the schema test prints the new
file); the books' `book.json` `registry` gains `monster_data_package` / `companion_data_package`. The count pins that
read `MONSTER_BOOKS` / `COMPANION_BOOKS` (monster and companion catalog counts, the chassis fingerprints in
`monster_chassis.rs` tests) are the join's by-hand pins; `book_counts.py` prints them.

## Not covered

- `gen_book_cache` rewrites `LICENSE.json` (keeps `license_declaration`, drops `classified_by_cycle`); the join's
  `book_lane.py run` afterwards rewrites it again. Not tested together here.
- Monster rows that declare `NAMEISPI:YES` are dropped by the transcriber (2 in andoran): `book.json` still counts
  them `pcgen` and lists them as join units until `book_lane.py` learns the PI reason; the lane check for such a
  book was not run.
- A book with `companion` units in a file the added inventory types otherwise (the `animal_archive` shape) still
  needs its `ADDED_BOOK_COMPANION_FILES` row.
- A book with a `COMPANION_CLASSES` table: the list exists, no real book exercised it.
- The enrichers (`enrich_monster_raw_tokens`, `enrich_monster_ability_raw_tokens`, `enrich_companion_raw_tokens`),
  `stamp_monster_ability_provisional_facets.py` and the reach-gate `UNREACHED_RECORD_FINDINGS` for orphan
  abilities (16 in andoran, 12 in dark_markets) were not run or changed.
- Only 3 books; a transcriber refusal shape (multi-DESC rows, a file in two places) in another book is not
  exercised; such a book is simply not registered and stays a join todo.
- `rules_tables_package --write` / `--check` did not run on the new tables (the cargo slot was held for over 40
  minutes; `run_tests.sh` exit 75). The tables load as their row types (`gen_book_cache` deserialised them through
  `monster_chassis::MONSTER_BOOKS` / `companion_chassis::COMPANION_BOOKS`), but the canonical form and licence
  stamp of the normaliser are unproved; the join's normaliser run is the first.
- No test of `monster_chassis` / `companion_chassis` / desktop catalog suites with the new rows (pins of a batch).
