# CODEX-185 cycle receipt

Card ID: CODEX-185 (found in E7.7, CODEX-96). Status: complete.
YouTrack: CODEX-185 State Done (read back after the write); comments: 3 (start, step, done). No tag: nothing was decided without the operator.
Found cards: none.
Commits on `stc48/found-CODEX-185` (rebased onto origin/tranche-48 at landing; `git log --grep 'found CODEX-185'`): the code and data commit (`32378381a4` before the rebase), the test fixes, and this receipt. Base: origin/tranche-48 `b5d26e0ac3`.

## Criterion
"Engine applies the LOADMULT size bonus to a four-legged creature's carrying capacity (PRELEGSGTEQ:4)." The rows are the 3 `pf_goldielocks load.*` rows of `tests/fixtures/pcg_characters/differences-sheet.tsv` (`awk -F'\t' '$1=="pf_goldielocks" && $2 ~ /^load\./' tests/fixtures/pcg_characters/differences-sheet.tsv | awk 'END{print NR}'` gives 3 on the base and 0 after).

## Cause
PCGen's `ce__sizes.lst` adds `BONUS:LOADMULT|TYPE=Size|<n>|PRELEGSGTEQ:4` to each size's load multiplier (F 0.125, D/T/S 0.25, M 0.5, L 1, H 2, G 4, C 8; CRB "Bigger and Smaller Creatures", quadrupeds). Two things were missing: the converter dropped `LEGS:` as metadata, so no record said how many legs a creature has, and the load never added the quadruped multiplier.

## Fix (lead grant 2026-12-17; files)
- `src/rules_core/sheet_rule.rs`: `LEGS_FACT` ("Legs"), a `FactDeclare` name.
- `crates/codex-ingest/src/pcgen_import/sheet_rule/convert.rs`: a PF `LEGS:<n>` declares `Legs = n` on its record (any kind; a later row restates it; a value that is not a whole number declares nothing). New test `token_lowering_tests::a_creature_declares_its_legs`.
- `data/sheet_rules/**`: 1373 files regenerated (948 monster, 292 companion, 67 race, 66 template; `git show --stat <code commit> -- data/sheet_rules | tail -1`). Command: `PCGEN_CORPUS_ROOT=$HOME/workspace/repos/pcgen/data cargo run --locked --release -q -p codex-ingest --bin sheet_rule_convert -- --dump <scratch>` (never `--write`, workflow-instruction §4) -> `records=54244 converted=54244 refused=0 rules=84383 var_tables=7061 dumped=63910`. `diff -rq <scratch> data/sheet_rules`: 1373 files differ plus the untracked `var_names.json` (not copied). A JSON compare of each differing file, with the `Legs` facts and an empty `grants` removed, gives 0 other differences (1381 `Legs` facts added). `_report.json` did not change (the rule count did not move: a fact is not a rule). `data/corpus` is not written by this converter and did not change.
- `src/rules_core/pilot_compute/creature_race.rs` (+ export in `pilot_compute/mod.rs`): `character_legs(input)`, the `Legs` fact of the character's race record, else its monster record (the same lookup `racial_hit_dice` makes). New test `a_four_legged_creatures_load_limits_are_its_quadruped_ones`.
- `src/rules_core/encumbrance.rs`: `quadruped_load_multiplier(size, legs)` (the table above, 0 under four legs or none stated); `compute_encumbrance_sized` takes `legs`; the added multiplier is the larger of a worn Size bonus and the quadruped one (Size bonuses do not stack: `miscinfo.lst` `BONUSSTACKS` does not list Size); with an added multiplier each tier is the exact load times its share, truncated, so a Fine quadruped holds 25 lb at Strength 10 (not 12 x 2 = 24). New test `a_four_legged_creature_carries_its_sizes_quadruped_load`. `compute_encumbrance` passes `None` (unchanged numbers).
- Callers given the character's legs: `src/rules_core/contract.rs` (`to_pilot_receipt`), `src/rules_core/pilot_compute_corpus.rs` (`compute_pilot_with_corpus`, `carried_load`), `apps/desktop/src-tauri/src/character_hub.rs` (`carried_load`, the sheet's load rows). Test call sites given `None`: `src/rules_core/containers.rs` (3), `src/rules_core/damage_total.rs` (1), `crates/codex-ingest/tests/pcg_import_parity.rs` (1).
- `apps/desktop/src-tauri/src/spell_catalog.rs`: a stale pin from another card's data (see the desktop run below), 36 -> 35.
- `tests/fixtures/pcg_characters/differences-sheet.tsv`: the 3 load rows deleted, 3 -> 0 (`awk 'NR>1&&NF' tests/fixtures/pcg_characters/differences-sheet.tsv | wc -l`). `difference-count.txt`: 5 -> 2 (0 sheet + 2 import; `awk 'FNR>1&&NF' tests/fixtures/pcg_characters/differences-sheet.tsv tests/fixtures/pcg_characters/differences-import.tsv | awk 'END{print NR}'`).
- This receipt, the `progress.md` cycle-log line, `docs/retro/events/stc48-found-codex-185.jsonl`.
- No new test file, so no test-inventory row. Version files untouched (D-27).

## Tests (TDD)
The three tests were written before the code. Red recorded: `scripts/run_tests.sh -- cargo test --locked -p codex --lib -- a_four_legged_creatures_load_limits` on test-01 at b5d26e0ac3 plus the uncommitted tree, before the data was regenerated: `0 passed; 1 failed`, `left: None right: Some(4)` (the record stated no legs). The two unit tests were not run red on their own (the code was in the same edit); they pin numbers the base could not give (the base had no `legs` argument).
Green: `rules_core::encumbrance:: rules_core::containers::` on test-01, `29 passed; 0 failed`; `pcgen_import::sheet_rule::convert::` on test-01, `45 passed; 0 failed`; `rules_core::pilot_compute::creature_race::` after the fix below, `7 passed; 0 failed`.

The first picked run failed 1 of 2581 in the codex lib: the new test said a human states no legs; the converted human record (`human_races.lst:6`) states `LEGS:2`. The test was wrong, not the code: it now expects `Some(2)` (retro `rework`).

## affected_tests.py
`python3 scripts/affected_tests.py --base origin/tranche-48` at 32378381a4 printed `1387 changed files; 584 test files picked` (the 1373 data files read by name). Run now: desktop unit set (1 command), codex lib (1), codex bin class_census, codex integration targets (8), codex-ingest bins (5), codex-ingest lib (1), codex-ingest integration targets (1 command, 50 targets), desktop packaged_resources, python and frontend sets. 329 slow tests left to the PR check (desktop main 231, codex lib 48, sheet_rule_convert_gate 21, and 29 more in 10 targets).

Runs (through `scripts/run_tests.sh`, head 32378381a4; `CARGO_TARGET_DIR=$HOME/cargo-target/stc48-found-CODEX-185[-desk]`):
| what | host | result |
|---|---|---|
| codex lib, the picked modules (`rules_core::ability_budget:: ... saved_character::local_store::`) | test-01 | `2580 passed; 1 failed; 51 ignored` (the human test above); after the fix `creature_race::` `7 passed; 0 failed` |
| codex `--bin class_census` and the 8 picked integration targets (`character_records`, `class_features`, `class_level_progression_11_to_20`, `class_level_progression_2_to_10`, `class_levels`, `corpus_catalogs`, `race_rules`, `source_audits`) | test-01 | every `EXIT=0`: 1, 92, 591, 352, 1136, 257, 62, 170, 7 passed, 0 failed |
| codex-ingest bins (`corpus_literal_sweep`, `enrich_companion_raw_tokens`, `enrich_monster_raw_tokens`, `sheet_rule_convert`, `v06_corpus_trap_report`), the picked lib modules, the 50 picked integration targets | test-02 | 7 commands, every `EXIT=0`; 55 `test result: ok` lines, 655 passed, 0 failed |
| desktop bin, the picked modules (`abilities:: ... stub_adapter::`) | local (test-01 and test-02 held) | `1209 passed; 1 failed; 234 ignored` (7953.6 s). The failure is `spell_catalog::tests::every_row_whose_rule_states_components_serves_them`, `left: (2979, 49) right: (2979, 50)`: red on the base too (same command, `--tree` a detached worktree at b5d26e0ac3, test-01: same `left/right`), so not this card's. Cause: since `5f1170c89a` (CODEX-170) Fester (Mass)'s record reads its plain row `apg_spells.lst:111`, which states `COMPS:V, S, M`; one row fewer lacks components. The pin was stale: re-pinned 36 -> 35 with that reason (`apps/desktop/src-tauri/src/spell_catalog.rs`, retro `correction`). Then `spell_catalog::` on test-01: `29 passed; 0 failed`. |
| desktop bin `pcg_import_parity_desktop:: --include-ignored`; desktop `--test packaged_resources` | test-01 | `37 passed; 0 failed` (2305.6 s), GATE_EXIT=0, including `pcg_import_parity_desktop_pf_goldielocks`, `_committed_characters` and `_the_lists_hold_the_committed_number...`; `2 passed; 0 failed; 1 ignored`, PR_EXIT=0 |

The `--include-ignored` desktop gate runs because it reads the changed difference lists: `pcg_import_parity_desktop_pf_goldielocks` (no new difference, no listed difference left unmeasured) and `_the_lists_hold_the_committed_number...`. The slow tier and the whole-workspace runs are left to the PR check (AGENTS.md rule 10). The python and frontend sets the picker printed read no file this card changed by content (they are picked by the data paths); not run.

## Audits (diff `origin/tranche-48...HEAD`)
1. Bundle-tag leaks: no output.
2. No-stub (case-insensitive): no output.
3. Name guard: `name-terms: stdin 10042 lines, 0 hits`, exit 0.
4. PI: `bash scripts/verify.sh --local --only pi-sweep --only declared-pi-audit` gave `passed: 2 pi-sweep declared-pi-audit`, `RESULT: PASS`. The 1373 records gained a fact only.
5. Wired integration (the four checks of `docs/governance/no-stub-mvp-doctrine.md` §Per-cycle audit, base origin/tranche-48): `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
6. Not an E6 card.

## Does not cover
- A template's `LEGS:` (66 template records now carry the fact, among them the PU and B2 `Legs (<n>)` templates and four Wild Shape animal forms) is not read: `character_legs` reads the race and monster records only (a `shortcut:` comment names it). A character held in a legs-changing template keeps its race's legs.
- `PRELEGSGTEQ` as a feat prerequisite (`pre_tokens.rs`, "the number of a creature's legs is not modelled") is unchanged; Sure-Footed and the like still do not read the fact.
- Companion records (292 now carry the fact) do not compute their own load through `character_legs`; only a character's race reaches the load.
- The worn Size bonus is still an `i16` (`load_multiplier`), so a fractional worn bonus (Burdenless 0.5) is truncated as before; not in this card.
- Proven on the great wyrm (Colossal, Strength 42) against PCGen's export, and on hand numbers for Medium, Large and Fine. No PCGen export of a Small, Tiny or Diminutive quadruped was compared.
- Fiery Body's record (`apg_spells.lst:1945`, `:1264`, `:1631`) still does not read its plain row `:112`, so it still serves no components; it was in the without-components list before and is not this card's.
- The printed PDF's load lines were not inspected; the proof is the engine thresholds and the comparison gate.
