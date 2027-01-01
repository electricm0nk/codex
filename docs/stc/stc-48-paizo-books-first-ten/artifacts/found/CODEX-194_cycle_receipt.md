# CODEX-194 cycle receipt

Card ID: CODEX-194 (found card). Status: complete.
YouTrack: CODEX-194 State Done (read back by REST after the write); tag `todd-review` with the decision block at the top of the description; comments: 5 (start, data written, found card CODEX-197, decision, closing).
Found cards: CODEX-197 (the same rename for the Starfinder rules; the Starfinder saved-pick readers must read the renamed table first).
Code commits on `stc48/found-CODEX-194` (rebased onto origin/tranche-48 at landing; `git log --grep 'found CODEX-194'`): 1a37574b0d (converter, runtime alias, regenerated data), 2514d2c5ba (load migration of class ids, class constants and pins), 0b94b8f275 (converter gate), then this receipt. Base: origin/tranche-48 `1b6407c7f0`.
Write scope: the lead grant (any code, data or test file the fix needs). No version file changed (D-27).
Server note: the run was interrupted by a server reboot and resumed from the pushed branch and the worktree; nothing was lost (`git log origin/stc48/found-CODEX-194`).

## Criterion
Give the shipped sheet rules whose name is product identity a neutral id and file name, with an old-id to new-id alias that saved characters load through.

## Change
- Converter (`crates/codex-ingest/src/pcgen_import/sheet_rule/mod.rs`, `ctx.rs`, `convert.rs`): `rename_declared_pi_names` groups records by (kind, old slug). When any member's name is declared product identity (corpus `pi_fields` holds `name`, or `NAMEISPI:YES` on a row of its closure), every member takes the slug of the neutral name of one member (the Core Rulebook one, else the lowest id). Printings keep one shared slug, so reprint folding and `find` keep working. A clash leaves the group as it was. The run writes `data/sheet_rules/_id_aliases.json`: FNV-1a 64 hash of `kind:old_slug` -> new slug, so the package ships no old name. Pathfinder only (`shortcut:` comment in code; Starfinder is CODEX-197). The inventory join keeps the old unit id (`renamed_from`).
- Runtime (`src/rules_core/sheet_rule.rs`, `sheet_rule_package.rs`, `corpus_loader.rs`): the loader installs the renamed table. `rule`, `find`, `find_all` read an old id or slug as the new one. `current_slug`, `current_rule_id`, `current_class_id` map a saved id. `CharacterFacts` and `HeldSeed` map saved class ids, picks and selections.
- Saved characters (`src/saved_character/local_store.rs`): `SavedCharacterStore::load` rewrites an old save's `class_levels[].class_id` and `spells_selected[].source_class_id` to the new class id (`renamed_classes_to_current`), so code that compares the class id string still matches.
- Class ids in code move to the new ids (19 renamed classes): `class_shared_core.rs` constants, `prestige_class_features.rs`, `class_census.rs`, `damage_total.rs`, `rules_catalog/class_spell_levels.rs` (the static list table is keyed by the new id at build), `generic_class_chassis.rs`, `multiclass_fold.rs`, `class_chassis_sheet_rules.rs`, `prestige_class_entry_gate.rs`, desktop `character_ledger.rs`, `class_spell_levels.rs`.
- Pins moved with their command: `conditional_notes.rs`, `tests/fixtures/abilities/choice-sites.json`, `sheet_rule_convert_gate.rs`, `rulesAndFeaturesSection.test.ts` (ids mapped old -> new); `tests/corpus_catalogs/sheet_rule_book_collision_census.rs` (2 reviewed slugs renamed); `tests/fixtures/desktop_wire/class-roster-wire.json` and `level-up-fighter6-wire.json` (`CODEX_WRITE_F4C_WIRE=1 scripts/run_tests.sh -- cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --bin codex-desktop -- character_hub::tests::list_class_roster_wire_carries_hit_die_and_skill_ranks_for_every_census_class`: entries re-sorted by the new ids); desktop `class_catalog_generic.rs` 113 -> 114 (the two Cyphermage printings now share a neutral slug, and only one book declares the name, so one prints the name and one the neutral name); `class_feature_feat_bridge.rs` compares the display name the producer writes; `character_ledger.rs` order of the three silent classes.
- Converter gate (`crates/codex-ingest/tests/sheet_rule_convert_gate.rs`): each inventory unit is read under its new id. The description gate now finds the corpus row of a renamed record (the file stem is the corpus stem). 86 records whose name is product identity print no description (their words name it). They were never compared before, because the old file stem had no corpus row. The gate counts them and pins 86.
- Data: `cargo run -q --locked --release -p codex-ingest --bin sheet_rule_convert -- --write` once (5 min 4 s wall): records=54241 converted=54241 refused=0 rules=84414 var_tables=7061. `git diff --no-renames --name-status origin/tranche-48 HEAD -- data/sheet_rules | awk '{c[$1]++} END{for(k in c) print k, c[k]}'` -> A 1604, D 1603, M 1386 (1603 renamed files plus `_id_aliases.json`; M is the records that name a renamed id). `data/corpus` did not change: its files already carry the neutral stems.
- No new test file, so no inventory row (`python3 scripts/test_inventory.py check` -> `ok: 1444 units = 1444 inventory rows`).

## Decisions taken without the operator (tag `todd-review`, block at the top of the card)
1. Sheets print the neutral name of a renamed record (the title-cased new slug). Before, they printed the title-cased old slug, which is the withheld name.
2. `docs/work-inventory.json` keeps its old ids (the oracle-side identity, read by many scripts). The converter and the gate join through the alias.
3. The alias ships hashed, never the old words.
4. All printings of an object share one new slug.
5. Starfinder is moved to CODEX-197.

## Figures
- PI-named rules without a neutral id or file name: 0 of 1228. Command:
  `python3 -c "import json,glob,os;n=b=0
for f in glob.glob('data/sheet_rules/**/*.json',recursive=True):
  if '/_' in f: continue
  d=json.load(open(f))
  if not isinstance(d,list): continue
  for r in d:
    if '#' in r['id'] or 'name' not in r.get('provenance',{}).get('pi',{}).get('declared',[]): continue
    n+=1; b+=not(r['id'].split(':',2)[2].startswith('codex_named_unit_') and os.path.basename(f).startswith('codex_named_unit_'))
print(n,b)"` -> `1228 0`.
- Alias entries: `python3 -c "import json;print(len(json.load(open('data/sheet_rules/_id_aliases.json'))))"` -> 1588. One key per renamed (kind, old slug), plus one per other printing's own neutral slug that differs from its group's slug.
- Old-id to new-id pairs mapped in the pins: 1603 (one per renamed file, the D count above).
- `bash scripts/verify.sh --local --only pi-sweep --only declared-pi-audit --only sheet-rules-check` -> `passed:  3  pi-sweep declared-pi-audit sheet-rules-check`, `RESULT: PASS` (sheet-rules-check: records=54241 converted=54241 refused=0 rules=84414 var_tables=7061 verdict=PASS, 833.3 s).
- `cargo run --locked --release -p codex-ingest --bin sheet_rule_convert -- --check`: PF verdict=PASS (54241 records, 84414 rules), SF verdict=PASS (8582 records, 11506 rules).

## Tests (TDD)
- Converter: `pcgen_import::sheet_rule::renamed_id_tests::a_rule_from_a_nameispi_row_has_a_neutral_id_and_file_name`. Red: the old ids. Green: `scripts/run_tests.sh -- cargo test -p codex-ingest --lib -- renamed_id_tests` -> 1 passed.
- Saved load: `saved_character::local_store::...::a_saved_character_holding_an_old_id_loads_the_same_pick_under_the_new_id`. It saves `class:hellknight` with deity "Asmodeus". After load, the class id is the new one, the facts and seed hold the new class with its level-1 Class-granted rules, and the deity resolves to `core_rulebook:deity:codex_named_unit_deity_core_rulebook_cr_deities_lst_21` (and the old id too). Red with the alias file moved aside (`left: [("hellknight", 1)]`), green with it.
- Runtime: `sheet_rule::evaluate_tests::an_old_id_and_an_old_slug_read_the_renamed_record`. Red `left: None`, green.

## affected_tests.py
`python3 scripts/affected_tests.py --base origin/tranche-48` (exit 3, FULL), head and the summary lines:
```
4622 changed files; 732 test files picked
FULL: a changed file most tests read; run the full set once for this batch:
  src/rules_core/corpus_loader.rs: the book corpus loader
  src/rules_core/sheet_rule_package.rs: the process-wide sheet-rule package handle
    cargo test --workspace
    cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml
    (cd apps/desktop && npm test)
    python3 -m unittest scripts/tests/test_*.py
left to the PR check (slow tier, never per batch; 345; names in --json):
  desktop tests/market_counts.rs [market_counts]: 24 tests
  desktop tests/packaged_resources.rs [packaged_resources]: 1 tests
  desktop unittests src/main.rs [codex_desktop]: 222 tests
```

## Runs (`CARGO_TARGET_DIR=$HOME/cargo-target/stc48-found-CODEX-194` and `...-desktop`, through `scripts/run_tests.sh`, local; guests down)
FULL named by the picker, so one full run of each set (the reason: `corpus_loader.rs` and `sheet_rule_package.rs`, files most tests read).
| command | result |
|---|---|
| `cargo test --workspace --no-fail-fast` (at 2514d2c5ba less the later fixes) | 213 targets: 9323 passed, 20 failed, 168 ignored (`awk '/^test result:/{n++;p+=$4;f+=$6;i+=$8} END{print n,p,f,i}'` on the log). Failures, by suite: `codex --lib` 3 (damage_total 2, class_spell_levels 1), `codex --test corpus_catalogs` 1 (collision census), `codex-ingest --test sheet_rule_convert_gate` 16 (15 kind gates, 1 description gate). All are pins of the renamed ids, fixed in 2514d2c5ba and 0b94b8f275, and rerun below. |
| rerun `cargo test -p codex --lib -- rules_core::damage_total:: rules_core::rules_catalog::class_spell_levels:: rules_core::sheet_rule:: rules_core::sheet_rule_package:: saved_character:: rules_core::class_census:: rules_core::pilot_compute::prestige_class_features:: rules_core::pilot_compute::multiclass_fold:: rules_core::pilot_compute::generic_class_chassis:: rules_core::pilot_compute::class_chassis_sheet_rules:: rules_core::pilot_compute::prestige_class_entry_gate:: rules_core::corpus_loader::` | 416 passed, 0 failed, 8 ignored |
| rerun `cargo test -p codex --test corpus_catalogs -- sheet_rule_book_collision_census` | 1 passed |
| rerun `cargo test -p codex-ingest --test sheet_rule_convert_gate` | 33 passed, 0 failed, 22 ignored |
| `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --no-fail-fast` | 6 targets: 1749 passed, 4 failed, 285 ignored. Failures, all in `--bin codex-desktop`: the roster wire fixture, the class catalog count, the bridge label compare, the ledger order. All four are fixed in 2514d2c5ba. |
| rerun those 4 desktop tests (roster with `CODEX_WRITE_F4C_WIRE=1`, then the other 3) | 1 passed; 3 passed |
| `python3 -m unittest scripts/tests/test_*.py` | Ran 1453, OK (skipped=15) |
| `cargo clippy -q -p codex -p codex-ingest --lib --tests` | 11 warnings, none on a changed line (`git blame` of each) |
| frontend `npm test` | not run: `node_modules` is not installed in any tree here. Left to the PR check, which runs it. |

`tests/fixtures/market/market-counts.json` is rewritten by `tests/market_counts.rs` on each run. Its drift (BOTB/FORGET rows) comes from earlier books, not from this card, so it was restored and is not committed.

## Audits (section 6, on `origin/tranche-48...HEAD` plus the working tree)
1. Bundle-tag leaks: printed nothing (grep rc=1).
2. No-stub (case-insensitive): printed nothing (grep rc=1).
3. Name guard: `git -c diff.renameLimit=5000 diff origin/tranche-48 | python3 scripts/name_term_guard.py --scan-stdin` -> `name-terms: stdin 42194 lines, 0 hits`, rc=0.
4. PI: `verify.sh --only pi-sweep --only declared-pi-audit` passed (above). No record added; renamed records keep their `license`/`pi_marker`.
5. Four-check: `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
6. PDF: not applicable.

## Does not cover
- Starfinder rules (CODEX-197): `sheet_rule_convert --check` for SF failed with problems=460 when the rename covered Starfinder, so it is gated off.
- The work inventory, the supersession register and the mapping-table `unit` fields still hold old ids. They are not shipped, and the alias joins them (decision 2).
- A saved id other than a class id, pick, ability selection or the record readers' paths is read through `rule`/`find`. Code that compares a saved non-class id string to a constant directly was not searched beyond the 19 class ids (`grep -rn '"class:' src apps/desktop/src-tauri/src`).
- The 86 records whose name is product identity print no description. Some of those descriptions may not repeat the name and could print; that is not checked.
- The desktop and root runs began before the last pin fixes. The fixes were proven by the targeted reruns above, not by a second full run (AGENTS.md rule 10: the PR check runs the full set).
- One printing of a reprinted object whose name is declared in only one book (e.g. Cyphermage) prints the real name in the book that does not declare it.
