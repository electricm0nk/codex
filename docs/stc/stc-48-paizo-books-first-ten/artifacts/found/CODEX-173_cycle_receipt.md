# CODEX-173 cycle receipt

Card ID: CODEX-173 (found in E2.1, CODEX-28, report `artifacts/epic_2/E2.1-independent-check.md` §"Finding 1"). Status: complete (label part; the id and file name part moved to CODEX-194 by a decision made without the operator, tag `todd-review`, block at the top of the card).
YouTrack: CODEX-173 State Done (read back by REST after the write); comments: 3 (start, decision, closing). Tag `todd-review`.
Found cards: CODEX-194 (Task, subtask of CODEX-1, on sprint 233-3, relates to CODEX-173): neutral id and file name for the 1,228 rules whose name is Product Identity; needs a saved-id alias.
Code commit: 3858dbc6f8 on `stc48/found-CODEX-173` (rebased onto origin/tranche-48 at landing; find it with `git log --grep 'found CODEX-173'`). Base: origin/tranche-48 `4d46ae8935`.
Write scope (lead grant 2026-12-17): `crates/codex-ingest/src/pcgen_import/sheet_rule/convert.rs` (fix and tests), 59 files under `data/sheet_rules/` (regenerated, listed by `git show --stat <commit>`), this receipt, `progress.md` (cycle log line, DISCOVERED line), `docs/retro/events/stc48-found-codex-173.jsonl`. No corpus change (the corpus generators already write the neutral name; this change is in the converter only), so `data/corpus` was not regenerated. No version file change (D-27).

## Criterion
"Shipped sheet rules strip Product Identity (NAMEISPI:YES) names from id, label and file name (36 in three books)."

## Root cause
The converter's label was `record.name`. That name comes from the corpus record's `data.name`, else from the work-inventory unit's `name`, which is the PCGen name (`crates/codex-ingest/src/pcgen_import/sheet_rule/mod.rs`, `record_from_json` and the no-corpus fallback in `load_population`). The 1,147 rules whose corpus record writes the neutral `data.name` were already neutral. The 56 that leaked are rules whose corpus record has the neutral `key` but no `data.name` (the Haunted Heroes Handbook spells), or that have no corpus record at all (languages, traits, templates, abilities of the new books: the inventory unit converts from its own row), or whose name is declared by a `.MOD` row (`Legendsbane.MOD ... NAMEISPI:YES`, `ma_equip.lst:151`). The converter already recorded `name` in `provenance.pi.declared` for every one of them; nothing read it for the label.

## Change
- `convert_record` (`convert.rs`): when the name is declared product identity (a `NAMEISPI:YES` on any row of the object, which is what `provenance.pi.declared` holds, or `pi_field` naming `name` in the corpus), the label is `neutral_label(record)`: the corpus's neutral name or key, else `codex_neutral_name::neutral_name(kind, book, source file, line)`, the same string the corpus generators write. `OUTPUTNAME` no longer applies to such a record.
- Data: `cargo run -q --locked --release -p codex-ingest --bin sheet_rule_convert -- --write` (5 min 43 s, every kind `refused=0`) changed 59 files: advanced_class_origins 14, blood_of_the_beast 19, haunted_heroes_handbook 3, adventurers_guide 4, inner_sea_world_guide 5, inner_sea_magic 5, inner_sea_intrigue 4, inner_sea_faiths 1, bestiary_4 1, mythic_adventures 2, pathfinder_unchained 1 (`git show --stat 3858dbc6f8 -- data | awk -F/ '/sheet_rules/{print $3}' | sort | uniq -c`). One line each: the label. No `_tokens.json`, `_report.json` or other file moved, so no pin moved.

## The 20 older rules
Fixed by the same change (one mechanism): the scan over the six older books prints 0 (below). The other 3 changed files (mythic_adventures 2, pathfinder_unchained 1) are rules whose name a `.MOD` row declares, or whose label was `[redacted PI]` (`pathfinder_unchained:skill:lore_sarenrae`); now the neutral name.

## Why `pi-sweep` did not see these
`pi-sweep` (`scripts/verify.sh` stage, bin `pi_sweep_rules_tables`) reads only `src/rules_core/rules_catalog` and `data/rules_tables` (its stage title: "Product-Identity blacklist over src/rules_core/rules_catalog + data/rules_tables"); `declared-pi-audit` reads the corpus (`data/corpus`), which was neutral. Neither stage reads `data/sheet_rules`. The control added here is the converter test (below): the label is decided in the one function that writes it, from the same `NAMEISPI` the converter already reads, so a new book cannot ship a declared name in a label.

## Tests (TDD)
New module `pcgen_import::sheet_rule::convert::declared_pi_name_label_tests` (3 tests, in an existing file, so no test-inventory row):
- `a_name_declared_product_identity_on_the_own_row_labels_the_rule_by_its_neutral_name` (no corpus record; corpus with neutral key and no name; corpus `pi_field` only; `OUTPUTNAME` present),
- `a_mod_row_declaring_the_name_product_identity_renames_the_record`,
- `a_name_not_declared_product_identity_keeps_its_name`.
- Red: the fix switched off (`if false && name_is_pi`), `scripts/run_tests.sh -- cargo test -p codex-ingest --lib declared_pi_name_label_tests` (local) -> `1 passed; 2 failed`, `left: "Source Name"`, `right: "Codex-Named Unit (spell_haunted_heroes_handbook_hhh_spells_lst_11)"`.
- Green: same command with the fix -> `3 passed; 0 failed`.

## Acceptance
| line | command | output |
|---|---|---|
| converter test | above | 3 passed |
| scan, ten books | `python3 docs/stc/stc-48-paizo-books-first-ten/artifacts/epic_2/E2.1-recount.py pilabels` | `label keeps the name 0` on all 10 lines (advanced_class_origins 30 rules, haunted_heroes_handbook 3, blood_of_the_beast 19; before 14, 3, 19) |
| scan, six older books | `python3 .../E2.1-recount.py pilabels adventurers_guide bestiary_4 inner_sea_faiths inner_sea_intrigue inner_sea_magic inner_sea_world_guide` | `label keeps the name 0` on all 6 lines (225, 146, 93, 23, 83, 324 rules) |
| all books, principals and `#` siblings | a JSON read of every `data/sheet_rules/**/*.json`: rules with `name` in `provenance.pi.declared` whose label holds the name field of their first closure row (script in the scratchpad, `scan.py`; the same predicate as `pilabels`, all rules) | after: principal 0 of 1,228, sibling 0 of 525; before (`git archive origin/tranche-48 data/sheet_rules`): principal 56 of 1,228 |
| gates | `bash scripts/verify.sh --local --only pi-sweep --only declared-pi-audit --only sheet-rules-check` | `passed: 3`, `RESULT: PASS`; sheet-rules-check `records=54241 converted=54241 refused=0 rules=84380 var_tables=7061 verdict=PASS` |
| Starfinder package unchanged by the shared converter | `cargo run -q --locked --release -p codex-ingest --bin sheet_rule_convert -- --system starfinder-1e --check` | exit 0, `records=8582 converted=8582 refused=0 rules=11506 var_tables=239 verdict=PASS` |
| id and file name | `find data/sheet_rules -name '*codex_named*' \| wc -l` | 0: not done here, CODEX-194 (decision below) |

23 principal rules with `name` declared PI keep a label that is not the neutral name: the `temp_bonus_*` abilities of inner_sea_gods and inner_sea_faiths (`Magic Weapon`, `Sanctuary`). They are multi-line records whose principal takes its first line's words, a spell name, not the record's name; the name scan prints 0 for them.

## Decision without the operator (tag `todd-review`)
The id and file name of a rule are its work-inventory unit id (`docs/work-inventory.json`, `docs/work-inventory.pathfinder-1e-added.json`). They hold the PCGen name in slug form for all 1,228 principal rules whose name is PI, not only the 36 (the 1,147 with a neutral label too). They are joined on by the inventory and corpus join, the doneness gates, `data/token_mapping/mapping-table.v1.json` (27 of the ids), `tests/fixtures/abilities/choice-sites.json` (21), `data/supersession-register.json` (5), about 10 code and test lines, and saved characters (picks by id: `core_rulebook:deity:asmodeus`, `adventurers_guide:class:hellknight`). Command: `grep -rIoFf <ids> src apps/desktop/src-tauri/src apps/desktop/src tests crates data --exclude-dir=sheet_rules --exclude-dir=corpus | awk -F: '{print $1}' | sort | uniq -c`. A rename needs an old-to-new id alias that saved characters load through; that is CODEX-194, on the board. Options not taken: rename all 1,228 here; rename only the 36 of the three new books (three id styles side by side).

## affected_tests.py
`python3 scripts/affected_tests.py --base origin/tranche-48` -> `60 changed files; 75 test files picked`; 199 slow tests left to the PR check; convert.rs by rule 2 (module `pcgen_import::sheet_rule::convert`), each data file by rule 3 ("named by 59 tests, 0 stages"). Run now (local; test-01 and test-02 refused the connection, `run_tests.sh: running here (test-01 down, test-02 down)`), `CARGO_TARGET_DIR=$HOME/cargo-target/stc48-found-CODEX-173`, at the commit's tree:
| command | result |
|---|---|
| `scripts/run_tests.sh -- cargo test -p codex-ingest --lib -- pcgen_import::sheet_rule::` | 155 passed, 0 failed, 1 ignored |
| `scripts/run_tests.sh -- cargo test -p codex-ingest --bin sheet_rule_convert` | 3 passed |
| `scripts/run_tests.sh -- cargo test -p codex --lib -- rules_core::sheet_rule:: rules_core::sheet_rule_package:: rules_core::sheet_rule_catalog:: rules_core::display_name:: rules_core::trait_pool::` | 102 passed, 0 failed, 2 ignored |
| `python3 -m unittest docs/stc/stc-36-consolidation/artifacts/epic-f/scripts/structural_diff_test.py scripts/tests/test_class_spell_census.py scripts/tests/test_declared_pi_shipping_defect2_regen.py` | 60 tests OK (1 skipped) |
Not run here, left to the PR check: the rest of the picker's list (the desktop unit sets, the other `codex --lib` modules, the integration targets, the two frontend tests: `apps/desktop/node_modules` is not installed in this tree). Why that is enough: the data change is one label in each of 59 files; no test names any of the 59 ids (`grep -rIlFf <59 ids> src apps tests crates scripts data --exclude-dir=sheet_rules --exclude-dir=corpus` -> nothing), and of the 59 old labels only `Skald`, `Varisian`, `Hallit`, `Witherfang`, `Legendsbane` appear quoted in code or tests, each as another record's name (the Skald class, an imported character's language strings, a market price key), not as these rules.

## Audits (§6, card diff against origin/tranche-48)
1. Bundle-tag leaks: 0 lines.
2. No-stub: 0 lines (two comment words changed from "placeholder" to "neutral key" after the first run).
3. Name guard: `name-terms: stdin 526 lines, 0 hits`, exit 0.
4. PI: `pi-sweep` PASS, `declared-pi-audit` PASS (above).
5. Wired integration, the four checks: `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.

## Does not cover (AGENTS.md rule 7)
- The id and file name (CODEX-194).
- Words of other rules that name a PI record in their prose or in a grant's text (a `#` sibling label is covered; prose segments are not scanned).
- What the player sees in the app was not run; the check stops at the shipped files.
- The scan's predicate is the name field of the rule's first closure row; a PI name that appears only in a `KEY:` and not in the name field is not tested by it.

## Retro events
`docs/retro/events/stc48-found-codex-173.jsonl`: one `deferral` (id and file name to CODEX-194), one `note --tag youtrack`.
