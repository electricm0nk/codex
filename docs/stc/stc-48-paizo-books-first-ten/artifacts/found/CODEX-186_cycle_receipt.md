# CODEX-186 cycle receipt

Card ID: CODEX-186 (found in E7.7, CODEX-96). Status: complete.
YouTrack: CODEX-186 State Done (read back after the write); comments: 3 (start, cause found, closing).
Found cards: CODEX-192 (a climb speed's +8 racial bonus on Climb is not on the sheet; subtask of CODEX-1, on sprint 233-3, relates to CODEX-186; no committed parity row moves).
Code commit: `df6d577d71` on `stc48/found-CODEX-186` (rebased onto origin/tranche-48 at landing; `git log --grep 'found CODEX-186'`). Base: origin/tranche-48 `0404947780`.
Write scope (lead grant 2026-12-17): the files below. No converter change, so no data regeneration. No version file changes (D-27).

## Criterion
"Fly gets the size modifier and Swim the +8 racial bonus of a swim speed in the engine." Rows: `skill.fly`, `skill.fly.misc`, `skill.swim`, `skill.swim.misc` of pf_goldielocks (4).

## Cause (corrected)
- **Fly: the size modifier was already there.** The red test printed Codex's Fly as `27`, detail `30 ranks; Dexterity -2; class skill +3 (class:dragon); feats +4; size -8`. The missing -8 is the flight maneuverability: the great wyrm's held Dragon Fly Speed sets Maneuverability 3 -1 (Large) -1 (Gargantuan) = 1, so Flight Maneuverability grants Maneuverability (Clumsy), `BONUS:SKILL|Fly|-8` (`ce_abilities_race.lst:1258`, `:1376`). The converted rule `bestiary:race_trait:maneuverability_clumsy` is `print: false`, and the racial-trait skill fold (`feat_skill_bonuses` -> `racial_and_class`) read only printed sheet lines. The card's description was wrong on this point; retro correction logged.
- **Swim:** PCGen's Swim skill row gives `RacialBonus_Swim` 8, `TYPE=Racial`, `PREMOVE:1,Swim=1` (`awk -F'\t' '$1=="Swim"' $PCGEN_REPO_DIR/data/pathfinder/paizo/roleplaying_game/core_rulebook/cr_skills.lst`); no Codex code added it.

## Change
- `src/rules_core/pilot_compute/feat_skill_bonus_sheet_rules.rs`: `feat_skill_bonuses(package, lines, unprinted)`; the racial-trait and class-feature fold reads the held unprinted lines too (the feat fold stays on printed lines). Held unprinted race_trait rules that target a skill: 5 (`python3` scan over `data/sheet_rules/*/*/*.json`, `target` Skill/SkillGroup, `print` false: maneuverability clumsy/good/poor/perfect and a Skinwalker situational line, which the fold lists as situational, not added); unprinted class_feature skill rules: 69, folded only when held and unconditional.
- `apps/desktop/src-tauri/src/character_hub.rs`: `sheet_lines_for` passes the unprinted lines it already rendered; new `swim_speed_racial_bonus`: with a `speed.swim` row > 0 the Swim total adds +8 racial, less a racial Swim bonus the racial fold already holds (same-type racial bonuses do not stack). Detail `; swim speed +8 racial`.
- `src/rules_core/sheet_rule.rs`: one test call updated to the new signature.
- `tests/fixtures/pcg_characters/differences-sheet.tsv`: the 4 rows deleted. `difference-count.txt`: 9 -> 5 (`awk 'NR>1' tests/fixtures/pcg_characters/differences-sheet.tsv | wc -l` -> 3, `awk 'NR>1' tests/fixtures/pcg_characters/differences-import.tsv | wc -l` -> 2).
- No new test file, so no test-inventory row.

## Tests (TDD)
- New desktop test `pcg_import_parity_desktop_a_creatures_fly_takes_its_size_and_a_swim_speed_adds_8_to_swim` (imports pf_goldielocks.pcg from the pinned oracle): Fly 19, Swim 24 (PCGen's `SKILL.8.TOTAL`, `SKILL.18.TOTAL`), Swim detail names the +8.
  - Red (test-01): `left: (Some(27), Some(16)) right: (Some(19), Some(24))`.
  - Green (test-01): `... ok`.
- New core test `creature_race::tests::a_grown_creatures_clumsy_flight_is_its_fly_racial_trait_term`: the racial fold's Fly is -8 with the unprinted lines, none without. Not run red on its own (written with the fix; the desktop red above shows the same missing term). Green.

## affected_tests.py
`python3 scripts/affected_tests.py --base origin/tranche-48` (with all changes): `5 changed files; 473 test files picked` (sheet_rule.rs widens it to most of the `codex` lib and its integration targets; that file changed by one test call only). Its "run now" list: desktop bin modules incl. `character_hub::` and `pcg_import_parity_desktop::`, `cargo test -p codex --lib` over ~90 modules incl. `rules_core::pilot_compute::creature_race::` and `::feat_skill_bonus_sheet_rules::`, `codex-ingest` targets incl. `--test pcg_import_parity --test pcg_import_monster_race`; 325 slow tests left to the PR check. Chosen subset: the modules whose code changed in behaviour (the fold has one non-test caller, `character_hub::sheet_lines_for`: `grep -rn 'feat_skill_bonuses(' --include=*.rs .`) and the gates that read the lists.

Runs (through `scripts/run_tests.sh`, `CARGO_TARGET_DIR=$HOME/cargo-target/stc48-found-CODEX-186[-core]`):
| command | where | result |
|---|---|---|
| `cargo test --locked -p codex --lib -- rules_core::pilot_compute::creature_race:: rules_core::pilot_compute::feat_skill_bonus_sheet_rules:: ...` | test-01 | 10 passed, 0 failed, 2 ignored (slow) |
| `cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- pcg_import_parity_desktop:: --include-ignored` | test-01 | 37 passed, 0 failed (incl. `pf_goldielocks`, `committed_characters`, `the_lists_hold_the_committed_number`) |
| `cargo test --locked -p codex-ingest --test pcg_import_parity --test pcg_import_monster_race` | local (both guests held) | 21 passed + 5 passed, 0 failed |
| `cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop` (whole non-slow bin, started before the list edit) | test-02 | stopped by my 3500 s timeout (exit 124) after 758 tests started: 678 ok, 1 FAILED = `pcg_import_parity_desktop_pf_goldielocks` against the old lists (the 4 rows "no longer measured", as expected), green in the row above after the list edit (`awk '/\.\.\. ok$/{o++} / FAILED$/{f++} END{print o,f}'` on the log). The rest is the PR check's (AGENTS.md rule 10). |

## Audits (section 6, on `origin/tranche-48...HEAD`)
1. Bundle-tag leaks: printed nothing.
2. No-stub: printed nothing.
3. Name guard: `name-terms: stdin 185 lines, 0 hits`, rc 0.
4. PI: not applicable, no record added.
5. Four-check: `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
6. PDF: not applicable.

## Does not cover
- Climb: the same CRB rule for a climb speed (+8 racial Climb) is not built; found card CODEX-192.
- A change to `RacialBonus_Swim` itself (Deep One corruption's -4 without a swim speed) is not read; the +8 is a constant.
- Only one committed character (pf_goldielocks) has a swim speed or a fly maneuverability line; a non-creature race with a swim speed (desktop `speed.swim` from its racial trait) gets the +8 by the same code, but no PCGen export compares one.
- 80 of the desktop bin's non-slow tests did not run here (timeout); the PR check runs them.
