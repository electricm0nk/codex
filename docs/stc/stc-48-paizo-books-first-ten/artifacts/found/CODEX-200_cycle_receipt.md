# CODEX-200 cycle receipt

Card ID: CODEX-200 (found card, parent CODEX-1). Status: in progress until the PR check is green.
Found in E5.5: the pull request check of PR 459 (tranche-48 into develop, head `0060561bed`) is red on Linux.
Base: origin/tranche-48 `0060561bed`. Branch `stc48/pr459-main`.

## Cause groups
| Group | Source | What did not follow |
|---|---|---|
| A. Technomancer | `57d65f6c9f` (technology_guide joined `CLASS_FAMILY_BOOKS`, prestige 74 -> 75) | census union pin, prestige-alone denominator, generic chassis sweep, frontend prestige count |
| B. Neutral ids | `1a37574b0d`, `2514d2c5ba` (CODEX-194: PI names ship under neutral slugs) | reader-remainder fixture row, the census test helper that finds a feature's class by its slug prefix or corpus folder |
| C. Favored class bonus records | `6e3b2ff989` (CODEX-170: 754 race-alternate records join the population; the pool moves to the Favored Class sub-tab) | convert-gate record pin, the class-owned pool census |
| D. Organized-play rows out | `63b25dbe4a` (E7.2: `_pfs/` .MOD tokens leave shipped records) | two choice sites whose Spell Focus pool line only a `_pfs/` row adds |
| E. Blank class pick | `1b1b72b812` (E7.3: a blank Order is no refusal) | the cavalier row of the canonical-choice guard |
| F. Settled weights | `cf81acf658` (E7.2: corpus weighs items as PCGen does) | the Market tables kept the old weights (catalog and encumbrance disagreed on 86 CRB rows); worn-armour weight pins |
| G. Ten books' equipment and feats | E1.1 to E1.10, `b2745f217f` (ACG `.FORGET` rows out) | catalog, picker, collision and feat-count pins |
| H. Split special ability | `3ae2385b9c` (E7.2: a special ability's bonus is its `#bonus0` line) | the print test looked up the note by the principal id |
| I. Priced-item separator | `dd9f74e741` (CODEX-180: `<credits>\|<label>` selection) | the save's `rule_choice=<set>\|<selection>` line refuses a `\|` in the selection: the drone import could not save |
| J. Stale generated files | converter changes in this package | Starfinder package (3 feats), `docs/architecture/status.md` class table |

## Fixes (no check loosened, no floor lowered, no test removed)
| Failing test or stage | Group | Fix | Derivation command |
|---|---|---|---|
| `class_census` census id set partition | A | union 137 -> 138 | the test's own `entries.len()` assert (138) |
| prestige alone states the game rule | A | denominator 74 -> 75 | `class_census` prestige set pin (75) |
| all generic classes reach a real chassis | A | 125 -> 126 | `class_catalog_generic` pins `records.len()` 126 |
| frontend `classRoster.test.ts` | A | 74 -> 75 (two asserts) | `python3 -c "import json;print(len(json.load(open('tests/fixtures/desktop_wire/level-up-fighter6-wire.json'))['addPrestige']))"` -> 75 |
| class weapon proficiency census | B | remainder row names the neutral id | the class's id in `data/sheet_rules/adventurers_guide/class/` |
| class-owned pool census (Cypher Lore) | B | `class_of` maps a slug prefix through `renamed_slug("class", _)` | test |
| choice sites reachable (no seed) | B | the seed also reads the site's corpus folder as its class, through the renamed table | test |
| class-owned pool census (favored_class_bonus) | C | counted as the Favored Class sub-tab's pool | test |
| `package_on_disk_is_fresh_and_clean` | C | records 53,490 -> 54,241 | 49,450 + 4,037 + 754 (the three commands in the test comment) |
| choice sites reachable (Spell Focus) | D | the two sites move to `choice-sites-left-out.json` with `organized_play_pool`; the test proves no converted line grants the pool | `$PCGEN_REPO_DIR` rows `pfs_um_abilities_class.lst:37`, `pfs_acg_abilities_class.lst:7` |
| without the canonical choice every blocker fires | E | cavalier row: no blocking id (E7.3 ruling) | test |
| catalog weight agrees with the corpus | F | `settle_equipment_prices` writes each settled weight into the Market tables (eqmod rows stay); 127 rows in 11 tables | `cargo run --locked -p codex-ingest --bin settle_equipment_prices` -> `table rows weighed 126`, then `1` (template row) |
| worn item derived armour reads its base | F | Mithral Shirt +10, Celestial Armor +20 | corpus `data.weight_lbs` of both records |
| equipment resolver lookups agree | G | collision list 31 -> 42 (11 new names) | the test's own `left` |
| catalog spans every book, prose population, narrows to one book, category filter, key collisions, description pins | G | ACG 319 -> 317; rows 8468 -> 9414; ArmsArmor 1180 -> 1251; collisions 230 -> 384; descriptions CRB 2650, UE 595, UC 104, ISG 139, AG 20, total 6022 | each test's own `left`; ArmsArmor per gap file (command in the test) |
| market weapons, equipmods offered, priced modifier rows | G | (597, 525, 72); 2086; 417 | each test's own `left` |
| every skill bonus feat is counted | G | (52, 46, 4, 0, 2) | the test's own printed lists |
| square block prints the engine notes | H | note found by its record id | test |
| drone file saves onto its mechanic | I | separator `;` (`sf_loadout::PRICED_ITEM_SEPARATOR`) in the producer and the one parser | test with `PCGEN_REPO_DIR` set |
| sf-sheet-rules-check | J | `cargo run --locked -p codex-ingest --bin sheet_rule_convert -- --system starfinder-1e --write` (3 feat files: offer `requires`) | stage |
| class-census | J | `python3 scripts/gen_class_status_table.py` | stage |

## Not covered by this proof
- The UC description count 105 -> 104 is re-derived, not attributed to one key.
- `gen_equipment_gap_tables` alone does not keep a settled weight (it keeps settled prices); a regeneration needs
  `settle_equipment_prices` after it, as the settle tool's doc says.
- `android_vision` taken alone as a feat prints no skill line (its rule is a race default, `print: false`); not checked
  through the race.

## Commands run (all through `scripts/run_tests.sh`, this server; own `CARGO_TARGET_DIR` per tree)
| Command | Result |
|---|---|
| `cargo test -p codex --lib -- --include-ignored` with the 8 root test names (run 2, before the fixes) | 8 failed, same messages as the PR check |
| same, after the fixes (run 3; skill-bonus pin re-run in run 4 with `sf_loadout`) | 9 passed (incl. choice sites, 4251 s); run 4: 10 passed |
| `cargo test -p codex-ingest --test sheet_rule_convert_gate -- --include-ignored --exact package_on_disk_is_fresh_and_clean` | 1 passed |
| `cargo test -p codex-ingest --lib -- pcg_import::` ; `--bin gen_equipment_gap_tables --bin settle_equipment_prices` | 42 passed ; 33 + 4 passed (new `the_table_edit_moves_the_named_rows_weight_alone`) |
| desktop `cargo test --bins -- --include-ignored --exact` the 15 desktop names (run 1, before) | 13 failed, same as the PR check; the 2 import tests skip without `PCGEN_REPO_DIR` |
| same with `PCGEN_REPO_DIR` set (run 3) | 12 passed; the 2 import tests failed on the `\|` selection (built before that fix); market weapons: see below |
| desktop `-- --include-ignored pcg_sample_dir_import:: sf_adapter:: sf_drone_print::` (run 4, after the separator fix) | 34 passed (both import tests, the `sf_adapter` priced-item test) |
| `bash scripts/verify.sh --local --only sf-sheet-rules-check --only token-coverage --only test-inventory --only package-name-guard --only name-terms --only doc-links --only frontend-test` | RESULT: PASS (frontend 255/255) |
| `python3 scripts/gen_class_status_table.py --json <the lead's class-census.json at 0060561bed>` then `--check` | table rewritten; `OK class-coverage table matches the census (ids=138 ... prestige_swept=75)` |
| `git diff origin/tranche-48 \| python3 scripts/name_term_guard.py --scan-stdin` | 0 hits |

The class table was regenerated from the census JSON the lead's quick run wrote at `0060561bed`: no file this branch
changes feeds the class census (equipment weights, Starfinder feats, tests). A fresh `class_census --json` here ran
5 h 18 min without finishing on the loaded box and was stopped.

`no_required_gear_every_market_weapon_has_an_attack_row_and_ammunition_none`: with its count pin right the test now
reaches its per-weapon loop (597 rows), which the PR check never reached (it failed at the count). It was still
running after 4 h here; the PR check is its evidence.

## Golden digests after the weight rows

Test `rules_core::rules_catalog::golden_tests::every_catalog_table_view_and_lookup_matches_its_golden_digest` was the last red in the PR 459 check (head 3b7d56c66b). Cause: `1a05990d0b` wrote settled weights into the market tables and did not re-pin.

Moved digests: 11 (all in `src/rules_core/rules_catalog/golden_digests.txt`):
- `crb/equipment_data/{arms_armor/ARMS_ARMOR_TABLE, general/GENERAL_TABLE, magic_items/MAGIC_ITEMS_TABLE}`: all three table files are in `git show --stat 1a05990d0b`.
- `equipment_gap_tables/{ULTIMATE_EQUIPMENT, INNER_SEA_RACES, BESTIARY_2, BESTIARY_3, ADVENTURERS_GUIDE}_GAP_ROWS`: all five `*_GAP_ROWS.json` files are in the same stat.
- `ultimate_equipment/equipment_tables/equipment_tables`: its json is in the stat.
- `crb/equipment_tables/equipment_tables`: no json of its own; it reads the three crb equipment_data tables (`src/rules_core/rules_catalog/crb/equipment_tables.rs:152-154`).
- `lookup:equipment_gap_rows`: aggregates the gap tables.
No table outside the changed set moved. Not covered: this proves the moves come from the changed tables, not that the new weights are right (that is CODEX-200's own tests).

Commands (own tree, `CARGO_TARGET_DIR=$HOME/cargo-target/stc48-golden`):
- Before: `scripts/run_tests.sh -- cargo test --locked --lib rules_core::rules_catalog::golden_tests` -> 0 passed; 1 failed; the 11 ids equal the CI log's list (`diff` empty).
- After re-pin: same command -> 1 passed; 0 failed; 3535 filtered out (the module holds one test).
- `bash scripts/verify.sh --local --only test-inventory --only name-terms --only package-name-guard` -> PASS (3 of 3).
