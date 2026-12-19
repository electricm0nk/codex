# CODEX-195 cycle receipt

Card ID: CODEX-195 (found by CODEX-176, receipt `artifacts/found/CODEX-176_cycle_receipt.md` §"Does not cover"). Status: complete.
YouTrack: CODEX-195 State Done (read back by REST after the write); comments: 4 (the todd-review decision written by CODEX-176, start, progress, closing; read back at close). Tag `todd-review` kept (decision block at the top of the description, written by CODEX-176; not changed).
Found cards: none.
Code commits: `found CODEX-195: a row folded into a record under another category ...` (code, test, data) and `found CODEX-195: the package test counts a minor hex by its pool ...` (test predicate) on `stc48/found-CODEX-195`, rebased onto origin/tranche-48 at landing (`git log --grep 'found CODEX-195'`). Base: origin/tranche-48 `9490338082`.
Write scope (lead grant 2026-12-17): `crates/codex-ingest/src/pcgen_import/sheet_rule/pool_option.rs` (`scan_folded_rows`, field `folded_into`), `crates/codex-ingest/src/pcgen_import/sheet_rule/prereq.rs` (`names_own_row` back to its pre-CODEX-176 shape), `crates/codex-ingest/tests/sheet_rule_convert_gate.rs` (one new test, one changed), 69 files under `data/sheet_rules/` (`_report.json`, 34 hex rule files, 34 new `pool_option/ability_focus_witch_hex_*.json`; `git show --stat <commit> -- data`), this receipt, `progress.md` (cycle log line), `docs/retro/events/stc48-found-codex-195.jsonl`. No corpus change (the converter reads `data/corpus`, it does not write it), so `data/corpus` was not regenerated. No version file change (D-27).

## Criterion
YouTrack description: "Done when: the Ability Focus feat's choice offers each of the 34 hexes (converter: a duplicate-identity row of another category becomes an option rule in its own pool, granted by the held record), test first."

## Root cause
A minor witch hex declares its key twice in one file: `heog_abilities_class.lst:449` `Combat Hypnosis KEY:Witch Hex ~ Combat Hypnosis CATEGORY:Special Ability`, and `:463` `Witch Hex ~ Combat Hypnosis CATEGORY:Ability Focus TYPE:Ability Focus`. The inventory folds the second row into the hex record (`duplicate_identity`), so no rule of pool `ability_focus` stood for it. The feat (`ce_feats.lst:9`, `CHOOSE:ABILITY|Ability Focus|PC,TYPE=Ability Focus`) has no `ABILITY:Ability Focus|...|%LIST`, so it is not a pick chooser and the existing pick-row scan (`pool_option::scan`) never declared the row. The engine's `offer_selects` (`src/rules_core/sheet_rule.rs:2972`) offers a rule when its `pool` equals the offer's pool, so the choice had nothing to offer for the 34 minor hexes. CODEX-176 had made the hex's grant `Ability Focus|AUTOMATIC|<key>` resolve to the hex itself (a self edge), which fixed the reference, not the choice.

## Change
- `pool_option.rs` `scan_folded_rows` (called at the end of `scan`): for each record whose own row is a plain row of an ability file (not `_pfs/`), each `ABILITY:<C>|<nature>|<target>` of its closure whose target is the record's own key and whose `<C>` is another category (not `Internal`) is looked up in the same file (`keyed_index`). A plain row there that no unit owns and no unit answers is declared as a pool option of `slug(<C>)` (`<book>:pool_option:<pool>_<name slug>`, the existing id rule), with `folded_into: Some(<record>)` and no chooser. Its pairs are registered like every option's (`mod.rs` `build_index`), so the record's grant resolves to the option, and the edge `granted_by: Rule(<record>)` comes from that grant. `convert_options` does not name such an option `no converted chooser offers it`.
- `prereq.rs` `names_own_row`: the cross-category branch CODEX-176 added is removed. The index now answers those pairs first (`resolve_holdable_rule_with_option` looks the index up before `names_own_row`), so the branch had no case left. The dump confirms it: the unresolved register did not move (below).

## Data
`cargo run --locked --release -q -p codex-ingest --bin sheet_rule_convert -- --dump $HOME/cargo-target/stc48-found-CODEX-195-dump/sr` -> `records=54241 converted=54241 refused=0 rules=84414 var_tables=7061 dumped=63941` (147.4 s). `diff -rq data/sheet_rules <dump>` -> 70 lines: 35 files differ (`_report.json`, 34 hex rule files), 34 files only in the dump (the new options), and `var_names.json` only in the dump (`cmp` equal to `scripts/oracle_harness/var_names.json`, not copied). Each was copied; `diff -rq` afterwards prints only the `var_names.json` line. `_defects/`, `_tokens.json` and `GENERATED` did not move.

| figure | command | before (origin/tranche-48 `9490338082`) | after (HEAD) |
|---|---|---|---|
| rules written | `python3 -c "import json;print(json.load(open('data/sheet_rules/_report.json'))['rules_written'])"` (and the dump line) | 84380 | 84414 (+34) |
| principal rules of pool `ability_focus` (what the feat's choice can offer) | `git archive <ref> data/sheet_rules \| python3` over every `<book>/<kind>/<id>.json`, count rules with `pool == "ability_focus"` and no `#` in the id | 60 | 94 |
| of those, minor-hex options | same script, ids containing `:pool_option:ability_focus_witch_hex_` | 0 | 34 |
| minor hexes the feat's choice offers | the new test (below), `offer_selects` over the package | 0 | 34 (advanced_class_guide 5, advanced_players_guide 14, heroes_of_golarion 4, ultimate_magic 11; `diff -rq` "Only in" lines by book) |
| self edges on the 34 hexes | the new test, four heroes_of_golarion hexes asserted; `git show --stat` shows all 34 hex files changed by 1 line | 34 | 0 |
| unresolved references | `python3 -c "import json;print(len(json.load(open('data/sheet_rules/_defects/unresolved-references.json'))))"` | unchanged (`_defects/` not in `diff -rq`) | unchanged |
| `Ability Focus\|Witch Hex` lines left in the register | `grep -c 'Ability Focus\|Witch' data/sheet_rules/_defects/unresolved-references.json` | 1 | 1 (bestiary_2, see "Does not cover") |

The new option has the shape of a major hex's own `Ability Focus` record (`advanced_players_guide:class_feature:witch_hex_agony`): `label` `Witch Hex ~ Swine`, `pool` `ability_focus`, `tags` `["Ability Focus"]`, `granted_by` `Rule(heroes_of_golarion:class_feature:witch_hex_swine)`, `closure_rows` `heog_abilities_class.lst:466`.

## Tests (TDD)
- New: `a_folded_ability_focus_row_of_a_minor_hex_is_offered_by_the_ability_focus_feat` (`crates/codex-ingest/tests/sheet_rule_convert_gate.rs`, not slow; reads the package on disk). It reads `bestiary:feat:ability_focus`'s offer, takes every rule `offer_selects` picks, keeps those granted by a `:class_feature:witch_hex_` record outside the pool, and asserts 34 such hexes, that each such option is a `pool_option:ability_focus_witch_hex_*` rule, and that four named hexes have no edge to themselves.
  - Red, on the unchanged package: `CARGO_TARGET_DIR=$HOME/cargo-target/stc48-found-CODEX-195 scripts/run_tests.sh -- cargo test --locked -p codex-ingest --test sheet_rule_convert_gate a_folded_ability_focus` -> `0 passed; 1 failed`, `left: 0 right: 34`.
  - First green attempt: `left: 33` — the test predicate (hex pool `special_ability`) missed `ultimate_magic:class_feature:witch_hex_hair`, whose pool is `natural_attack`; the data was right. Predicate changed to "pool is not `ability_focus`" (retro `rework`). Then green: `33 passed; 0 failed; 22 ignored` for the whole binary (below).
- Changed: `a_key_declared_twice_or_patched_by_a_mod_row_resolves_to_the_held_record` (slow, `#[ignore]`, already in `scripts/slow-tier.tsv`): the hex's grant now lands on `heroes_of_golarion:pool_option:ability_focus_witch_hex_<hex>` and not on the hex itself. Green: `... --test sheet_rule_convert_gate a_key_declared_twice -- --ignored` -> `1 passed` (run twice: after the code change, and after the data commit). It was not run red on its own against the old code.
- Test inventory: no new test file. `python3 scripts/test_inventory.py check` -> `ok: 1444 units = 1444 inventory rows`. Slow tier: no new slow test.

## Picker and tests run
`python3 scripts/affected_tests.py --base origin/tranche-48` (before the receipt) -> `72 changed files; 74 test files picked`, exit 0. Rules: `pool_option.rs`, `prereq.rs` rule 2 (lib codex-ingest, modules `pcgen_import::sheet_rule::pool_option`, `::prereq`); the gate test rule 1; each data file rule 3 (named by 59-62 tests, 0 stages). Its "left to the PR check" list: 200 slow tests (desktop bin 115, codex lib 41, `sheet_rule_convert_gate` 22, others). Run here, through the door, local (guests not reached; no exit 75 seen):
- `scripts/run_tests.sh -- bash -c 'cargo test --locked -p codex-ingest --lib -- pcgen_import::sheet_rule && cargo test --locked -p codex-ingest --bin sheet_rule_convert && cargo test --locked -p codex-ingest --test sheet_rule_convert_gate --test sheet_rule_link_repair --test granted_by_rules_exist --test feat_prerequisite_enforcement --test ability_pool_picks --test racial_trait_prose_from_converted_package --test sheet_rule_gated_fact_grants --test sf_core_proof && ...'` -> lib `155 passed; 1 ignored`; bin `3 passed`; ability_pool_picks `0 passed, 2 ignored`; feat_prerequisite_enforcement `9 passed, 3 ignored`; granted_by_rules_exist `2 passed`; racial_trait_prose_from_converted_package `4 passed`; sf_core_proof `12 passed`; sheet_rule_convert_gate `32 passed; 1 failed` (the predicate above), so the chain stopped.
- After the predicate fix: `scripts/run_tests.sh -- bash -c 'cargo test --locked -p codex-ingest --test sheet_rule_convert_gate --test sheet_rule_gated_fact_grants --test sheet_rule_link_repair && cargo test --locked -p codex-ingest --test sheet_rule_convert_gate a_key_declared_twice -- --ignored && cargo test --locked -p codex --lib -- rules_core::sheet_rule:: rules_core::sheet_rule_catalog:: rules_core::sheet_rule_package:: rules_core::ability_budget:: rules_core::feat_budget::'` -> exit 0: sheet_rule_convert_gate `33 passed; 22 ignored`; sheet_rule_gated_fact_grants `0 passed, 2 ignored`; sheet_rule_link_repair `0 passed, 4 ignored`; the slow hex test `1 passed`; codex lib `125 passed; 30 ignored`.
- Not run here, left to the PR check: the desktop bin and the other `codex` lib modules the picker named, the other integration targets it listed, the python and frontend tests it listed, and the slow tier (AGENTS.md rule 10).

## Acceptance
| line | command | output |
|---|---|---|
| test first, the feat offers each of the 34 | the new test, above | red `0` of 34, green 34 of 34 |
| converter: folded row -> option rule in its own pool, granted by the held record | the Data table and the option file shown | 34 options, `pool` `ability_focus`, `granted_by` the hex |
| gates | `CARGO_TARGET_DIR=$HOME/cargo-target/stc48-found-CODEX-195 scripts/verify.sh --local --only sheet-rules-check --only sf-sheet-rules-check --only corpus-trap-audit --only pi-sweep --only declared-pi-audit` | sheet-rules-check `records=54241 converted=54241 refused=0 rules=84414 var_tables=7061 verdict=PASS (543.8s)`; sf-sheet-rules-check `rules=11506 ... verdict=PASS` (the new scan runs for both systems; the SF package did not move); corpus-trap-audit `traps=407 — all defect kinds at their registered counts`; pi-sweep PASS; declared-pi-audit `(clean)`; summary `passed:  5`, `RESULT: PASS` |

## Audits (§6; run on this card's diff, `origin/tranche-48...HEAD`)
1. Bundle-tag leaks: `git diff origin/tranche-48... -- . ':!docs/stc' | grep -nE '^\+.*\b(sd[0-9]+_|SD[0-9]+_|Sd[0-9]+|t_[0-9a-f]{8,})\b'` -> nothing.
2. No-stub: `git diff origin/tranche-48... -- crates src apps scripts | grep -niE '^\+.*\b(STUB|MOCK|placeholder|not yet implemented|todo|fixme|hack)\b'` -> nothing.
3. Name guard: `git diff origin/tranche-48... | python3 scripts/name_term_guard.py --scan-stdin` -> `name-terms: stdin 702 lines, 0 hits`, exit 0.
4. PI: the verify line above. The 34 new records carry a key the book's own rule rows already ship (`Witch Hex ~ <hex>`, the label of the 32 major/grand hex rules of the same pool).
5. Wired integration, the four checks of `docs/governance/no-stub-mvp-doctrine.md` with base `origin/tranche-48`: `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
6. Not an E6 card.

## Build scope with SHA
Code state tested: commit `7c7d3843f4` (code and data, pre-rebase) plus `0ddbbdc6e8` (test predicate only). Target dir `$HOME/cargo-target/stc48-found-CODEX-195` and the dump dir, deleted at the end. No slow tier, no full set, no release check (AGENTS.md rule 10).

## Does not cover (AGENTS.md rule 7)
- **What the player sees** was not run: no app, no catalog call, no held-set build of a witch who takes Ability Focus. The proof is the package plus the engine's own `offer_selects`; the feat's `PC` criterion (only abilities the character holds) is read by the engine's `requires`/hold step, which this card did not test for these options.
- **`bestiary_2`'s witch hex reference** (1 `Ability Focus|Witch Hex ~ ...` line) stays unresolved: its hex and its `Ability Focus` row are not in one file, so the folded-row rule does not apply. Not traced (the card names 34).
- **Other categories.** The rule is general (any category but `Internal`), and on the pinned tree it declared exactly the 34 (the dump diff); a future book with the same shape in another category would get an option the same way. Folded rows that the record does not grant are not declared.
