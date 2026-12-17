# CODEX-181 cycle receipt

Card ID: CODEX-181 (found in E7.7, CODEX-96). Status: complete.
YouTrack: CODEX-181 State Done (read back by REST after the write); comments: 2 (start, closing).
Found cards: none.
Code commit: 5675bea956 on `stc48/found-CODEX-181` (rebased onto origin/tranche-48 at landing; find it with `git log --grep 'found CODEX-181'`). Base: origin/tranche-48 `197b0be5a6`.
Write scope (lead grant 2026-12-17): `src/rules_core/sheet_rule.rs`, `src/rules_core/pilot_compute/creature_race.rs` (test), this receipt, `progress.md` cycle log line. No converter change, so no data regeneration.

## Criterion
"Engine sets a character's hit dice so HD-banded template grants are held."

## Change
- `CharacterFacts::from_character` and `CharacterFacts::from_record` (`src/rules_core/sheet_rule.rs`) set `hit_dice` to the character's total class levels, the racial class included (PCGen's `HD`). Before: `from_character` wrote `hit_dice: 0` and `from_record` took the default 0, so `Expr::HitDice` read 0 for every character.
- No new file, so no test-inventory row (a test function added to an existing file).

## Tests (TDD)
- New test `rules_core::pilot_compute::creature_race::tests::a_creatures_hit_dice_hold_its_hit_dice_banded_templates`: on the gold dragon great wyrm (export `pf_goldielocks.txt`, `CLASS.1.LEVEL=30`) both fact builders give hit dice 30, and the held set holds `bestiary:template:dragon_attacks_colossal`, `bestiary:template:dragon_colossal`, `bestiary:template:great_wyrm`.
- Red (before the fix): `scripts/run_tests.sh -- cargo test --locked --lib rules_core::pilot_compute::creature_race` on test-01 -> `left: 0, right: 30` at line 148 (`from_character`), `3 passed; 1 failed`.
- Green (after): same command, test-01 -> `test result: ok. 4 passed; 0 failed`.

## affected_tests.py
`python3 scripts/affected_tests.py --base origin/tranche-48` -> `2 changed files; 455 test files picked`; run now: 1 desktop unit set, `cargo test -p codex --bin class_census`, 1 `codex --lib` set, 1 `codex-ingest --lib` set, 9 integration commands; 305 slow tests left to the PR check; both files matched by rule 2 (rust source, module of the lib). Full print kept beside the run logs (scratchpad `picker181.txt`).

Runs (`CARGO_TARGET_DIR=$HOME/cargo-target/stc48-found-CODEX-181[-b]`, all at `5675bea956`, through `scripts/run_tests.sh`):
| command (picker's, module lists as printed) | host | result |
|---|---|---|
| `cargo test -p codex --lib -- <82 rules_core modules>` | test-01 | 1869 passed, 0 failed, 50 ignored |
| `cargo test -p codex --bin class_census` | test-02 | 1 passed |
| `cargo test -p codex-ingest --lib -- <20 modules>` | test-02 | 248 passed |
| `cargo test -p codex --test character_records -- ...` | test-02 | 53 passed |
| `cargo test -p codex --test class_features -- ...` | test-02 | 591 passed |
| `cargo test -p codex --test class_level_progression_11_to_20 -- ...` | test-02 | 352 passed |
| `cargo test -p codex --test class_level_progression_2_to_10 -- ...` | test-02 | 1136 passed |
| `cargo test -p codex --test class_levels -- ...` | test-02 | 224 passed |
| `cargo test -p codex --test corpus_catalogs -- ...` | test-02 | 54 passed |
| `cargo test -p codex --test race_rules -- ...` | test-02 | 154 passed |
| `cargo test -p codex --test source_audits -- deferral_text_matches_existing_total_engines::` | test-02 | 6 passed |
| `cargo test -p codex-ingest --test ability_pool_picks ... --test pcg_import_parity ... --test wizard_pilot_pcgen_parity` (23 targets) | test-02 | 149 passed, 0 failed (`pcg_import_parity`: 21 passed) |
| desktop: `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- <picker's 33 modules> pcg_import_parity_desktop::` | test-01 | stopped by my own 3500 s timeout (exit 124) at 401 of 1233 tests `... ok`, 0 FAILED lines; `pcg_import_parity_desktop::` 29 ok (all its non-ignored tests). The rest of this set runs in the PR check (AGENTS.md rule 10). |

Counts per row: `awk '{p+=$4; f+=$6} END{print p, f}'` over each log's `test result` lines.

Parity: both comparison tests read the difference lists; `pcg_import_parity` (21 passed) and `pcg_import_parity_desktop::` (29 ok) pass with the lists unchanged, so no row moved in `differences-sheet.tsv` / `differences-import.tsv` and `difference-count.txt` is not re-pinned. The 30 `weapon.*` R7 rows of pf_goldielocks close on the natural-attack card (CODEX-183), which this card unblocks; `LEFT48 R7` is not moved here.

## HD-gated rules the change moves
`grep -rl '"lhs":"HitDice"' data/sheet_rules | wc -l` -> 64 files gate on hit dice; `grep -rl 'HitDice' data/sheet_rules | wc -l` -> 400 files read it at all (most under `bestiary*/monster`). Before the fix every one read 0. No pinned test moved (runs above).

## Audits (section 6, on `origin/tranche-48..HEAD`)
1. Bundle-tag leaks: printed nothing (grep rc=1).
2. No-stub: printed nothing (grep rc=1).
3. Name guard: `name-terms: stdin 58 lines, 0 hits`, rc=0.
4. PI: not applicable, no record added.
5. Four-check: `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
6. PDF: not applicable.

## Does not cover
- Hit dice from a source that is not a class level (a template that adds hit dice, a creature kit's levels not saved as class levels) are not counted: `hit_dice` is the sum of `class_levels` the record carries. The great wyrm's 30 come from its saved Dragon class levels.
- The feat-prerequisite gate (`src/rules_core/feat_prereqs/converted_gate.rs:275`) still classifies an `HD` prerequisite as unverifiable ("the character record carries no hit dice"), so an HD feat prerequisite is reported, not refused; unchanged by this card.
- The desktop picked set ran only 401 of 1233 tests locally (0 failed); the rest and the slow tier are the PR check's.
- The natural attack lines themselves (CODEX-183) are not built here; this proves only that their templates are held.
