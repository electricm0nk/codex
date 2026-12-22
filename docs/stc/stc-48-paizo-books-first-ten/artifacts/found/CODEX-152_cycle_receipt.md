# CODEX-152 cycle receipt

Card ID: CODEX-152 (found in E1.6, CODEX-23). Status: complete.
YouTrack: CODEX-152 State Done (read back by REST `get`); comments: 6 (3 earlier by other cards, then start, gate step, closing). No tag: no operator question.
Found cards: none.
Base: `origin/tranche-48` `a9642c7434`. Code commits `a5b2bf89d2` and `73fd91079f` (before the rebase; see `git log --grep 'found CODEX-152'` on tranche-48).
Write scope: `src/rules_core/sheet_rule.rs`, `src/rules_core/race_resolver.rs`, `src/rules_core/pilot_compute/class_chassis_sheet_rules.rs` (fix and unit test), `apps/desktop/src-tauri/src/character_hub.rs` (the roster test's lookup), this receipt, one `progress.md` cycle-log line, the retro event file.

## Cause and fix

- Cause: `SheetRulePackage::find` returns the alphabetically first book. Since E1.4 attempt 3 (`e9260e5e17`) added `data/sheet_rules/animal_archive/monster/{skunk,platypus,walrus}.json`, `animal_archive` sorts before `bestiary_3` and `bestiary_4`. So a monster race met the Animal Archive companion record of the same slug. This changed the player's sheet, not only the test: `racial_hit_dice("race:walrus")` gave 5 racial hit dice (Animal Archive) in place of 4 (Bestiary 4), and a walrus race seed held `animal_archive:monster:walrus` (`held_set`).
- Fix: `SheetRulePackage::race_record` / `race_records` / `race_record_of_kind` (kind `race`, then `monster`, as before). For each kind, the record of the book the monster-table row comes from is taken first; `find` is the fallback. `race_resolver::monster_race_book(record_slug)` maps the record slug to that book once (a `OnceLock` map over `monster_race_rows()`, the first-sorting book when two tables state a key, the rule `monster_race_row` already used). It matches by record slug, so a key that is not its own slug (`rat (donkey)`, `charau-ka`) is found too.
- Callers: `held_set_skipping` (race seed) and `racial_hit_dice` (and through it `racial_class_level`, the roster, creation and the chassis). The roster test reads the monster record first through `race_record_of_kind`, as before.

## Tests (TDD)

- Red: `a_monster_race_reads_the_record_of_its_own_book_when_another_book_shares_its_slug` (`class_chassis_sheet_rules.rs`), with `race_record` doing the old lookup -> `left: Some("animal_archive:monster:walrus") right: Some("bestiary_4:monster:walrus")`, `0 passed; 1 failed` (`scripts/run_tests.sh -- cargo test --locked --lib -- a_monster_race_reads_the_record_of_its_own_book`, result `20261216T230244Z-793101`, test-01). Green after the book preference: `20261216T230440Z-812422`, exit 0.
- The card's test before the card: `every_offered_monster_race_agrees_with_its_converted_record` failed `4 of 1095` (skunk, platypus, walrus x2) at `78fcd3ae25` and `97b33eb3fa` (card comments, results `20261215T145824Z-2487`, `20261215T145804Z-4192485`), and again in my first picked run at `a5b2bf89d2`.
- Rework (retro event `rework`): at `a5b2bf89d2` the card's test printed `8 of 1095` other lines (`race:rat (donkey): size Some("S") in its row, None on its record`, `race:charau-ka`, `race:aluum`, ... 8 in all; result `20261217T001040Z-1176675`, test-02). Two causes, both mine: the test lookup had been made race-first, and the book was found by raw key, not by slug. Fixed in `73fd91079f`. Then alone: `every_offered_monster_race_agrees_with_its_converted_record ... ok`, `every_monster_table_creature_is_offered_or_withheld_by_name ... ok`, `2 passed; 0 failed` (`scripts/run_tests.sh -- bash -c '... cd apps/desktop/src-tauri && cargo test --locked --bin codex-desktop -- every_offered_monster_race every_monster_table_creature'`, result `20261217T001853Z-1188198`).

## affected_tests.py output

`python3 scripts/affected_tests.py --base origin/tranche-48` at `73fd91079f` -> `5 changed files; 491 test files picked`. Rules per file:
```
apps/desktop/src-tauri/src/character_hub.rs: rule 2 rust source: bin codex-desktop of codex-desktop, module character_hub
docs/retro/events/stc48-found-codex-152.jsonl: rule 6 docs: docs
src/rules_core/pilot_compute/class_chassis_sheet_rules.rs: rule 2 rust source: lib codex of codex, module rules_core::pilot_compute::class_chassis_sheet_rules
src/rules_core/race_resolver.rs: rule 2 rust source: lib codex of codex, module rules_core::race_resolver
src/rules_core/sheet_rule.rs: rule 2 rust source: lib codex of codex, module rules_core::sheet_rule
left to the PR check (slow tier, never per batch; 325 at a5b2bf89d2)
```
Every one of its 14 "run now" commands ran, at `73fd91079f`, in one door run (`scripts/run_tests.sh -- bash -c "<the 14 commands>"`, result `20261217T002232Z-1193664`, test-01, exit 0, 6519 s):
- desktop `--bin codex-desktop -- abilities:: … character_hub:: … stub_adapter::` -> `1221 passed; 0 failed; 234 ignored`, exit 0.
- `-p codex --bin class_census` -> `1 passed`; `-p codex --lib -- rules_core::…` -> `1899 passed; 0 failed; 50 ignored`.
- `-p codex-ingest --bin ingest_race_traits` -> `24 passed`; `-p codex-ingest --lib -- …` -> `288 passed; 0 failed; 1 ignored`.
- `-p codex --test character_records` 53, `class_features` 591, `class_level_progression_11_to_20` 352, `class_level_progression_2_to_10` 1136, `class_levels` 224 (6 ignored), `corpus_catalogs` 61, `race_rules` 184 (1 ignored), `source_audits` 6: all `0 failed`, exit 0.
- `-p codex-ingest --test ability_pool_picks … --test wizard_pilot_pcgen_parity` (23 targets, `pcg_import_monster_race` among them) -> 26 `test result: ok` lines, all `0 failed`, exit 0.

The first picked run at `a5b2bf89d2` was stopped after its desktop and two root steps (desktop `1203 passed; 1 failed`, the card's test, see Rework); it stands as no evidence.

## Acceptance

Card criterion: `every_offered_monster_race_agrees_with_its_converted_record` passes. At `73fd91079f`: `ok` alone (`20261217T001853Z-1188198`) and inside the desktop step above (`1221 passed; 0 failed`). Its count line, as printed in result `20261217T001040Z-1176675`: `monster races offered: 1095; withheld by reason: {"declares no readable base land speed": 73, "its converted record states no racial hit dice": 9}`; the disagreement count is `0 of 1095` (it asserts the list empty).

## Audits (workflow-instruction §6, on the card diff `origin/tranche-48...HEAD`)

1. Bundle-tag leaks: printed nothing.
2. No-stub (case-insensitive): printed nothing.
3. Name guard: `name-terms: stdin 114 lines, 0 hits`, exit 0.
4. PI: `bash scripts/verify.sh --local --only pi-sweep` -> `RESULT: PASS`; `--only declared-pi-audit` -> `RESULT: PASS` (both at `a5b2bf89d2`; `73fd91079f` adds no record or data file). No new record.
5. Wired integration (four checks): `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
6. Not an E6 card.

Test inventory: no test file added, moved or removed (the new test sits in an existing file), so no row changes.

## Build scope

Root `codex` lib, `class_census` bin and 8 test targets (filtered by the picker), `codex-ingest` lib, `ingest_race_traits` bin and 23 test targets, desktop `codex-desktop` bin (the picker's module list), all at `73fd91079f` on test-01. No full workspace run and no slow tier (PR check, AGENTS.md rule 10).

## Does not cover

- A slug shared by a monster-table creature and a record of another book is read from the table's book; a slug shared by two books where neither is a monster table (a plain race in two race books) still goes by `find` (core book, else first-sorting book), unchanged.
- When two monster tables state one key, the first-sorting data book wins, as `monster_race_row` already chose; which printing is right was not checked.
- The importer's monster-race path is covered only by `pcg_import_monster_race` in the picked set; the frontend and the printed sheet were not run for a walrus, skunk or platypus character.
