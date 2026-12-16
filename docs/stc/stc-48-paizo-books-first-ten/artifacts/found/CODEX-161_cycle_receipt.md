# CODEX-161 cycle receipt

Card ID: CODEX-161 (found in E7.3, CODEX-92). Status: complete.
YouTrack: CODEX-161 State Done (read back by `get_issue`); comments: 3 (start, code step, closing). No tag: no operator question; the key format is an implementation choice inside the card's own "Needs" line.
Found cards: none.
Base: `origin/tranche-48` `2b63eedfa8`. Code commit `b2098dd788` (before the rebase; see `git log --grep 'found CODEX-161'` on tranche-48).
Write scope: `src/rules_core/pilot_compute/sf_companion.rs` (engine), `crates/codex-ingest/src/pcg_import/map.rs` (importer), `apps/desktop/src-tauri/src/sf_creation.rs` (picker), the tests in `crates/codex-ingest/tests/pcg_import_sf.rs` and the gate's companion view in `crates/codex-ingest/tests/pcg_import_parity.rs`, `tests/fixtures/pcg_characters/differences-import.tsv`, `tests/fixtures/pcg_characters/difference-count.txt`, this receipt, one `progress.md` cycle-log line, the retro event file.

## The rows and what closed them

Rows (`differences-import.tsv`, R3): `sf_mechanic_drone feat.skillfocus held absent`, `sf_mechanic_drone feat.skillfocus.computers held absent`.

- **Follower key** (`sf_companion::follower_choice_key(race, chooser)` -> `drone>core:feat:skill_focus`; `>` is in no rule id: a scan of every `data/starfinder-1e/sheet_rules/**/*.json` id printed `ids with >: 0`). A follower's own pick of a choice its master may also answer is saved under it on the master's save.
- **Engine:** `follower_seeds` gives each follower the master's picks without any follower-keyed entry, then lays that follower's own keyed picks over them (same chooser: the follower's replaces the master's). The master's held set never reads a keyed entry (no rule has that id). So the drone holds Skill Focus (Computers) only, and the mechanic Skill Focus (Engineering) only.
- **Importer:** `convert_onto_master` now takes a companion file's `CATEGORY:FEAT` lines (`companion_feat_picks`): the feat as the pick of the follower's held pool line whose member list names it (`core:pool_option:drone_feat_skill_focus` -> `core:feat:skill_focus`; skipped when the follower already holds the feat), and each `APPLIEDTO` skill as the pick of the feat's own skill offer under the follower key (`drone>core:feat:skill_focus` -> `computers`).
- **Save format / desktop `build_from_input`:** unchanged; a `selectedChoices` row is a free string pair, and `sf_adapter::build_from_input` passes every non-class, non-credits choice into `SfBuild::choices` (module table, `sf_adapter.rs` line 24).
- **Picker (`sf_creation::discover`):** a follower slot whose choosing rule is a feat is offered under the follower key, so the sheet's choices dialog (which sends saved class picks back through `pick_problems`) does not refuse the saved pick as "no such choice". The census `classify` finds such a slot under either key.
- **Gate:** `companion_view` (the drone's sheet in `pcg_import_parity.rs`) now prints a held feat's chosen skills from the follower's own picks, as `starfinder_totals` does for the master.

## Tests (TDD)
- Engine red: `a_followers_own_pick_of_a_choice_its_master_also_answers_stays_its_own` -> `left: Some(["engineering"]) right: Some(["computers"])`, `test result: FAILED. 3 passed; 1 failed` (`scripts/run_tests.sh -- cargo test --locked --lib rules_core::pilot_compute::sf_companion`). Green after the change: `4 passed; 0 failed`.
- Importer red: `a_drone_files_own_feat_and_its_target_are_saved_as_the_drones` -> `left: [] right: ["core:feat:skill_focus"]`, `4 passed; 1 failed` (`scripts/run_tests.sh -- cargo test --locked -p codex-ingest --test pcg_import_sf drone`). Green: `5 passed; 0 failed`.
- Picker red: `a_drones_own_feat_choice_is_offered_under_the_followers_key` -> `no drone>core:feat:skill_focus slot in [... "core:feat:skill_focus", ...]`, `2 passed; 1 failed` (`... --manifest-path apps/desktop/src-tauri/Cargo.toml sf_creation::tests::a_drone`). Green: `sf_creation::tests::` -> `16 passed; 0 failed; 1 ignored` (the ignored one is the slow census, PR check).
- Gate: `scripts/run_tests.sh -- cargo test --locked -p codex-ingest --test pcg_import_parity pcg_import_parity_every_difference -- --nocapture` before the list edit -> exactly 3 failures: the 2 rows "no longer measured" and `116 differences, below the committed 118`. No new row. After the edit it passes (below).

## affected_tests.py output
`python3 scripts/affected_tests.py --base origin/tranche-48` -> `7 changed files; 409 test files picked`, exit 0. Rules per file:
```
apps/desktop/src-tauri/src/sf_creation.rs: rule 2 rust source: bin codex-desktop of codex-desktop, module sf_creation
crates/codex-ingest/src/pcg_import/map.rs: rule 2 rust source: lib codex-ingest of codex-ingest, module pcg_import::map
crates/codex-ingest/tests/pcg_import_parity.rs: rule 1 test file: a rust-tests-dir test
crates/codex-ingest/tests/pcg_import_sf.rs: rule 1 test file: a rust-tests-dir test
src/rules_core/pilot_compute/sf_companion.rs: rule 2 rust source: lib codex of codex, module rules_core::pilot_compute::sf_companion
tests/fixtures/pcg_characters/difference-count.txt: rule 3 data: named by 9 tests, 0 stages
tests/fixtures/pcg_characters/differences-import.tsv: rule 3 data: named by 9 tests, 0 stages
left to the PR check (slow tier, never per batch; 244)
```
Every "run now" command it printed ran, at `b2098dd788`, through `scripts/run_tests.sh` (guest), each with `--locked` added; exit codes:
- desktop `--bin codex-desktop -- abilities:: … sf_creation:: sf_drone_print:: …` (27 modules) -> `909 passed; 1 failed; 190 ignored`, exit 101. The one failure, attributed: `character_hub::tests::every_offered_monster_race_agrees_with_its_converted_record` -> `4 of 1095` (skunk, platypus, walrus x2: rows of bestiary_3/4, records of animal_archive). That is CODEX-152 (Open, `progress.md ## DISCOVERED`, same 4 of 1095, failing at `78fcd3ae25` before this card). This card touches no race record or PF code. Rerun alone at this head: same 4 lines.
- `cargo test -p codex --bin class_census` -> `1 passed`, exit 0.
- `cargo test -p codex --lib -- rules_core::… sf_companion:: …` -> `1397 passed; 0 failed; 47 ignored`, exit 0.
- `cargo test -p codex-ingest --lib -- … pcg_import::map:: …` -> `139 passed; 0 failed`, exit 0.
- `-p codex --test character_records` 53, `class_features` 591, `class_level_progression_11_to_20` 352, `class_level_progression_2_to_10` 1136, `class_levels` 222 (6 ignored), `corpus_catalogs` 54, `race_rules` 154 (1 ignored), `source_audits` 6: all `0 failed`, exit 0.
- `-p codex-ingest --test class_proficiency_line_gate … --test pcg_import_parity --test pcg_import_sf … --test wizard_pilot_pcgen_parity` (23 targets) -> every target `0 failed` (`pcg_import_parity` among them: its gate passes with the edited list and count), exit 0.
- `python3 -m unittest scripts/tests/test_check_difference_table.py` -> `Ran 7 tests`, `OK`.

## Acceptance (row counts)
`E=docs/stc/stc-48-paizo-books-first-ten/artifacts/epic_7; D0=$E/stc47-table.tsv`, `LEFT48` of `epic-breakdown.md` (shared commands):
- `LEFT48 R3` on the base lists (`git show origin/tranche-48:tests/fixtures/pcg_characters/differences-{sheet,import}.tsv`) -> `4`; on the card's lists -> `2`. Drop 2 = the card's 2 rows. Denominator `awk -v P=R3 -f $E/part.awk $D0 | awk 'END{print NR}'` -> `84`.
- `awk 'FNR>1' tests/fixtures/pcg_characters/differences-{sheet,import}.tsv | wc -l` -> `116` (base `118`); `cat tests/fixtures/pcg_characters/difference-count.txt` -> `116`.
- Card criterion 1: `awk -F'\t' '$1=="sf_mechanic_drone" && $2 ~ /^feat\.skillfocus/' tests/fixtures/pcg_characters/differences-*.tsv | wc -l` -> `0` (base `2`).
- Card criterion 2, `sf_mechanic`'s list does not grow: `awk -F'\t' '$1=="sf_mechanic"' tests/fixtures/pcg_characters/differences-*.tsv | wc -l` -> `1` (base `1`, the credits row); the gate measured no new row.

## Audits (workflow-instruction §6, on the card diff `origin/tranche-48...HEAD`)
1. Bundle-tag leaks: printed nothing.
2. No-stub (case-insensitive): printed nothing.
3. Name guard: `name-terms: stdin 287 lines, 0 hits`, exit 0.
4. PI: `scripts/verify.sh --local --only pi-sweep` -> `RESULT: PASS`; `--only declared-pi-audit` -> `RESULT: PASS`. No new record.
5. Wired integration (four checks): `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
6. Not an E6 card.

Test inventory: no test file added, moved or removed (new tests sit in existing files), so no row changes.

## Build scope
Root `codex` lib and test targets (filtered by the picker), `codex-ingest` lib and 23 test targets, desktop `codex-desktop` bin (27 modules), all at `b2098dd788` on a test guest. No full workspace run and no slow tier (PR check, AGENTS.md rule 10).

## Does not cover
- Only feat-offer choices are follower-keyed (importer and picker). A follower's pick of any other chooser its master could also hold is still saved under the plain id; no such pair exists in the package today (drone choosers are `companion_mod` and drone-only rules), but nothing checks it.
- One follower per race slug: two followers of the same race would share a key. The package offers one drone.
- The importer takes a companion FEAT line only through a held drone pool line whose member list names the feat, or a feat the follower already holds; a feat with neither is still dropped silently (as before). Only skill targets are saved (the feat's `Skills` offer); a feat with another kind of target on a drone is not read.
- The drone's Computers skill total with the +3 is not separately asserted here; the gate compared every drone skill and found no new difference.
- The sheet's choices dialog round trip is proven at the picker (`discover` + `pick_problems`); the frontend dialog that renders the slot was not run.
