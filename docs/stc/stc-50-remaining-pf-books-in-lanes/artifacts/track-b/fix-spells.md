# fix-spells receipt (todo T-6): the spell kind from the generated lists

Tree `.worktrees/stc50-fix-spells`, branch `stc50/fix-spells` from `origin/tranche-50` at bd00293914.

## What was by hand, and what makes it now

A held spell book (`blood_of_the_beast`, the last one added) is registered in 12 places
(`git grep -n -i -E 'blood_of_the_beast|BOTB|botb::' -- src crates apps/desktop/src-tauri/src`). Before this change
3 were generated (`catalog_module`, `spell_catalog_book`, `spell_ingest_books`) and the rest were by hand. Now
`scripts/book_registry.py` makes all of them for a new book with spells (`needs` = `kind:spell`):

| Place | List (marked block) | File |
|---|---|---|
| compiled module `rules_catalog/<id>/mod.rs`, `spell_list.rs` | `spell_module` (whole files, new) | `src/rules_core/rules_catalog/<id>/` |
| `pub mod <id>;` | `catalog_module` (was) | `src/rules_core/rules_catalog/mod.rs` |
| `BookInput` row | `spell_ingest_books` (was) | `crates/codex-ingest/src/bin/ingest_spells.rs` |
| the ids test list | `spell_ingest_ids` (new) | same file, test `BOOKS` order |
| `BookSpec` (the record writer) | `spell_lane_books` (new) | `crates/codex-ingest/src/pcgen_import/cache_gen/spell_lane_dump.rs` |
| the served catalog chain | `spell_resolver_rows` (new) | `src/rules_core/spell_resolver.rs` |
| code -> book dir | `spell_catalog_book` (was) | `apps/desktop/src-tauri/src/spell_catalog.rs` |
| mapping test chain, known-code test | `spell_catalog_expected`, `spell_catalog_known_book` (new) | same file |
| package registry line | `spell_list_package` (new) | `src/rules_core/rules_data_package.rs` |
| replaced-table line | `spell_list_replaced` (new) | `src/rules_core/rules_catalog/control_tests.rs` |
| ingest panel row and its order test | `ingest_diagnostic_book`, `ingest_diagnostic_order` (new) | `apps/desktop/src-tauri/src/corpus_ingest_diagnostic.rs` |

The generated rows use full paths (`codex::rules_core::rules_catalog::<id>::spell_list::SPELL_LIST`) and the book code as
a string, so no `use` line, `SPELL_BOOK_*` const or `map_*_entry` fn is needed per book. Held books keep their hand rows;
each block starts empty for them (`python3 scripts/book_registry.py --check` on the tree without a new book: `29 of 29
lists current`). The module text is the held `blood_of_the_beast` copy with the id replaced; 9 of the 36 held `spell_list.rs` files have
that text with their id replaced, the books added most recently among them (`cd src/rules_core/rules_catalog && for d in $(git ls-files | grep '/spell_list.rs$' | cut -d/ -f1); do sed "s/$d/ID/g" $d/spell_list.rs | md5sum; done | sort | uniq -c`;
the other 27 are older shapes, kept as they are). `--check` fails when a module file differs
from its template; `--write` writes it; `--join` writes it at once, so the two lists that need the file
(`catalog_module`, `spell_catalog_book`) admit the book in the same call. `spell_file` (basename of the one top-level
`*_spells.lst`) is a new derived field.

Not generated, still the join's: the count pins the new rows move (spell catalog total in `spell_catalog.rs`
`every_row_whose_rule_states_components_serves_them`; the failing run prints the value) and
`schemas/rules/rules_tables.schema.json` (written by a test, command below).

## Decisions (made without the operator)

1. Full paths in generated rows instead of generated `use` lines: a `use {a, b, c}` list is one line per file, not a
   list of rows.
2. `copy_variants: false` for a new book. Tried `true` on `arcane_anthology`: its three `.COPY=` rows
   (`arca_spells.lst:51,53,55`) became records named in clear although their base rows declare `NAMEISPI:YES`
   (`arca_spells.lst:8`); `ingest_spells` screens the `.COPY=` line, which carries no `NAMEISPI`. Not shipped; a todo.
3. The pilot `pathfinder_society_field_guide` was made whole in this tree as the proof, not committed: its `book.json`
   is a book folder file and its join moves pins. The next join runs `--join` for it (it has spells, so the new lists
   apply), see below.
4. `book_lane.py run` drops `book.json` `registry` (known); the proof saved and put back the registry, as J1 did.

## Proof (TDD and real books)

- Test first: `scripts/tests/test_book_registry.py`
  `test_join_gives_a_spell_book_its_module_and_every_spell_list` (a scratch book with a `.pcc` and one `*_spells.lst`
  under a scratch oracle) failed with `FileNotFoundError: .../rules_catalog/zz_new_book/spell_list.rs`, then passed.
  It also checks that a module edited by hand makes `--check` name `spell_module`. `scratch_repo()` now copies the
  module files of registered books (else the old `test_a_new_book_joins_every_list` reads them as stale once a spell
  book is joined). `cd scripts && python3 -m unittest tests.test_book_registry`: 5 tests OK.
- Real books, in this tree only (oracle at the pin 7f818006e3): `pathfinder_society_field_guide` (on tranche-50),
  `arcane_anthology` and `black_markets` (`git checkout origin/stc50/book/<id> -- data/corpus/<id>`). Run:
  `book_registry.py --join <id>` (the two lane books' non-spell entries removed for the proof), `--write`, `--check`
  (`29 of 29 lists current`), `cargo run --locked -p codex-ingest --bin ingest_spells -- <id>` (13, 26, 41 entries;
  printed by the run), `cargo run --locked -p codex-ingest --bin gen_cache_spell_lane_dump` (no held record and no
  pilot record changed: `git status --porcelain data/corpus` lists only the two lane folders and the pilot `book.json`),
  `book_lane.py run` then `check` (green for all three).
- Held after the run (`python3 -c "import json;print(json.load(open('data/corpus/<id>/book.json'))['kinds']['spell'])"`):
  `pathfinder_society_field_guide` 13 of 13, `black_markets` 26 of 26, `arcane_anthology` 41 of 45 (see Not covered).
- Five records against their PCGen lines (by hand, `grep -n '^<name>' <lst> | tr '\t' '\n'`):

| Record | PCGen line | Agrees |
|---|---|---|
| `black_markets` `codespeak` | `bm_spells.lst:7` SCHOOL:Transmutation, CLASSES ...=2 | school, level 2, DESC |
| `black_markets` `euphoric_cloud` | `bm_spells.lst:29` SCHOOL:Conjuration, no CLASSES | school; level none (the line has no level) |
| `arcane_anthology` `force_sword` | `arca_spells.lst:12` SCHOOL:Evocation, CLASSES ...=2 | school, level 2, first DESC |
| `arcane_anthology` `codex_named_unit_spell_arcane_anthology_arca_spells_lst_26` | `arca_spells.lst:26` NAMEISPI:YES, Transmutation, =6 | name redacted (`pi_field` name), school, level 6 |
| `pathfinder_society_field_guide` `bite_the_hand` | `pfsfg_spells.lst:12` | unchanged pilot record, now in the served table |

- Cargo (`CARGO_TARGET_DIR=$HOME/cargo-target/stc50-fix-spells`, each through `scripts/run_tests.sh`): see "Tests".

## How a join uses it

After the lane folders are taken and before the whole-tree generators (section 5 of `workflow-instruction.md`):

```bash
python3 scripts/book_registry.py --join <ids>   # a book with spell units gets the 9 spell lists, catalog_module,
                                                # spell_catalog_book, spell_ingest_books and its module files
python3 scripts/book_registry.py --write
for id in <ids with spells>; do cargo run --locked --release -p codex-ingest --bin ingest_spells -- $id; done
                                                # writes data/rules_tables/<id>/spell_list/SPELL_LIST.json
cargo run --locked --release -p codex-ingest --bin gen_cache_spell_lane_dump
                                                # writes data/corpus/<id>/spell/*.json; never overwrites a record
RULES_SCHEMA_OUT=$PWD/schemas/rules cargo test --locked -p codex --lib -- rules_core::sheet_rule::schema_publish_tests::published_schemas_match_the_serde_types
                                                # the new tables' branches in rules_tables.schema.json
# then rules_tables_package --write/--check, book_lane.py run + check per book (save and restore book.json registry),
# the converter and book_counts as today
```

Lists that move: the 12 above; pins that move (by hand, from the failing test's print): the spell catalog total and
"without components" count in `apps/desktop/src-tauri/src/spell_catalog.rs`. The pilot `pathfinder_society_field_guide`
needs only `python3 scripts/book_registry.py --join pathfinder_society_field_guide` and the commands after it.

## Tests

Changed files (`git diff --name-only origin/tranche-50`): `scripts/book_registry.py`, `scripts/tests/test_book_registry.py`
and seven Rust files that get only empty marker blocks (plus one comma in `corpus_ingest_diagnostic.rs`:
`git diff origin/tranche-50 -- '*.rs' | grep '^[-+] ' | grep -v 'GENERATED book_registry'` prints that line only).
Run, on the proof state (three books joined) unless said:

- `PCGEN_CORPUS_ROOT=... python3 -m unittest tests.test_book_registry tests.test_book_lane` (in `scripts/`), on the
  committed state: 18 tests OK.
- `cargo build --locked -p codex-ingest --bin ingest_spells --bin gen_cache_spell_lane_dump`: built (codex lib with
  the three generated modules, resolver rows and package lines; codex-ingest with the generated `BookInput` and
  `BookSpec` rows); both run as above.
- `RULES_SCHEMA_OUT=$PWD/schemas/rules scripts/run_tests.sh -- cargo test --locked -p codex --lib -- rules_core::sheet_rule::schema_publish_tests::published_schemas_match_the_serde_types`:
  1 passed (schema +234 lines for the three tables, not committed).
- The same build's codex lib test binary, filters `rules_core::rules_data_package:: rules_core::rules_catalog::control_tests:: rules_core::spell_resolver:: rules_core::rules_catalog::golden_tests:: rules_core::sheet_rule::schema_publish_tests::`:
  30 passed, 0 failed (run directly: no cargo slot was free for 45 minutes and nothing needed compiling).
- `python3 scripts/book_registry.py --check`: `29 of 29 lists current` (proof state and committed state).
- `python3 scripts/package_name_guard.py --baseline scripts/package_name_guard_baseline.json`: PASS.
  `python3 scripts/test_inventory.py check`: ok (no new test file).
- **Not run**: the desktop crate (`spell_catalog::`, `corpus_ingest_diagnostic::`, which compile the generated
  desktop rows) and the codex-ingest `ingest_spells` test module (`spell_ingest_ids`): both waited 45 minutes behind
  the host's cargo slot limit and were stopped at the time box. The committed blocks are empty, so they change nothing
  for the PR check; the first join with a spell book compiles them (`cargo test --locked --bin codex-desktop -- spell_catalog:: corpus_ingest_diagnostic::`
  in `apps/desktop/src-tauri`, `cargo test --locked -p codex-ingest --bin ingest_spells`).

## Not covered

Shape counts over the lane branches (87 books with spell units; 11 with a `.COPY=` row in a spells file; 9 with a
second spells file in a subfolder; 0 without exactly one top-level `*_spells.lst`):

```bash
P=$PCGEN_CORPUS_ROOT; n=0; c=0; m=0; z=0
for r in $(git for-each-ref --format='%(refname:short)' 'refs/remotes/origin/stc50/book/*'); do id=${r#origin/stc50/book/}
  rel=$(git show $r:data/corpus/$id/book.json | python3 -c "import json,sys;m=json.load(sys.stdin);print(m['pcgen_path'] if m['kinds'].get('spell',{}).get('pcgen',0) else '')")
  [ -z "$rel" ] && continue; n=$((n+1)); top=$(ls $P/$rel | grep -c '_spells.lst$'); all=$(find $P/$rel -name '*_spells.lst' | wc -l)
  [ $top -ne 1 ] && z=$((z+1)); [ $all -gt $top ] && m=$((m+1)); grep -l 'COPY=' $(find $P/$rel -name '*_spells.lst') >/dev/null 2>&1 && c=$((c+1))
done; echo "spell books=$n not-one-top-file=$z with-subfolder-spell-files=$m with-COPY=$c"
```

- `.COPY=` spell rows: not made (decision 2); and the lane counts such a unit at its `.MOD` line
  (`arca_spells.lst:52`) while the record writers cite the `.COPY=` line (51), so a record would not be counted held
  either. In `arcane_anthology` these are 3 of the 4 units left (`kinds.spell.excluded` in its `book.json` after the run).
- A second spells file in a subfolder (for example `arcane_anthology/_pfs/pfs_arca_spells.lst`, `Jatembe's Ire`, the
  4th unit left): `ingest_spells` takes one file per book; `--join` picks the one top-level `*_spells.lst`.
- `enrich_spell_raw_tokens`: its `TARGET_BOOKS` does not name new books (as for the pilot); new spell records carry no
  `raw_tokens`, the same as the held `blood_of_the_beast` records.
- A new book whose spell keys repeat an earlier book's: the resolver's first-key-wins dedup drops the later row, as for
  held books; not exercised by the three proof books beyond what the desktop tests print.
- Duplicate book codes: none among the generated codes today (`grep -o '^        "[A-Za-z0-9]*"' apps/desktop/src-tauri/src/spell_catalog.rs | sort | uniq -d` prints nothing with the three proof books in); a later book whose SOURCESHORT repeats a held code is not checked by the tool.

## Todo entries

Each: what | where | the command that shows it.

- `.COPY=` spell rows: screen the base row's `NAMEISPI` and cite the line the lane counts | `crates/codex-ingest/src/bin/ingest_spells.rs` `pi_screen` call for a `.COPY=` row; `scripts/book_lane.py` `held_sources` |
  `grep -n 'COPY=' $PCGEN_CORPUS_ROOT/pathfinder/paizo/player_companion/arcane_anthology/arca_spells.lst`
- Spells in a second file (subfolder) | `ingest_spells.rs` `BookInput.lst_rel` (one file) |
  `find $PCGEN_CORPUS_ROOT/pathfinder/paizo/player_companion/arcane_anthology -name '*_spells.lst'`
