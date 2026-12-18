# CODEX-184 cycle receipt

Card ID: CODEX-184 (found in E7.7, CODEX-96). Status: complete.
YouTrack: CODEX-184 State Done (read back by REST after the write); comments: 3 (start, code written, closing).
Found cards: none.
Code commits: 2d47a6262c, 9b37d18e0a, e46380f786 on `stc48/found-CODEX-184` (rebased onto origin/tranche-48 at landing; find them with `git log --grep 'found CODEX-184'`). Base: origin/tranche-48 `8be13d2ed9`.
Write scope (lead grant 2026-12-17): the files below. No converter change, so no data regeneration.

## Criterion
"Importer stops saving a creature's natural attacks as gear lines (8 R7 rows)."

## Change
- `crates/codex-ingest/src/pcg_import/map.rs` `read_item`: an `EQUIPNAME` line that is a natural weapon (its name holds `(Natural/`, or the set places it in a `Natural-Primary` / `Natural-Secondary` entry) is not saved as gear (custom record or equipment selection). Its report line is `Derived`, "not held: a natural attack of the race or template". Its placements keep `held: None`, so `place_copies` skips them. The attack lines come from the held template (CODEX-183), unchanged.
- `tests/fixtures/pcg_characters/differences-import.tsv`: the 8 rows deleted (`gear.{bite_natural_primary,claws_natural_primary,natural_primary_slap_tail,natural_primary_wing}@equipped[.weight]`).
- `tests/fixtures/pcg_characters/difference-count.txt`: 80 -> 72 (`awk 'NR>1' tests/fixtures/pcg_characters/differences-import.tsv | wc -l` -> 2, plus `awk 'NR>1' tests/fixtures/pcg_characters/differences-sheet.tsv | wc -l` -> 70; 72 total).
- `crates/codex-ingest/tests/pcg_import_stacks.rs`: `stacks_samples_emit_one_copy_per_line` counts no natural weapon line as a held line (it failed `pf_goldielocks: 0 stacks for 4 held lines` after the fix).
- `scripts/tests/test_equipment_name_census.py`: pre-existing red on the base (not caused by this card): it pinned the resolver's last table `MELEE_TACTICS_TOOLBOX_GAP_ROWS` and 30 gap tables; E1.10 (`e6fd6d6a82`) added `BLOOD_OF_THE_BEAST_GAP_ROWS`. Re-pinned to what `python3 -c 'import sys; sys.path.insert(0,"scripts"); import equipment_name_census as E; t=E.catalog_table_ids("."); print(t[-1], sum(x.startswith("equipment_gap_tables/") for x in t))'` prints: `equipment_gap_tables/BLOOD_OF_THE_BEAST_GAP_ROWS 40`. Retro correction logged.
- No new test file, so no test-inventory row.

## Tests (TDD)
- New test `pcg_import::fixtures_tests::pcg_import_fixtures_a_natural_weapon_is_no_gear_line` (pf_goldielocks.pcg from the pinned oracle): no gear named bite/claw/slap/wing, and each of the 4 lines has the Derived report line.
- Red: `scripts/run_tests.sh -- cargo test -p codex-ingest --lib pcg_import_fixtures_a_natural_weapon` -> panicked, gear `["Bite (Natural/Primary)", "Claws (Natural/Primary)", "Tail Slap (Natural/Primary)", "Wing (Natural/Primary)", "power_attack"]` (4 custom records), `0 passed; 1 failed`.
- Green: `scripts/run_tests.sh -- cargo test -p codex-ingest --lib pcg_import_fixtures` -> `36 passed; 0 failed`.

## affected_tests.py
`python3 scripts/affected_tests.py --base origin/tranche-48` (before the stacks and census edits):
```
4 changed files; 19 test files picked
run now:
  rust unit tests:
    cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- added_book_records_reach_the_player:: authoring_workbench:: character_hub:: import_writes_equipment_sets:: pcg_import_parity_desktop:: pcg_sample_dir_import::
    cargo test -p codex --lib -- saved_character::equipment_sets::
    cargo test -p codex-ingest --lib -- pcg_import::fixtures_tests:: pcg_import::map::
  rust integration test targets:
    cargo test -p codex-ingest --test equipment_sets_pcg_population --test pcg_import_custom --test pcg_import_monster_race --test pcg_import_notes --test pcg_import_operator_file --test pcg_import_parity --test pcg_import_sf --test pcg_import_stacks --test pcg_import_unmapped
  python script tests:
    python3 -m unittest scripts/tests/test_check_difference_table.py
left to the PR check (slow tier, never per batch; 92; names in --json):
  desktop unittests src/main.rs [codex_desktop]: 92 tests
why: map.rs, fixtures_tests.rs rule 2 (module of codex-ingest lib); difference-count.txt, differences-import.tsv rule 3 (named by 9 tests, 0 stages)
```
Added by hand: `scripts/tests/test_equipment_name_census.py` (names `Bite (Natural/Primary)`, found by `grep -rln 'Natural/Primary'`).

Runs (`CARGO_TARGET_DIR=$HOME/cargo-target/stc48-found-CODEX-184`, through `scripts/run_tests.sh`, guests):
| command | result |
|---|---|
| `cargo test -p codex-ingest --lib pcg_import_fixtures` | 36 passed, 0 failed |
| `cargo test -p codex-ingest --test pcg_import_parity` | 21 passed, 0 failed (list and count test green with the 8 rows deleted, count 72) |
| `cargo test -p codex-ingest --test equipment_sets_pcg_population --test pcg_import_custom --test pcg_import_monster_race --test pcg_import_notes --test pcg_import_operator_file --test pcg_import_sf --test pcg_import_stacks --test pcg_import_unmapped` | 1+7+5+7+1+8 passed; `pcg_import_stacks` 8 passed 1 failed (see Change), fixed, rerun `--test pcg_import_stacks` 9 passed; `--test pcg_import_unmapped` 6 passed |
| `cargo test -p codex --lib -- saved_character::equipment_sets::` | 13 passed |
| desktop picked set (command above), test-01, at 9b37d18e0a | `pcg_import_parity_desktop::` 29 ok of 29 run, `pcg_import_parity_desktop_pf_goldielocks ... ok`; at receipt time 370 of 725 `... ok`, 0 FAILED lines (`grep -c ' ok$'`, `grep -c FAILED` on the log). The rest of the set is the PR check's (AGENTS.md rule 10). |
| `python3 -m unittest scripts/tests/test_check_difference_table.py` | OK |
| `python3 -m unittest scripts/tests/test_equipment_name_census.py` | 1 failure on the base (stale pin), OK after the re-pin, 10 tests |

## Audits (section 6, on `origin/tranche-48...HEAD`)
1. Bundle-tag leaks: printed nothing (grep rc=1).
2. No-stub: printed nothing (grep rc=1).
3. Name guard: `name-terms: stdin 94 lines, 0 hits`, rc=0.
4. PI: not applicable, no record added.
5. Four-check: `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
6. PDF: not applicable.

## Does not cover
- A natural weapon line written in another form (no `(Natural/` in the name and no `Natural-*` set entry, e.g. an old `*Bite` name) is still read as gear. `grep -l 'Natural/' $PCGEN_REPO_DIR/code/testsuite/PCGfiles/*.pcg tests/fixtures/pcg_characters/*/*.pcg` lists 7 files: pf_goldielocks (the only one of the 7 parity samples, compared value by value) and 6 non-Pathfinder oracle files (35e_Alice, 35e_CloudGiantHalfDragon, 35e_Fran, 35e_JimDop, msrd_Elwood, msrd_Ilyana), which only `pcg_import_fixtures_every_file_converts_and_every_line_is_reported` reads (passed); no PCGen export compares their gear.
- A manufactured weapon a player put into a `Natural-*` entry would be dropped too; PCGen does not allow that.
- The desktop picked set ran 370 of 725 tests locally (0 failed) at receipt time; the rest and the slow tier are the PR check's.
