# CODEX-198 cycle receipt

Card ID: CODEX-198 (found card, parent CODEX-1). Status: complete.
YouTrack: CODEX-198 State Done (read back after the write); tag `todd-review` and its decision block at the top of the description were set by the lead on 2026-12-19 (found task done in this package) and stand; comments: 2 (start with the red test and the data move, closing).
Found cards: none.
Code commits `481c94bc96` (engine, converter, tests, data) and `ac2b461529` (rules schemas), then this receipt. Base: origin/tranche-48 `726eb3d718`.
Write scope: the lead grant (any code, data or test file the fix needs). No version file changed (D-27).

## Criterion
A `!PC` term of a `CHOOSE:ABILITY` / `ABILITYSELECTION` row ("choose an ability the character does not already hold") converted as "any". Done when an offer from a `!PC` row leaves out an ability the character holds through another grant and still takes its own recorded pick; test first.

## Change
- Converter (`crates/codex-ingest/src/pcgen_import/sheet_rule/pool_option.rs`): `parse_term` maps `!PC` to a new `Term::NotHeld` (before: `Term::Any`); a `!PC[...]` wrapper pushes it too. `Criteria::selects` reads it as no membership constraint (as before). New `Criteria::not_held_only()`: every alternative holds `NotHeld`.
- Converter (`crates/codex-ingest/src/pcgen_import/sheet_rule/convert.rs`, the `CHOOSE:ABILITY` / `ABILITYSELECTION` arm): a not-held-only criterion sets the offer's `requires` to `Not(Holds Offered)`, ANDed with the row's own gates (the same place CODEX-196 puts `Holds Offered` for `PC`). Tags are unchanged (`!PC,QUALIFIED[TYPE=x]` gave `tags: []` before and after).
- Engine (`src/rules_core/sheet_rule.rs`): `offer_option_includes` sets `candidate_held` (what `Holdable::Offered` reads) from a new `held_other_than_through(held, facts, chooser, option)`. The option is held other than through this chooser when it is not recorded under the chooser, or its `HeldRule.via` is a rule other than the chooser, or another of its grant edges holds (a held granting rule, a class level, the race, the deity, another choice's pick). This tells "held before this pick" from "held through this chooser's own `Granter::Choice` edge", which has `via = None`, like a class or race grant. The pick match of the held set's `Granter::Choice` arm (id, slug or label) moved into `choice_names`, read by both. `PC` reads the same function, so a `PC` pick the character recorded but holds by nothing else now reads as not held (stricter, the `PC` meaning).
- Data: `cargo run --locked --quiet --release -p codex-ingest --bin sheet_rule_convert -- --write` (once, on the final converter, `PCGEN_CORPUS_ROOT=$HOME/workspace/repos/pcgen/data`): 16 files moved, one line each (`git diff --stat 726eb3d718 481c94bc96 -- data` -> `16 files changed, 16 insertions(+), 16 deletions(-)`), every one `requires` `Always` -> `{"Not":{"Holds":{"what":"Offered","count":1}}}`. `data/corpus` is not built by this converter and did not change (`git diff --name-only 726eb3d718 HEAD -- data/corpus | wc -l` -> 0).
- Schemas: `RULES_SCHEMA_OUT=$PWD/schemas/rules cargo test -p codex --lib schema_publish_tests` regenerated `schemas/rules/sheet_rule.schema.json` and `var_table.schema.json` (the `Offered` doc line names `!PC`; one line each).
- No new test file, so no inventory row.

## Tests (test first)
- `src/rules_core/sheet_rule.rs` `a_bloodline_choice_leaves_out_a_bloodline_held_elsewhere_and_keeps_its_own_pick` (new, real `data/sheet_rules`): a sorcerer 1 who recorded Arcane under `core_rulebook:class_feature:sorcerer_standard_bloodline_selection` holds it, and the choice still takes it; Abyssal, not held, is offered; with Abyssal held through another grant (the seed) the choice leaves Abyssal out and still takes Arcane. Red before the change: `scripts/run_tests.sh -- cargo test -p codex --lib a_bloodline_choice_leaves_out` -> `panicked at src/rules_core/sheet_rule.rs:4241:9: a bloodline held through another grant is left out`, `test result: FAILED. 0 passed; 1 failed` (result file `20261220T091756Z-410839.json`, rc 101, base `726eb3d718`, tree dirty with the test only). Green after (in the root lib run below).
- `crates/codex-ingest/src/pcgen_import/sheet_rule/convert.rs` `a_not_pc_term_of_an_ability_choice_offers_only_abilities_not_held` (new): `ABILITYSELECTION|Sorcerer Bloodline|!PC,QUALIFIED[TYPE=SorcererBloodlineChoice]` and `ABILITYSELECTION|Kobold Scale Color|!PC` -> `requires: Not(Holds Offered)`. `pool_option.rs` `criteria_read_the_oracle_grammar` gained: `!PC,QUALIFIED[...]` is not-held-only, `PC,TYPE=...` is not. Written before the code; red by not compiling (`not_held_only` did not exist); not run red separately.
- `a_witch_holding_a_minor_hex_may_take_ability_focus_on_it` (CODEX-196's `PC` test) stays green.

## Figures
- Oracle rows: `cd $HOME/workspace/repos/pcgen/data/pathfinder && grep -rnoE "CHOOSE:(NUMCHOICES=[^|]*\|)?ABILITY(SELECTION)?\|[^<TAB>]*" --include=*.lst . | grep -E '!PC' | awk '{n++} END{print n}'` -> `17` (<TAB> a literal tab).
- Converted offers that now leave out held abilities: `grep -rl '"Not":{"Holds":{"what":"Offered"' data/sheet_rules | wc -l` -> `16`. Each of the 17 rows' cite checked against those files (`grep -rl "/<file>:<line>\"" data/sheet_rules | xargs -r grep -l '"Not":{"Holds":{"what":"Offered"' | wc -l`): 16 rows -> 1 file each; `kog_feats.lst:18` -> 0, and no converted record cites that file at all (`grep -rl kog_feats data/sheet_rules --include=*.json | grep -v _defects | wc -l` -> 0). 16 + 1 = 17.
- `PC` offers unchanged: `grep -rl '"Holds":{"what":"Offered"' data/sheet_rules | wc -l` -> `38` = 22 (`PC`, CODEX-196) + 16 (`!PC`).

## Commands run (AGENTS.md rule 10: only the tests that read the change)
Picker: `python3 scripts/affected_tests.py --base origin/tranche-48` (on the uncommitted change, which became `481c94bc96`) -> `19 changed files; 136 test files picked`, exit 0 (no FULL file). Left to the PR check: the slow tier (220 tests), including every `codex-ingest --test` and `codex --test` integration target the picker named beyond the three filters run here, and `desktop --test packaged_resources`.
Both guests refused ssh (`connect to host 10.0.0.8 port 2222/2223: Connection refused`); every run is local. Heads from `run_tests.sh`'s result files (`for f in ~/.local/state/codex-run-tests/results/20261220T*.json; do jq -r '[.sha[0:10], .exit, .dirty]|@tsv' $f; done`):
- `cargo test -p codex --lib -- <the picker's 63 module filters>` at `481c94bc96`, clean -> `1163 passed; 1 failed; 48 ignored`. The one failure: `schema_publish_tests::published_schemas_match_the_serde_types` (the doc line above); fixed by `ac2b461529`. Both new and the CODEX-196 engine tests `ok` in that run.
- `bash scripts/verify.sh --local --only rules-schema-check` at `ac2b461529` -> `PASS rules-schema-check (3 schemas regenerate byte-equal; 3 schema tests pass)`. `ac2b461529` changes only the two schema JSON files (`git diff --stat 481c94bc96 ac2b461529`), so the rest of the root lib run stands.
- `cargo test -p codex --bin class_census` -> `ok. 1 passed`.
- `cargo test -p codex --test class_levels -- <6 filters>` -> `ok. 40 passed; 3 ignored`; `--test corpus_catalogs -- sheet_rule_book_collision_census::` -> `ok. 1 passed`; `--test source_audits -- rendered_prose_has_no_ingest_vocabulary::` -> `ok. 1 passed`.
- `cargo test -p codex-ingest --lib -- a_not_pc_term_of_an_ability_choice a_pc_term_of_an_ability_choice criteria_read_the_oracle_grammar` -> `ok. 3 passed`.
- `cargo test -p codex-ingest --lib -- <the picker's 18 module filters>` at `481c94bc96`, clean -> `ok. 220 passed; 0 failed; 1 ignored` (6512 s).
- `cargo test -p codex-ingest --bin sheet_rule_convert` -> `ok. 3 passed`.
- `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- <the picker's 21 module filters>` at `481c94bc96`, clean (own `CARGO_TARGET_DIR=$HOME/cargo-target/stc48-found-CODEX-198-desktop`) -> `ok. 850 passed; 0 failed; 127 ignored` (6638 s). `sf_choices::` and `sf_creation::` call `offer_option_includes`.
- The ingest and desktop runs read no file `ac2b461529` changed (two schema JSON files), so they stand for HEAD.
- Not run here: `codex-ingest --bin corpus_literal_sweep` / `--bin v06_corpus_trap_report` (they read oracle rows, not offers), the `codex-ingest --test` targets and `desktop --test packaged_resources` (slow tier), `structural_diff_test.py` and the two frontend tests (they read sheet-rule JSON by file name only). The PR check runs them.

## Audits (`workflow-instruction.md §6`, on `git diff origin/tranche-48...`)
1. Bundle-tag leaks: nothing printed.
2. No-stub tokens (case-insensitive): nothing printed.
3. `python3 scripts/name_term_guard.py --scan-stdin` -> `name-terms: stdin 346 lines, 0 hits`, exit 0.
4. PI: `bash scripts/verify.sh --local --only pi-sweep --only declared-pi-audit` -> `PASS pi-sweep (17 hits over src/rules_core/rules_catalog (1) + data/rules_tables (16), 16 baseline rows, 0 package stamps disagree)`, `PASS declared-pi-audit (clean)`, `RESULT: PASS` (a first try under `timeout 900` was killed by the timeout, exit 143, before it printed a result). No new record; the 16 moved files change only `offers.from.Rules.requires`.
5. Wired integration, the four checks of `docs/governance/no-stub-mvp-doctrine.md` §"Per-cycle audit": `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.

## Does not cover (AGENTS.md rule 7)
- "Held through another grant" reads each other grant edge by its granter only, not by its `when`: an option held through a gated grant whose gate fails, and also picked, would read as held elsewhere (`shortcut:` comment in `held_other_than_through`). A class edge reads `facts.class_levels`, not the held set's class lines.
- A pick recorded under the chooser that is also a seed rule (taken directly) reads as the chooser's own pick: the seed carries no edge to tell it apart.
- The test covers the sorcerer bloodline choice on real data. The other 15 moved offers share the shape (one `Not(Holds Offered)` each) but are not each exercised.
- `!PC,QUALIFIED[TYPE=x]` offers keep `tags: []`; their membership comes from the options' `Granter::Choice` edges and pools, not from tags (unchanged here).
- Pickers that list members by `offer_selects` alone do not read `requires` (true for every offer requirement before this card too).
- No screen test run (no UI file changed).
