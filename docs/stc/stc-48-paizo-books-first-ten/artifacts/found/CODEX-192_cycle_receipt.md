# CODEX-192 cycle receipt

Card ID: CODEX-192 (found in CODEX-186). Status: complete.
YouTrack: CODEX-192 State Done (read back after the write); comments: 2 (start with the red figure, closing).
Found cards: none.
Code commit: `ac0398d563` on `stc48/found-CODEX-192` (rebased onto origin/tranche-48 at landing; `git log --grep 'found CODEX-192'`). Base: origin/tranche-48 `d7234313c2`.
Write scope (lead grant 2026-12-17): `apps/desktop/src-tauri/src/character_hub.rs` only. No converter change, so no data regeneration. No version file changes (D-27).

## Criterion
"Desktop sheet: add the +8 racial bonus on Climb for a speed.climb row (same shape as swim_speed_racial_bonus in character_hub.rs, non-stacking with a racial Climb bonus), with a test using a race that has a climb speed."

## Change
- `apps/desktop/src-tauri/src/character_hub.rs`: `swim_speed_racial_bonus(sheet)` became `movement_speed_racial_bonus(sheet, skill)`: for `swim` and `climb` only, with a `speed.<skill>` row > 0, the skill total adds +8 racial less the highest racial bonus on that skill already in the racial fold (`feat_skill_bonuses.racial_and_class`, non-group, `Racial`); 0 for every other skill. Detail `; <skill> speed +8 racial` (the Swim text is unchanged: `swim speed +8 racial`). One caller (`grep -n 'movement_speed_racial_bonus' apps/desktop/src-tauri/src/character_hub.rs` -> the call and the definition). Source of the rule: CRB Climb; PCGen `BONUS:SKILL|Climb|8|PREMOVE:1,Climb=1|TYPE=Racial` (`awk -F'\t' '$1=="Climb"' $PCGEN_REPO_DIR/data/pathfinder/paizo/roleplaying_game/core_rulebook/cr_skills.lst`).
- New test `character_hub::starter_seed_tests::a_climb_speed_adds_8_racial_on_climb` (in the same file; no new test file, so no inventory row; `python3 scripts/test_inventory.py check` -> `ok: 1444 units = 1444 inventory rows`).

## Tests (TDD)
- Red (local, both guests refused ssh): `cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- a_climb_speed_adds_8_racial_on_climb` -> `left: 5 right: 13`, detail `+5 the engine's total (skill.selected_modifier.climb)`: Vanara fighter 1, engine Climb 5, no +8.
- Green: in the run below, `a_climb_speed_adds_8_racial_on_climb ... ok`; the Swim test of CODEX-186 `pcg_import_parity_desktop_a_creatures_fly_takes_its_size_and_a_swim_speed_adds_8_to_swim ... ok` (Swim 24 and detail text kept); `speed_climb_row_for_a_vanara_none_for_aldric ... ok`.

## affected_tests.py
`python3 scripts/affected_tests.py --base origin/tranche-48`:
```
1 changed files; 34 test files picked
run now:
  rust unit tests:
    cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- abilities:: authoring_workbench:: campaign_folder:: characterHub::appendToCharacter:: characterHub::reSaveCharacter:: characterHub::recomputeCharacter:: character_custom:: character_hub:: character_ledger:: class_facts:: <module> <module> <module> <module> encounter_rating:: packs::character:: pcg_sample_dir_import:: pf1_adapter:: pf_catalog_dump_hash:: print::blocks::print_pf_blocks:: <module> print::layout::sf1e:: print::print_golden:: print::print_proof:: print::print_smoke:: race_trait_picker:: report_api:: rule_system_adapter:: sf_adapter:: sf_catalog:: sf_choices:: sf_creation:: sf_level_up:: stub_adapter:: (lead, 2026-12-20: the names of some existing modules are cut from this pasted line as `<module>`; the picker prints the full list again: `python3 scripts/affected_tests.py --base <ref>`)
left to the PR check (slow tier, never per batch; 207; names in --json):
  desktop unittests src/main.rs [codex_desktop]: 207 tests
why (rule per changed file):
  apps/desktop/src-tauri/src/character_hub.rs: rule 2 rust source: bin codex-desktop of codex-desktop, module character_hub
```

Runs (through `scripts/run_tests.sh`, `CARGO_TARGET_DIR=$HOME/cargo-target/stc48-found-CODEX-192`; test-01 and test-02 refused ssh, so both ran local):
| command | where | result |
|---|---|---|
| the red command above | local | 0 passed, 1 failed (intended) |
| the picker's "run now" command, verbatim, with `--locked` | local | `test result: ok. 1025 passed; 0 failed; 210 ignored; 0 measured; 505 filtered out; finished in 5778.48s`, exit 0 |

The 207 slow tests are the PR check's (AGENTS.md rule 10).

## Audits (section 6)
1. Bundle-tag leaks (`git diff origin/develop... -- . ':!docs/stc' | grep -nE ...`): 0 lines.
2. No-stub (on this card's diff): printed nothing.
3. Name guard (on this card's diff): `name-terms: stdin 81 lines, 0 hits`, rc 0.
4. PI: not applicable, no record added.
5. Wired integration: the changed function has one production caller (the skill total rows of the load response); no handler, no fixture data, no would-have string.
6. PDF: not applicable.

## Does not cover
- Non-stacking: the code takes the higher of +8 and a racial Climb bonus already held, but no offered race with a climb speed also holds a racial Climb bonus in its traits, so that branch is shared with Swim and not exercised by a Climb test (the Vanara's `skill.trait_modifier.climb` row is absent, asserted).
- A climb speed from a spell, item or feat that is not a `speed.climb` row of the load response is not read.
- No committed PCGen parity character has a climb speed (`grep -c climb tests/fixtures/pcg_characters/differences-sheet.tsv` -> 0), so no difference row moves and no PCGen export compares a Climb total with the +8.
- The printed sheet reads the same `skill.total.climb` row; no print test was added for the +8.
