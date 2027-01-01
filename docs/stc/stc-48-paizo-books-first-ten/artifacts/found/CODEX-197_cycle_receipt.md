# CODEX-197 cycle receipt

Card ID: CODEX-197 (found card, found in CODEX-194). Status: complete.
YouTrack: CODEX-197 State Done (read back by REST after the write); comments: 3 (start, data written, closing). No `todd-review`: no decision was taken without the operator.
Found cards: none.
Code commits on `stc48/found-CODEX-197` (rebased onto origin/tranche-48 at landing; `git log --grep 'found CODEX-197'`): 4044049962 (converter gate, runtime, saved load, regenerated data, pins), 819d14b7dc (`.pcg` import catalog, golden-digest re-pin, retro events), then this receipt. Base: origin/tranche-48 `7236befda4`.
Write scope: the lead grant (any code, data or test file the fix needs). No version file changed (D-27).

## Criterion (the card's description)
Give the Starfinder sheet rules whose name is product identity a neutral id and file name. Remove the Pathfinder-only gate in `build_index` and make `current_slug` read the id-alias table of the character's own system. Test first: a Starfinder saved character holding an old id loads the same pick under the new id. Regenerate the Starfinder package, move its pins, and `sheet_rule_convert --system starfinder-1e --check` passes.

## Change (every file named)
- Converter `crates/codex-ingest/src/pcgen_import/sheet_rule/mod.rs`: the `shortcut: Pathfinder only` gate in `build_index` is gone; `rename_declared_pi_names` runs for every system. The Starfinder run now writes `data/starfinder-1e/sheet_rules/_id_aliases.json`.
- Runtime `src/rules_core/sheet_rule_package.rs`: `renamed_table(system)` reads `<system sheet_rules>/_id_aliases.json`, one table per system. `current_slug(system, kind, slug)` and `current_rule_id(system, id)` take the character's system. `renamed_classes_to_current` became `renamed_ids_to_current(system, input)`: Pathfinder keeps the old behaviour (class ids only; its other picks are read through `current_rule_id` at read time); Starfinder rewrites every `book:kind:slug` id a save holds (race, classes, feats, traits, equipment and its modifiers, choices, spells, ability picks), because the Starfinder readers compare the id strings as they are.
- `src/saved_character/local_store.rs`: `SavedCharacterStore::load` calls `renamed_ids_to_current` with the envelope's system (`saved_game_system`: `pf1` or a wire id such as `starfinder-1e`).
- Pathfinder callers pass the system: `src/rules_core/sheet_rule.rs` (two local wrappers for the Pathfinder character-record readers), `src/rules_core/pilot_compute/class_chassis_sheet_rules.rs`, `src/rules_core/pilot_compute/generic_class_chassis.rs`.
- Data: `cargo run -q --locked --release -p codex-ingest --bin sheet_rule_convert -- --system starfinder-1e --write` once (2 min 55 s wall). `git diff --no-renames --name-status 7236befda4 HEAD -- data/starfinder-1e/sheet_rules | awk '{c[$1]++} END{for(k in c) print k, c[k]}'` -> A 138, D 137, M 185 (137 renamed files plus `_id_aliases.json`; M is the records, var tables and `_tokens.json` that name a renamed id). The Pathfinder package and `data/corpus` did not change (the gate only affected the Starfinder run).
- Pins moved (old id -> new id, by matching kind and first closure row of each deleted file, read with `git show 7236befda4:<path>`, to its new file: 137 of 137 matched, 0 unmatched): `apps/desktop/src-tauri/src/sf_creation.rs` (6 language ids on 4 lines: `git diff 7236befda4 HEAD -- apps/desktop/src-tauri/src/sf_creation.rs | grep -o 'core:language:codex_named_unit[a-z0-9_]*' | wc -l` -> 6), `crates/codex-ingest/tests/pcg_import_sf.rs` (1 armour id), `crates/codex-ingest/tests/sf_core_proof.rs` (1 rule id in the converted text; the `converted(...)` argument stays an inventory unit id, which keeps its old id).
- `.pcg` import `crates/codex-ingest/src/pcg_import/catalog.rs`: the full run showed the Starfinder mechanic's armour (`AbadarCorp Travel Suit, Silver`) no longer mapped (`pcg_import_sf` `sf_mechanic_imports_with_its_gear`: `left: None`; `pcg_import_parity`: `sf_mechanic eac 21 15`, `kac 22 15`), because the catalog matched a Starfinder record by its slug, which is now neutral. `Catalog::named` finds a name it does not hold by the neutral slug of the record renamed from the name's slug (the Starfinder package's `renamed_slug`; for Pathfinder `current_slug`), for themes, classes, races, feats and equipment.
- `src/rules_core/rules_catalog/golden_digests.txt`: two digests re-pinned (`class_spell_levels/classes_with_spell_lists`, `lookup:class_spell_levels`). They moved with CODEX-194 (2514d2c5ba keys the class spell list table by the renamed class ids), not with this card: this card's diff does not touch `class_spell_levels.rs` or `data/sheet_rules`. The test was red on the full run below; retro correction logged.

## Figures
- Starfinder principal rules whose name is product identity, and those without a neutral id or file name: 39 and 0 (before: 39 and 39). Command:
  `python3 -c "import json,glob,os;n=b=0
for f in glob.glob('data/starfinder-1e/sheet_rules/**/*.json',recursive=True):
  if '/_' in f: continue
  d=json.load(open(f))
  if not isinstance(d,list): continue
  for r in d:
    if '#' in r['id'] or 'name' not in r.get('provenance',{}).get('pi',{}).get('declared',[]): continue
    n+=1; b+=not(r['id'].split(':',2)[2].startswith('codex_named_unit_') and os.path.basename(f).startswith('codex_named_unit_'))
print(n,b)"` -> `39 0`.
  The 39 are 38 deities and 1 item. 137 files move because a group renames all its members (the records whose closure holds a `NAMEISPI:YES` row, e.g. the feats and archetypes that name a deity or a faction).
- Alias entries: `python3 -c "import json;print(len(json.load(open('data/starfinder-1e/sheet_rules/_id_aliases.json'))))"` -> 137.
- `cargo run -q --locked --release -p codex-ingest --bin sheet_rule_convert -- --system starfinder-1e --check` -> `records=8582 converted=8582 refused=0 rules=11506 var_tables=239 verdict=PASS`, rc 0 (was `problems=460` with the gate removed and the package not regenerated, per the card).

## Tests (TDD)
- New: `saved_character::local_store::tests::a_starfinder_saved_character_holding_an_old_id_loads_the_same_pick_under_the_new_id`. A `starfinder-1e` save holds the old feat `pact_worlds:feat:divine_blessing_of_abadar`, a kept feat `core:feat:toughness` and the old carried item `armory:equipment:starfinder_backpack`. Loaded, the feat and item hold their new ids, the kept feat is unchanged, the new ids are the records' own and carry the same closure rows (`spw_feats.lst:8`, `sa_equip_magic.lst:9`), and the old id reads the same record through the package.
  Red (before the code and data): `scripts/run_tests.sh -- cargo test -p codex --lib -- saved_character::local_store::tests::a_starfinder_saved` -> `left: ["pact_worlds:feat:divine_blessing_of_abadar", "core:feat:toughness"]`, the intended reason. Green after.
- No new test file, so no inventory row: `python3 scripts/test_inventory.py check` -> `ok: 1443 units = 1443 inventory rows`.

## affected_tests.py
`python3 scripts/affected_tests.py --base origin/tranche-48` (exit 3, FULL):
```
466 changed files; 496 test files picked
FULL: a changed file most tests read; run the full set once for this batch:
  src/rules_core/sheet_rule_package.rs: the process-wide sheet-rule package handle
left to the PR check (slow tier, never per batch; 319; names in --json):
  desktop unittests src/main.rs [codex_desktop]: 221 tests
  root tests/sheet_rule_convert_gate.rs [sheet_rule_convert_gate]: 22 tests
  root unittests src/lib.rs [codex]: 47 tests
  ... (13 lines)
```

## Runs (through `scripts/run_tests.sh`; test-01 and test-02 refused ssh, so local; `CARGO_TARGET_DIR=$HOME/cargo-target/stc48-found-CODEX-197` and `...-desktop`)
FULL named by the picker (`sheet_rule_package.rs`, a file most tests read), so one full run of each Rust set, at 4044049962. Counts: `awk '/^test result:/{n++;p+=$4;f+=$6;i+=$8} END{print n,p,f,i}'` on each log.
| command | result |
|---|---|
| `cargo test -p codex --lib -- saved_character:: rules_core::sheet_rule_package:: rules_core::sheet_rule:: rules_core::pilot_compute::sf_ rules_core::pilot_compute::class_chassis_sheet_rules:: rules_core::pilot_compute::generic_class_chassis::` | 184 passed, 0 failed, 1 ignored |
| `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --no-fail-fast` | 6 targets: 1753 passed, 0 failed, 285 ignored |
| `cargo test --workspace --no-fail-fast` (at 4044049962) | 213 targets: 9342 passed, 3 failed, 168 ignored. Failures by suite: `codex --lib` 1 (`rules_catalog::golden_tests::every_catalog_table_view_and_lookup_matches_its_golden_digest`, the CODEX-194 digests), `codex-ingest --test pcg_import_sf` 1 (`sf_mechanic_imports_with_its_gear`), `codex-ingest --test pcg_import_parity` 1 (`pcg_import_parity_every_difference_is_listed_and_the_count_only_goes_down`: sf_mechanic eac, kac). Fixed in 819d14b7dc, rerun below. |
| rerun `cargo test -p codex --lib -- rules_core::rules_catalog::golden_tests::` | 1 passed |
| rerun `cargo test -p codex-ingest --test pcg_import_sf` | 9 passed, 0 failed |
| rerun `cargo test -p codex-ingest --test pcg_import_parity` | 21 passed, 0 failed (1130 s) |
| `cargo test -p codex-ingest --lib -- pcg_import::` (the catalog's own module and the fixtures) | 42 passed, 0 failed (4429 s) |
Batch 2 (819d14b7dc): `python3 scripts/affected_tests.py --base 4044049962` -> 4 changed files, 40 test files picked; its commands, run:
| command | result |
|---|---|
| `cargo test -p codex --lib -- rules_core::encumbrance:: ... rules_core::rules_catalog::golden_tests:: rules_core::rules_data_package:: support::paths::` (the 13 modules it printed) | 163 passed, 0 failed, 2 ignored |
| `cargo test -p codex --test character_records --test class_levels --test corpus_catalogs --test source_audits -- money_conversion:: multiclass_fighter_wizard_chassis_computes:: pi_table_sweep:: generator_name_key_screening_static_audit:: stub_registry_matches_stub_manifests::` | 4 targets: 26 passed, 0 failed |
| `cargo test -p codex-ingest --test encumbrance --test equipment_sets_pcg_population --test pcg_import_custom --test pcg_import_monster_race --test pcg_import_notes --test pcg_import_operator_file --test pcg_import_stacks --test pcg_import_unmapped` (`pcg_import_parity` and `pcg_import_sf` above) | 8 targets: 51 passed, 0 failed |
| `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml -p codex-desktop --bin codex-desktop -- character_hub:: corpus_ingest_diagnostic:: pcg_import_parity_desktop::` | 631 passed, 0 failed, 91 ignored |
| `python3 -m unittest scripts/tests/test_pcgen_residue_gate.py` | Ran 53, OK |
`tests/fixtures/market/market-counts.json` is rewritten by `tests/market_counts.rs` on each run; its drift was restored and is not committed (as in CODEX-194; its cause was not traced here).
| `bash scripts/verify.sh --local --only pi-sweep --only declared-pi-audit` | `passed: 2 pi-sweep declared-pi-audit`, `RESULT: PASS` |
| frontend `npm test` | not run: no frontend file changed; the PR check runs it. |

## Audits (section 6, on `origin/tranche-48...HEAD`)
1. Bundle-tag leaks: printed nothing (grep rc=1).
2. No-stub (case-insensitive): printed nothing (grep rc=1).
3. Name guard: `git -c diff.renameLimit=5000 diff origin/tranche-48...HEAD | python3 scripts/name_term_guard.py --scan-stdin` -> `name-terms: stdin 4187 lines, 0 hits`, rc=0.
4. PI: `verify.sh --only pi-sweep --only declared-pi-audit` passed (above). No record added; renamed records keep their `license`/`pi_marker`.
5. Four-check: `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
6. PDF: not applicable.

## Does not cover
- The renamed table is read from `repo_root()` (as the Pathfinder one already was), not from the desktop's resolved package root; a packaged app whose resources sit elsewhere reads an empty table and loads an old Starfinder save's ids as they were (they then still read through the package's own table, `SheetRulePackage::rule`, which the package loader installs from the package directory).
- A Starfinder id held outside `CharacterInput` (the bio's language names, the custom equipment file, equipment-set copy keys) is not rewritten. Languages in the bio are words, not ids.
- The Starfinder work inventory and mapping tables keep old ids (as for Pathfinder, CODEX-194 decision 2); `--one <unit id>` takes the old id.
- The slow tier (319 tests, `python3 scripts/affected_tests.py --base origin/tranche-48` before landing) is left to the PR check.
