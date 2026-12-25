# Big join: batches 5 to 13 and the re-added books (CODEX-213 to CODEX-221)

Tree `.worktrees/stc50-big`, branch `stc50/big-join` from `origin/stc50/tools` (7c49a22397). Race ruling D-2: narrow
tests only. No count pin is set here (recipe steps 11 and 12 wait for batches 2 to 4). Decisions made without the
operator are marked **Decision**.

A figure here without its own command is a line that the named tool printed. The logs are in
`/tmp/claude-1000/s/494601503006/scratchpad/big/` (`phase-try1.log`, `phase2.log` to `phase4.log`, `lease-*.log`), and
rerunning that tool on the head derives the figure again (`git status --porcelain data/sheet_rules | awk '$1=="D"' | wc -l`
at 58d266a601 gave the 235 deletions).

## Books

**In: 93 of 93.** The ten prep branches merged with `git merge --no-ff` without a conflict:
`for b in 0 5 6 7 8 9 10 11 12 13; do git diff --name-only origin/stc50/tools origin/stc50/prep-b$b | grep ^data/corpus/ | cut -d/ -f3 | sort -u; done | wc -l`
prints 93 (b0 4, b5 10, b6 10, b7 10, b8 10, b9 8, b10 10, b11 10, b12 10, b13 11).
Every one is lane-check green after the join:
`for id in <the 93>; do python3 scripts/book_lane.py check --id $id --after-join; done` (0 red).

**Dropped: none.** Two kinds stay todo for one book each (below).

## What the join made, per kind (the 93 books only)

Counts: `python3` over `data/corpus/<id>/<kind>/` (class features: `find data/corpus/<id>/class_feature -name '*.json'`)
and the `rows` of each book's table under `data/rules_tables/`.

| kind | records | books |
|---|---:|---:|
| equipment (corpus records; gap table rows 1,046) | 1,046 | 71 |
| feat (corpus records = feat gap rows) | 652 | 57 |
| class feature | 2,397 | 44 |
| spell | 406 | 57 |
| trait (`trait_generic`) | 1,038 | 61 |
| ability | 923 | 57 |
| race trait (`race_trait_generic`) | 209 | 15 |
| template | 280 | 28 |
| deity / domain / language / skill | 109 / 29 / 62 / 5 | 12 / 7 / 13 / 2 |
| monster (table rows; corpus records) | 102; 102 | 25; 21 |
| monster ability (table rows; corpus records) | 192; 192 | 25; 17 |
| companion (table rows; corpus records) | 64; 77 | 5; 5 |

Sheet rules: `sheet_rule_convert --write` converts 63,602 of 63,603 records (`data/sheet_rules/_refused.json`).
8,120 sheet-rule files belong to the 93 books.

Kinds that stay todo:
- `legacy_of_the_first_world` companion: its companion units have no creature row
  (`python3 scripts/transcribe_companion_tables.py legacy_of_the_first_world --no-normalise`: "carries no companion
  creature rows"), so no table and no cache.
- `shattered_star_shattered_star_players_guide` equipment (1 row, `Wayfinder`): its `SOURCESHORT:SSPG` is also
  `serpents_skull_players_guide`'s, and the gap routing keys by that code (`equipment_gap.rs` gave
  `unreachable pattern` for the second `"SSPG"` arm). **Decision**: the book leaves the equipment gap lists (its
  by-hand row, its table, its `equipment_*` registry rows removed); its other kinds stay.
- `skull_and_shackles_ap55` spell `Freedom of Movement (self only)`: refused `no_corpus_record`
  (`ap55_spells.lst` holds it only as a `.COPY=`; `copy_variants` is false, fix-spells).

## Tool fixes (each with its test; all in this branch)

| commit | what broke, on which books | fix | test |
|---|---|---|---|
| b11623fb13 | the book table reader (`supersession_register_gate.read_book_table`) and the converter's book map (`closure.rs`) keyed a row by its last folder: 19 adventure-path parts are `players_guide` ("book id players_guide twice") | `system_books::pathfinder_book_id` and the reader use the D-7 rule `<path>_<part>` | `test_an_adventure_path_part_is_keyed_by_path_and_part_folder`; `an_adventure_path_part_is_named_by_its_path_and_part_folder` |
| 3d1b981d24 | a release build of `codex` stopped: "queries overflow the depth limit" (about 100 chained spell books in `spell_resolver.rs`) | `#![recursion_limit = "512"]` in `src/lib.rs` and the desktop `main.rs` | the release build itself |
| 19bf7a6439 | `gen_feat_gap_tables`: PI screen stop, 105 hits: `--join` named `RuleSetId` variants from the id (`BastardsOfGolarion`) | a book whose id holds a term takes its book code (`Bog`), as the held `Heog`; 13 variants renamed in book.json and the by-hand rows | `VariantOfABookWhoseIdHoldsATerm` (2); the class family join test now takes the last three joined books |
| 413be95c7e | `declared_pi_shipping_audit`: 63 violations, 42 files, 14 books: the trait, ability and race trait writers screened word-bounded (`Varisian`, `Osirionologist`, `Ex-Iomedaean`), and `gen_book_cache` wrote monster keys with the raw id (`dungeons_of_golarion:monster:...`) | the writers use `blacklist_term_hit_including_concatenated` (the audit's scan); a monster record key names its book by its neutral id (`dungeons_of_pi:monster:shriezyx`) | `TheWritersScreenAsTheShippingAuditDoes`; `a_record_key_names_its_book_without_a_blacklisted_term` |
| d3c13b113c | corpus sweep: 2 records (healers_handbook trait, mythic_origins ability) shipped a DESC trimmed of its trailing space | the writers keep a value's trailing spaces (the sweep's own test pins byte equality; my first try at the sweep, 3ffd5b3351, is reverted in d2f717c6c2) | `test_a_value_keeps_the_spaces_that_end_it` |
| 588354a34f | full residue gate: `PRE[A-Z]+:` 1 hit, wrath_of_the_righteous_ap73 gap row `...within.\|PREVARLTEQ:...` (a bare `%` sends the raw SPROP) | the raw description is cut before its `\|PRE` tail | in `none_stays_none` |
| 2cfae8a486 | `sheet_rule_convert --check`: 4 heroes_of_the_street domain rules carried `PREALIGN:` (`hots_deities_isg.lst:191` lacks a `\|`) | a missing-rule name loses a glued `PRE...:` token | `a_name_with_a_glued_prerequisite_token_loses_the_token` |

Recipe steps that needed a change (made in my phase scripts, not in section 5; for the landing to copy):
- step 3 (added inventory) before step 5 fails: `book_inventory_producer.py` refuses a book that is no `BOOK_DIRS`
  row. Run `book_registry.py --join <ids> && --write` first.
- step 7 `gen_book_cache -- companion:<id>` panics for a book with companion units and no table: take `C` (and `M`)
  from the tables on disk (`data/rules_tables/<id>/companion_data/COMPANIONS.json`), not from book.json.
- the by-hand gap rows: a script appended `book_lane.py files` output (58 feat books, 71 equipment books), with
  `SOURCESHORT` as the code (`/tmp/claude-1000/s/494601503006/scratchpad/big/add_gap_rows.py`).

What the generators changed outside the 93 books (all by design, none reverted):
- `docs/work-inventory.pathfinder-1e-added.json`: 8 `blood_of_the_beast` units of origin `mod_only` are gone: their
  base rows are now declared in dragon_empires_primer and bastards_of_golarion.
- `data/sheet_rules`: 235 held files deleted, about 6,850 changed. The changes are `granted_by` rows from the new
  books. The deletions are the PI rename's rule (`rename_declared_pi_names`): every printing of one PI-named object
  takes the slug of the first book id; a new book earlier in the alphabet (dwarves_of_golarion before inner_sea_gods)
  moves it, and `_id_aliases.json` maps the old id. Steel Falcon (fix-classes newest printing): `printing.newest` is
  `adventurers_guide` (2017-06) over `andoran_spirit_of_liberty` (2009-11), proven.
- `data/rules_tables/{monster,companion}_chassis` book lists, the held equipment and feat gap tables (unchanged
  bytes), `scripts/oracle_harness/var_names.json`, the generated lists in Rust files.

## Stage results

All on the test broker (`~/.local/bin/stc50-lease env RETRO_EVENTS_DIR=/tmp/retro-scratch bash scripts/verify.sh --local --only <stage> ...`).
The first run on 09a32257e9 lost its connection after `missing-engine-tables`. The remaining stages and
`declared-pi-audit` ran again on 4a0a70587a (the no-DESC writer fix), where the result was PASS.

| stage | result | head |
|---|---|---|
| preflight-oracle | PASS (pin 7f818006e3) | 09a32257e9 |
| declared-pi-audit | PASS (clean). It failed twice before that: 63 violations at 58d266a601, 1 at 09a32257e9; both fixed above | 4a0a70587a |
| pi-sweep | PASS (17 hits, 16 baseline rows, 0 stamps disagree) | 09a32257e9 |
| corpus-sweep | PASS (59,915 records, 499,948 tokens, 0 findings) | 09a32257e9 |
| corpus-bundle | PASS (`scoped_residue_hits=0`, `live_hits=0`) | 09a32257e9 |
| supersession-gate | PASS (116 objects) | 09a32257e9 |
| sheet-rules-check | PASS (63,602 of 63,603 converted) | 09a32257e9 |
| token-coverage | **FAIL_STALE_ARTIFACT** (`tokened=14152`, `token_less=1`): pin-dependent, `book_counts.py --write` writes it (step 11) | 09a32257e9 |
| missing-engine-tables | PASS (population 0) | 09a32257e9 |
| pcgen-residue-gate | PASS (`live_hits=0`) | 4a0a70587a |
| reachability-audit | PASS (100.00 %) | 4a0a70587a |
| shape-coverage-standing-gate | PASS (2,485, 0 unclassified) | 4a0a70587a |
| name-terms | PASS (0 hits) | 4a0a70587a |
| doc-links | PASS (0 broken) | 4a0a70587a |
| book-registry | PASS (33 of 33) | 4a0a70587a |
| package-name-guard | PASS | 4a0a70587a |
| test-inventory | PASS (1,452 = 1,452) | 4a0a70587a |

Run locally too: `book_registry.py --check` (33 of 33), `package_name_guard.py --baseline ...` (PASS),
`test_inventory.py check` (1,452 = 1,452).

Cargo check: `stc50-lease cargo check --locked --workspace --all-targets` passed (0 errors) at 09a32257e9.
`LEASE_TARGET=desktop stc50-lease cargo check --locked --manifest-path apps/desktop/src-tauri/Cargo.toml --all-targets`
passed (0 errors) at aee80f5b42.

Narrow tests on the broker, at aee80f5b42:
`cargo test -p codex-ingest --bin gen_book_cache --bin gen_equipment_gap_tables --lib -- <the fixed modules>` gave
85 passed and 1 failed. The failure is `the_book_subtree_is_keyed_by_game_system`, the 61 pin, which is step 11.
Python, locally: `test_ingest_generic_kind`, `test_ingest_ability_pi_rename`, `test_ingest_ability_raw_tokens_pi_screen`,
`test_ingest_race_trait_generic`, `test_race_trait_remediation`, `test_book_lane`, `test_book_registry`,
`test_supersession_register_gate` all OK. `test_book_counts`: 3 failures, all pins (step 11).

## Samples

One book per batch by `shuf -n1 --random-source=<(yes 1)` of the batch's list; 5 records each, compared with the
PCGen row they cite (script `/tmp/claude-1000/s/494601503006/scratchpad/big/sample.py`: 2 records of a new kind, 3
others, seeded).

| batch | book | records compared (kind: what was checked) | verdict |
|---|---|---|---|
| 5 | faiths_of_purity | spell Sun Metal (school, level 1 = `CLASSES:...=1`, DESC); trait Good Natured (DESC, type); 3 deities, `NAMEISPI:YES` rows 9, 15, 16 (neutral name, DOMAINS, DESC) | match |
| 6 | heroes_of_the_wild | spell Cheetah's Sprint (level 1, school, DESC); trait Wild Stride (DESC); feats Tribal Hunter, Stag Submission (TYPE, DESC); equipment Bogstrider Boots (COST 10000) | match |
| 7 | monster_summoners_handbook | spell Master's Escape (level 3, the lowest of `Summoner=3\|...=4`); trait row 11 (`NAMEISPI:YES`, neutral name, DESC kept); equipment Armor of Fragmenting Stone (COST 1500), Summoner's Robe (50000); feat Tattoo Transformation | match (price: base COST, see Not covered) |
| 8 | ranged_tactics_toolbox | spells Bloody Arrows (level 3), Rain of Arrows (level 8); equipment Barbed Bolt (2), Mage's Crossbow (35), Cavalryman's Bow (30) | match (same price note) |
| 9 | people_of_the_sands | traits row 18 (`NAMEISPI:YES`, neutral), Undead Crusader (DESC); equipment Burner (3), Ring of the Godless +1 (8000), Burrower's Bridle (6000) | match |
| 10 | hells_rebels_players_guide | traits Ex-Asmodean (DESC redacted), Diva in Training (DESC); abilities Rebellion Rank 04, 09, 16 (DESC) | match |
| 11 | rise_of_the_runelords_players_guide_ae | traits Family Ties, Eager Performer, Monster Hunter, Student of Faith (`DESCISPI:YES`, DESC redacted); ability Eager Performer Spell (tokens) | match |
| 12 | serpents_skull_players_guide | traits rows 11, 12 (`NAMEISPI:YES`, neutral, DESC redacted); abilities Immunity to Medium Spider Venom (DESC), Fortitude and Reflex save bonus (`BONUS:SAVE\|...\|1`) | match |
| 13 | shattered_star_shattered_star_players_guide | traits Blade of the Society, Beast of the Society (DESC); abilities Demoralize Bonus, Armor Check Penalty, Two-Weapon Fighting (KEY, BONUS) | match |
| 0 | bastards_of_golarion | race trait Snowcaster Half-Elf; trait Iron Control; equipment Drug (Felwil) (COST 20, `75%%` read as 75%); language row 14 (`NAMEISPI:YES`, neutral); feat Betraying Blow | match |

New kinds outside `data/corpus`: monster `Zhyen ~ Air` (qadira_gateway_to_the_east `qgtte_races.lst:20`: size T, Walk 10 and Fly 30,
STR -4, DEX +4, WIS +4, INT -2) and companion `Companion (Thylacine)` (kingmaker_players_guide `kmpg_races_companion.lst:8`:
size S, Walk 30, reach 5, STR +2, DEX +4, CON +6): match.

## Not covered

- No count pin, no `book_counts.py --write`: the stages that read pins (`token-coverage`, the pin tests of
  `test_book_counts.py`, `the_book_subtree_is_keyed_by_game_system`'s 61) are red by design until the landing.
- No full set, no slow tier, no frontend test, no desktop test (D-2). Of the Rust tests, only the modules the fixes
  touched ran.
- The neutral-name rename of a feat whose name holds a term did not run on a real row: no feat file of the 93 books
  has such a name without `NAMEISPI:YES` (checked over the `book_lane.py files` feat list).
- The writers' screen change and the trailing-space change apply to records made after them; only the 20 records the
  gates named were re-made. A held record is unchanged.
- `serpents_skull_players_guide` and `shattered_star_..._players_guide` share code `SSPG`; other code collisions are
  not checked beyond the gap list (`grep -oE '^const EQUIPMENT_BOOK_...' | sort | uniq -d` printed only SSPG).
- An adventure-path gap row for a file in a sub-folder loses its sub-folder in `book_relative_path` (the slug is not
  a folder name); all AP equipment files of the 93 sit at the book's top level.
- The ap73 `|PREVARLTEQ` text stays in its corpus records' `raw_tokens` only (byte-exact PCGen, which the residue gate
  allows); only the gap table's description was cut.
- Equipment prices of specific magic items show the base `COST` (Mage's Crossbow 35 gp with an enhancement EQMOD):
  the held books ship the same shape; not judged here.

## Next steps (the landing, after batches 2 to 4 are merged in)

1. Merge `stc50/batch-2-4` and the tip of `tranche-50` into this branch. Expect conflicts only in generated files
   (registry lists, `book.json` variants, the by-hand gap rows of `gen_equipment_gap_tables.rs`,
   `gen_feat_gap_tables.rs` and `cache_gen/feat_gap.rs`, `data/sheet_rules`, `data/rules_tables`). Take both
   sides' by-hand rows, then regenerate; never hand-merge a generated file.
2. Batches 2 to 4 were made with the old tools. Re-make their traits, abilities and race traits with
   `book_lane.py make --id <id> --kind trait|ability` (the screen, trailing-space and no-DESC fixes above). Re-key
   their monster records: remove `data/corpus/<id>/monster*` and run `gen_book_cache -- <id>` for each monster book.
   Give the `--join` variant by code to any book whose id holds a term.
3. Rerun the whole-tree generators once, in the recipe's order (steps 6 to 10). Use
   `/tmp/claude-1000/s/494601503006/scratchpad/big/phase.sh` as written, with `C` and `M` taken from the tables on disk:
   the feat gap and equipment gap tables, `gen_cache_class_feature`, `gen_book_cache`, the enrichers,
   `gen_class_feature_grants`, `gen_settled_corpus`, `rules_tables_package --write` and `--check`,
   `book_lane.py check --after-join` per book, `sheet_rule_convert --write` and `--check`.
4. Step 11:
   - `python3 scripts/book_counts.py --write`
   - `python3 scripts/book_counts.py --pins-from-tests`
   - `python3 scripts/book_counts.py --check`
   - `python3 scripts/book_registry.py --check`

   These pins are known to move:
   - `closure.rs` `the_book_subtree_is_keyed_by_game_system` (`table.len() == 61`)
   - `scripts/tests/test_book_counts.py` (`equipment_gap_total` and two others)
   - `token-coverage` (FAIL_STALE_ARTIFACT)
5. Step 12, the judgment rows that `--pins-from-tests` prints, each worked by hand and recorded in the receipt.
   Also:
   - the code collision `SSPG` (serpents_skull and shattered_star players' guides): decide whether the routing
     keys by book id, or whether shattered_star's 1 equipment row stays out;
   - the 235 held sheet-rule ids now behind `_id_aliases.json` (the first-book slug rule): confirm that no save
     file or test names an old id.
6. Section 6 stages in full, with pins (the one command), then the samples of batches 2 to 4.
7. Todo entries to file: legacy_of_the_first_world companion; shattered_star equipment; skull_and_shackles_ap55
   `Freedom of Movement (self only)` (copy variant).

## Land (batches 1 to 13 in one branch, CODEX-213)

Tree `.worktrees/stc50-big`, branch `stc50/big-join`. Race ruling D-2: narrow tests only; the slow tier, the full set
and the frontend suite beyond `classRoster` are left to the PR check. Logs and id lists are in
`/tmp/claude-1000/s/494601503006/scratchpad/land/` (`ids-new` 35 ids, `ids-all` 128 ids, `phase-try1.log`,
`pft.log`, `stages-*.log`, `lease-*.log`). Decisions made without the operator are marked **Decision**.

### Merge

`git merge --no-ff origin/stc50/batch-2-4` (3da31f64ed: batches 2 to 4 and develop with batch 1) into 94126a1e29,
commit 2decc22fdd. 2,641 files in conflict (`git diff --name-only --diff-filter=U | wc -l` before the resolution):
2,618 under `data/sheet_rules/` and 23 others. Resolution: generated blocks, `data/sheet_rules`, the added
inventory and `var_names.json` took this side and were made again (registry `--write`, the converter); the by-hand
gap rows of `gen_equipment_gap_tables.rs`, `gen_feat_gap_tables.rs`, `cache_gen/feat_gap.rs` and the two new tests
of `test_book_counts.py` kept both sides (f924b5c181 joins three rows that the union had glued mid-struct); the
class family list and the census pins kept this side's generated form.

### Books

**In: 128 lane books** (the 93 of the big join, the 24 of batches 2 to 4, the 11 of batch 1). **Dropped: none.**
Every one is lane-check green after the join (phase step 20, `book_lane.py check --id <id> --after-join` for the
128 ids of `ids-all`: 0 red; `book_lane.py run` again for the 35 of `ids-new` only, the 93 were recounted by the
big join and their records did not change).

Batches 1 to 4 brought to the new tools (the 35 of `ids-new`), counts by
`for i in $(cat ids-new); do ls data/corpus/$i/<kind> | wc -l; done | paste -sd+ | bc`:

| kind | records | how |
|---|---:|---|
| trait (`trait_generic`) | 280 | `book_lane.py make --id <id> --kind trait` (a kind only where book.json has `pcgen` > 0) |
| ability | 1,265 | `--kind ability` (re-made: the screen, trailing-space and no-DESC fixes) |
| race trait (`race_trait_generic`) | 301 | `--kind race_trait` |
| spell | 271 | `ingest_spells -- <id>` (phase step 1) |
| monster; monster ability | 27; 118 | `transcribe_monster_tables.py <10 ids> --no-normalise`, then `gen_book_cache -- <id>` |
| companion | 11 | `transcribe_companion_tables.py` (3 books), then `gen_book_cache -- companion:<id>` |

Six books had no trait, ability or race trait row and were skipped for that kind (aquatic_adventures,
cities_of_golarion, city_of_strangers, classic_treasures_revisited, dark_markets, distant_worlds). No book of the 35
held a monster record before, so there was nothing to re-key.

Recipe steps 3 to 10 once over the whole tree: `book_inventory_producer.py --out
docs/work-inventory.pathfinder-1e-added.json --book <35 ids>` (books=140 units=17086), `book_registry.py --join
<128 ids> && --write` (30 lists), then the phase helper (copy at `land/phase.sh`; step 20 runs `book_lane.py run`
for the 35 only), all 21 steps rc 0. Converter: records 67,290, converted 67,286, refused 4 (the 3 refusals
batch 2 to 4 already had, plus skull_and_shackles_ap55 `Freedom of Movement (self only)`; `data/sheet_rules/_refused.json`).

### Pins (recipe step 11)

`book_counts.py --write`: 14 count pins (a6f9facee8). `book_counts.py --pins-from-tests` then moved the pins its
rows read (61dc7202a7 and after; every move is a `moved` line of `land/pft.log`). By hand, each from its test's own
failing output:

- **The 58 feat books of batches 5 to 13 were not in the player's feat catalog** (`all_feat_tables` joins gap rows
  only to a book with a hand-authored table): an empty `BookFeatTable` each, as batches 2 to 4 have (4793cbcd56).
  The first `--pins-from-tests` run had moved `feats_all.rs` and `feat_prereqs.rs` back to 2825; reverted, the pin
  stays 3477.
- `census_prestige_class_entry_requirements.py` missed 5 prestige classes of adventure-path parts (it matched a book
  by one folder; a part is `<path>_<part>`): fixed with its test
  `test_an_adventure_path_part_is_matched_by_path_and_part_folder`; fixture population 103 -> 108.
- Daivrat and Winter Witch (formula `classlevel+1/2`) join `declared_prestige_save_shapes.py` CLASSES and
  `NAMED_UNRECOGNIZED_SAVES` (Will good, Fortitude and Reflex poor, the oracle's declaration).
- Shadowed and shared class slugs: arcane_trickster (undead_slayers_handbook reprints it; core_rulebook is last),
  lion_blade (inner_sea_intrigue over taldor_echoes_of_glory), two adventurers_guide reprints
  (andoran_spirit_of_liberty, seekers_of_secrets). Every shared slug's printings state one chassis
  (`every_slug_two_books_state_has_one_chassis_across_its_printings` passes).
- Conditional notes census, pool group baselines, live scale (255,56,0,69,2) -> (266,56,0,68,2), prestige counts
  79 -> 108, PRE kind census (total 8,594, modelled 7,220), gap row counts 1,162 -> 1,768, spell catalog + 604 rows.
- Five PRE kinds new to the catalog declared unmodelled in `pre_tokens.rs` (PREBASESIZEEQ 3, PREDEITYDOMAIN 1,
  PREGENDER 1, PRELANG 3, PRESUBCLASS 1 occurrences).
- **Decision**: 70 new cross-book feat key repeats added to `cross_book_feat_key_repeats_are_exactly_the_known_set`
  from its failing output, not checked pair by pair against both corpus rows (todo).
- The desktop test crates that compile the catalog by path (`market_counts`, `market_price_census`,
  `old_save_loads_unchanged`) take `#![recursion_limit = "512"]`, as `main.rs` does.

`book_counts.py --pins-only --check`: rc 0. `book_registry.py --check`: 33 of 33 lists current.

### Stage results (section 6, all 38 stages)

On the test broker (`~/.local/bin/stc50-lease env RETRO_EVENTS_DIR=/tmp/retro-scratch bash scripts/verify.sh --local
--only <stage> ...`, four chunks, logs `land/stages-{A,B,C,D}.log`), heads fb870ea719 and 40756f5aab (the same data):
**38 of 38 PASS**. sheet-rules-check: records 67,290, converted 67,286, refused 4. corpus-sweep: 62,997 records,
522,070 tokens, 0 findings. Locally: `package_name_guard.py --baseline scripts/package_name_guard_baseline.json` PASS;
`test_inventory.py render` and `check` (1,452 = 1,452); `cd apps/desktop && npm run typecheck` rc 0.

Narrow tests on the broker: the hand-edited codex tests (`land/lease-hand1.log`, 15 passed after the two fixes),
`codex-ingest --test feat_prerequisite_enforcement` (9 passed), `--test apg_acg_feat_catalog`, `--test
class_records_and_closure_attestation`, `--lib pcgen_import::feat_prereq_tokens::` (all ok), the slow
`prestige_alone_tests::a_prestige_class_alone_states_the_game_rule` (1 passed, 97.9 s).

### Samples (batches 2 to 4)

5 books by `shuf -n5 --random-source=<(yes 24) ids-b24`, 3 records each (`land/sample.py`, seeded), each compared
with the PCGen row it cites:

| book | records (kind: what was checked) | verdict |
|---|---|---|
| arcane_anthology | spell row 8 (`NAMEISPI:YES`, neutral key, level 3 = lowest of `...=4\|Magus,Sorcerer,Wizard=3`); spell Stage Fright (level 3, Enchantment); ability Change Magic (KEY, DESC with its leading space) | match |
| champions_of_purity | spell Archon's Trumpet (level 4 = Paladin=4); trait Hardly a Fool (KEY, DESC); domain Dragon Subdomain (raw tokens) | match |
| black_markets | spells Contact High (level 2), Authenticating Gaze (level 1); equipment Necrocraft (Ghoulgut) (COST 16000) | match |
| disciples_doctrine | spell Litany of Admonition (level 3); trait row 33 (`NAMEISPI:YES`, neutral name, KEY redacted); template Masterpiece Activation (raw tokens) | match |
| dirty_tactics_toolbox | spell Garden of Peril (level 2); trait Bauble Fascination (KEY, DESC); template SA_6 (tokens) | match |

New kinds: monster Angazhani (heart_of_the_jungle: size L, Walk 40 Climb 40, STR +10 DEX +6 CON +8 INT +2 WIS +4
CHA +4, CR 9, Magical Beast:12) and companion Familiar (Wasp (Giant)) (dirty_tactics_toolbox: size T, Walk 10 Fly 40,
Sting 1d2, STR -8 DEX +6 CHA -8): match.

### Not covered

- The slow tier, the full workspace and desktop suites, the frontend suite beyond what is named above: the PR check.
- `the_prerequisite_index_keeps_the_printing_find_resolves` stays red: Torch Bearer (inner_sea_gods) and
  Torchbearer (dungeoneers_handbook) are two feats whose names fold to one identity (`feat_identity::fold`), so the
  prerequisite index can hold one of them; a design change, a todo.
- The SSPG code collision (serpents_skull and shattered_star players' guides) is not settled: shattered_star's one
  equipment row stays out of the gap lists (todo).
- `market_price_census` (`cd apps/desktop/src-tauri && cargo test --locked --test market_price_census`) stays red:
  77 Market rows of the lane books have a missing, zero or negative price and are not in
  `data/price_overrides/price-unknown.json`; one is negative (`Luthier's Rapier`, second_darkness_players_guide,
  -13280 gp), a defect. Each row needs its reason and the sources tried: a todo.
- **Decision**: 57 new book collisions (`KNOWN_UNRESOLVED_BOOK_COLLISIONS`), 70 cross-book feat keys (two tests) and
  the corpus trap baseline (key-differs-from-name 791 -> 1,089, mod-record 2,246 -> 2,290) were set from the failing
  output; the pair-by-pair review against both printings is a todo.
- `scripts/affected_tests.py` did not finish in 2 minutes (`timeout 120`, exit 124); the narrow runs above were
  picked by hand from the files changed.
- Equipment, body slot and container pins moved with the land's equipment rows; their values are the tests' own
  output, not checked row by row.

### Final state

Writer and pin rows of `book_counts.py --pins-from-tests` after the by-hand fixes: rules tables schema and desktop
wire fixtures written (green), golden digests green, market fixtures written by `market_counts` (local run, 120
passed). Frontend: `cd apps/desktop && npm test` 255 of 255 files, `npm run typecheck` rc 0. Broker reruns of the
edited judgment tests: `corpus_catalogs` book collisions 1 passed; `codex-ingest --test
rules_core_feats_all_via_converter --test corpus_trap_report_matches_baseline` 26 + 4 passed.

Red on the final head, left to the todo list: `the_prerequisite_index_keeps_the_printing_find_resolves`
(`cargo test --locked -p codex --lib -- rules_core::feat_prereqs::prerequisite_tests::the_prerequisite_index_keeps_the_printing_find_resolves`)
and `market_price_census` (above). Not run here: the full workspace and desktop suites and the slow tier (the PR check).

## Land, fix round (CODEX-213)

Tree `.worktrees/stc50-big`, branch `stc50/big-join`, from 2e30a41459. Logs in
`/tmp/claude-1000/s/494601503006/scratchpad/land2/`. Commits `git log --oneline 2e30a41459..HEAD`.

### Merge of the #462 fix round

`git merge --no-ff origin/stc50/batch-2-4` (482989b24a) into 2e30a41459: commit e453935f65, no conflict. Then, on
this tree's books:

- Bloodline pin 38 -> **46** (`ls data/sheet_rules/*/class_feature | awk '/^sorcerer_bloodline_/ && !/_feat_/{n++} END{print n}'`):
  the big join's 8 are dragon_empires_primer Oni, elemental_masters_handbook Salamander, harrow_handbook Harrow,
  legacy_of_the_first_world Shapechanger, orcs_of_golarion Orc, people_of_the_river Martyred and Nanite,
  people_of_the_sands Div. `cargo test --locked -p codex --test class_levels -- sorcerer_bloodline`: 13 passed (broker).
- Class facts wire rewritten (`cd apps/desktop/src-tauri && CODEX_WRITE_F6A_WIRE=1 cargo test --locked --bin codex-desktop --
  class_facts::tests::class_facts_wire_for_every_roster_class_matches_the_committed_artifact`, local, passed). The diff
  (`git show a7665fb908 -- tests/fixtures/desktop_wire/class-facts-wire.json`): a weapon proficiency choice 42 -> 51
  options, among them Axe (Boarding) of pirates_of_the_inner_sea, Hurlbat and Throwing Arrow Cord of
  ranged_tactics_toolbox: books of the land. Frontend readers: `cd apps/desktop && npm test -- classFactsModel skillsModel` 2 of 2.
- One region of origin: the same run failed `abilities_background_one_region_of_origin_then_refused_and_misc_lists_the_gm_awards`
  (granted 2, not 1). Cause: inner_sea_primer files its `CATEGORY=Internal|Default.MOD` row of
  `isp_abilities_class.lst:33` as `class_feature:default`, so the #462 rule (an always-held line of `Default` two books
  `.MOD` counts once) did not see it as the same object (same kind was required). Fix in `feat_budget.rs`
  `repeats_the_line`: two always-held records repeat by slug, whatever kind the file name gave them. Failing test first
  (7036b6e3f5, `feat_budget_an_always_held_line_two_books_modify_repeats_and_counts_once`, red on the broker), then green.
  Callers: `feat_budget.rs` and `ability_budget.rs` (`grep -rn 'repeats_the_line(' src`). Desktop
  `cargo test --locked --bin codex-desktop -- abilities::tests` on the broker (LEASE_TARGET=desktop): 10 passed.

### RED 1: two feats, one folded identity

Torch Bearer (inner_sea_gods `isg_abilities_feat.lst:91`, a combat feat, no `PRE`) and Torchbearer
(dungeoneers_handbook `dh_feats.lst:16`, a hireling, `PRELEVEL:MIN=5`) are different feats; `feat_identity::fold`
makes both `torchbearer`. Only pair of distinct feat slugs that fold together (a python walk over
`data/sheet_rules/*/feat/*.json`, grouping slugs by their fold: one group). Fix: the prerequisite index also keys every
feat slug by its words (`sheet_rule::slug`, `torch_bearer`; a fold key holds no `_`), and `PrereqFacts::feat_rule_id`
reads the words first, the fold second. Callers moved to it: `feat_alignment_unmet`, `converted_feat_rule` and the
test (`grep -n 'feat_index' src/rules_core/feat_prereqs.rs`). New test
`two_feats_whose_names_fold_together_keep_their_own_records`. Moved by it: a starting Fighter's eligible feats
770 -> 771 (Torch Bearer now reads its own gate; the test's failing output).

`folding_never_merges_two_distinct_catalog_feats` was red too (not named by the last agent): it records the pairs the
repo knows, as it did Blind-Fight. Added: Torch Bearer / Torchbearer (distinct; no producer keys off either,
`grep -rni 'torch.\?bearer' src apps/desktop/src-tauri/src`) and Charge Of The Righteous / Charge of the Righteous
(one feat, one slug, inner_sea_gods and faiths_of_purity; a case-only reprint). The same walk over the corpus feat keys
finds these three pairs and no fourth. **Not covered:** `feat_identity::same` and `holds` still fold, so a character
holding Torchbearer "holds" Torch Bearer for a producer; none exists today, the test above stops a new one.

`cargo test --locked -p codex --lib -- rules_core::feat rules_core::ability_budget` (broker, head a7665fb908): 265
passed, 0 failed, 29 ignored. `cargo test --locked -p codex-ingest --test feat_prerequisite_enforcement`: 9 passed.

### RED 2: prices

(a) The negative price was not a misread token: `Luthier's Rapier` states `COST:-13280` and prices itself through
its eqmods (`sdpg_equip_arms_armor.lst:6`). The land never ran `settle_equipment_prices` (phase.sh holds no such step),
so the 128 books' unpriced records kept their raw `COST`. Run now, then `gen_settled_corpus`, `rules_tables_package
--write` and `--check` (PASS), `sheet_rule_convert --check` (rc 0): 78 records priced by the converter, 4 weighed
(`settle_equipment_prices` output, `land2/settle.log`); 81 corpus record files in 22 books
(`git show --name-only --format= a7665fb908 | awk '/^data\/corpus\/[^/]+\/equipment\//{n++} END{print n}'`).
Luthier's Rapier -13280 -> 5020 gp. Before, the census's one negative row was this one; no other row was negative.
`settle_equipment_prices -- --check` after: 0 files.

(b) After the settle, `market_price_census` lists no unpriced or zero row outside `price-unknown.json`:
`cd apps/desktop/src-tauri && cargo test --locked --test market_price_census market_price` (broker): 3 passed. So no
row was added to `data/price_overrides/price-unknown.json`; the 77 rows of the Land section were priced by the settle.
`cargo test --locked --test market_counts` (local): 120 passed, fixtures unchanged.

Moved by the prices: the golden digest of `lookup:equipment_gap_rows` (the test's own printed line,
`src/rules_core/rules_catalog/golden_digests.txt`).

### Pins the last agent did not rerun

- `body_slots` `slot_of_counts_over_the_equipment_corpus`: principals 2686 -> 3044 (the test's print: `principals 3044
  of 9337`), and two lines it cannot read, `Slot: neck or shoulder` (merchants_manifest Hexbiter Charm, Lynx Eye
  Charm): a named either-slot pair in the test; the item takes no slot (as before) until a wearer can pick one (todo).
- `cargo test --locked -p codex --lib -- rules_core::rules_catalog::golden_tests:: rules_core::body_slots::
  rules_core::equipment_resolver:: rules_core::equipment_record::` (broker, acb7577f25): 37 passed.

### Gates

`python3 scripts/book_counts.py --pins-only --check`: rc 0 (pins 14, stale 0). `python3 scripts/book_registry.py
--check`: 20 of 20 lists current. `python3 scripts/package_name_guard.py --baseline
scripts/package_name_guard_baseline.json`: PASS. `python3 scripts/test_inventory.py render` and `check`: 1448 units =
1448 rows. Stages on the broker (`stc50-lease env RETRO_EVENTS_DIR=/tmp/retro-scratch bash scripts/verify.sh --local
--only <stage> ...`, head acb7577f25): corpus-sweep (62,997 records, 0 findings), sheet-rules-check (67,290 records,
67,286 converted, 4 refused), rules-schema-check, corpus-bundle, pi-sweep, declared-pi-audit, tauri-resources-tracked,
supersession-gate, token-coverage, pcgen-residue-gate, missing-engine-tables: PASS. corpus-trap-audit (not in the
section 6 list): **FAIL**, key-differs-from-name 1,089 over its pin 650, mod-record 2,290 over 2,124, and
wiring-class-mismatch 1,626 (zero-tolerance) in `scripts/corpus_trap_audit_baseline.py`; the land's books move these
counts, the settle does not (the same 1,089 and 2,290 are in the Land section); todo.

`cargo test --locked -p codex-ingest --lib` (local, `scripts/run_tests.sh`, no guest configured; the broker run was cut
at the lease end, rc 255): 849 passed, 14 ignored, 0 failed of 864 when this section was written; three
`pcg_import::fixtures_tests` tests (`pcg_import_fixtures_a_file_of_held_classes_computes`,
`pcg_import_fixtures_a_spell_is_kept_or_custom_and_most_are_kept`, `pcg_import_fixtures_every_file_converts_and_every_line_is_reported`)
had run over 30 minutes without a result (`land2/ingest-lib.log`).

### Not covered, red or not run on the final head

- corpus-trap-audit (above): red, todo.
- The three pcg_import fixtures tests above: no result.
- Not rerun on the final head: the desktop class facts wire test in check mode (it ran in write mode on e453935f65 plus
  the wire; the later commits change prices and feat pins, which it does not read), the slow tier, the full workspace and
  desktop suites, the frontend beyond the two wire readers: the PR check.
- No row was added to `price-unknown.json`, so no d20pfsrd search was run in this round.

## Land, fix round 2 (CODEX-213)

Tree `.worktrees/stc50-big`, branch `stc50/big-join`, from 0d88ef8a21. Logs in
`/tmp/claude-1000/s/494601503006/scratchpad/land3/`. Commits `git log --oneline 0d88ef8a21..HEAD`.

### corpus-trap-audit: green

Audit at three heads, on the broker, in scratch trees (`.worktrees/stc50-trap-base` at origin/develop~1 5cbbe43855,
before the lanes; `.worktrees/stc50-trap-dev` at origin/develop 4d8403e04d, after batch 1; this tree), each
`stc50-lease bash -c 'cargo run --locked --quiet -p codex-ingest --bin v06_corpus_trap_report -- --audit --json'`,
counted by `land3/count.py` (DEFECT findings by kind):

| head | key-differs-from-name | mod-record | wiring-class-mismatch |
|---|---|---|---|
| 5cbbe43855, before the lanes | 650 | 2124 | 0 |
| 4d8403e04d, after batch 1 (#461) | 778 | 2126 | 144 |
| 0d88ef8a21, big join | 1089 | 2290 | 1626 |

So the pins held exactly before the lanes; every move is the lanes', and develop has been red on this stage since #461
(the stage is not in the PR check). The other two kinds (disabled-line 165, shared-name 251) did not move.

**wiring-class-mismatch** (zero tolerance: `scripts/corpus_trap_audit_baseline.py` header; a stored class that
disagrees with the audit's own fresh computation "reads as done forever", `corpus_traps.rs`). The 1626, by
`land3/wcm.py`: 104 books (most seekers_of_secrets 218, pathfinder_society_field_guide 82, blood_of_angels 69); kinds
ability 745, trait_generic 539, race_trait_generic 234, template 61, domain 46, skill 1; stored -> computed static ->
computed 1030, display -> computed 292, display -> derived 114, display -> static 92, static -> derived 53, display ->
ambiguous 45. Every one is a record made by the lane's Python ingests (`book_lane.py make_records`), whose
`static`/`display` heuristic (`static:has_magnitude_token`, `display:no_magnitude_token`,
`display:simple_filename_kind_ingest`) cannot agree with the audit; the repo's fix for that is
`restamp_wiring_class` (its header names these same scripts), and no lane or join step ran it. A defect of the join,
not of old books (0 before the lanes). Fix: `restamp_wiring_class <the 104 books>` (local), then the rewritten files
put back in their own key order with only `wiring_class` and `wiring_class_signals` set (the tool writes sorted keys);
a python compare of every changed file against HEAD: 1626 class changed, 799 signals only, 0 with any other field
changed (cba3a789ee, 2425 files, `git show --stat cba3a789ee | tail -1`).
**For the next join:** run `restamp_wiring_class` over the joined books after `book_lane.py run` (the phase helper
has no such step); without it each batch repeats this.

**key-differs-from-name** +439 and **mod-record** +166 (`land3/newf.py`: findings at the head minus those before the
lanes, by file, line and record; 0 gone). All new rows checked against their PCGen rows, 20 of each printed:

- key-differs: 439 of 439 are a `NAMEISPI:YES` row filed as `Codex-Named Unit (...)` with `rename.reason`
  `name_pi_blocked`, the cited line holding the stated KEY; all 650 registered ones are this shape. 46 books, most
  chronicle_of_the_righteous 76, divine_anthology 32; 128 of them came with batch 1.
- mod-record: 166 of 166 are `.MOD` rows; the base is declared in another PF file for 148 (e.g.
  core_essentials/races/skinwalker, core_rulebook) and in none for 18 (blood_of_shadows `_pfs` overlays on keys like
  `Dwarf ~ Dimdweller`); the registered 2124 hold both shapes (1479 and 645, same walk over the oracle). 28 books, most
  blood_of_the_moon 69, blood_of_the_night 21, blood_of_shadows 19; 2 came with batch 1.

Pins moved with that comment (b02b43f5ac): 650 -> 1089, 2124 -> 2290, in `scripts/corpus_trap_audit_baseline.py` and
its self-test `scripts/tests/test_corpus_trap_audit_baseline.sh`.

Stages on the broker (`stc50-lease bash -c "RETRO_EVENTS_DIR=/tmp/retro-scratch bash scripts/verify.sh --local --only
<stage> ..."`): at b02b43f5ac corpus-trap-audit PASS (wiring-class-mismatch 0, all kinds at their counts),
corpus-trap-audit-selftest 14 of 14, declared-pi-audit, supersession-gate, token-coverage PASS; at cba3a789ee
corpus-sweep (62,997 records, 0 findings), sheet-rules-check (67,290 records, 4 refused), rules-schema-check,
corpus-bundle, pi-sweep PASS; `gen_settled_corpus -- --check`: 162 bundles, drifted 0.

### The three pcg_import fixtures tests: slow, not stuck; cause not found

- On develop, in the PR check of #461 (job 159073746604, `gh api repos/electricm0nk/codex/actions/jobs/159073746604/logs`):
  the `codex_ingest` lib suite started 01:11:41 and the three passed at 01:16:43, 01:17:58, 01:18:37 (302 s, 377 s,
  416 s from the suite start, next to the other 855 tests); the suite: 846 passed in 457.07 s.
- Local, this branch, `scripts/run_tests.sh -- cargo test --locked -p codex-ingest --lib -- <the three> --nocapture`
  (40 minute limit): rc 124, cut. The local oracle checkout is a full one: the fixture walk reads `characters/` and
  `build/install/pcgen/characters/` too (8 files the PR check never sees, its sparse cone is
  `PCGEN_ORACLE_SPARSE_PATHS` in `scripts/pcgen-oracle-pin.env`), and the run printed nothing for 35 minutes after
  `build/install/pcgen/characters/CodeMonkey.pcg`, so it sat on that tree's `Everything.pcg`. That is a local-only
  input; whether develop also sits on it locally was not measured.
- Same test, same broker image, timed per file (`stc50-lease bash -c 'timeout 560 cargo test --locked -p codex-ingest
  --lib -- pcg_import::fixtures_tests::pcg_import_fixtures_a_file_of_held_classes_computes --nocapture'`, a time
  stamp per line, `land3/held-*.log`): develop 4d8403e04d passed in 204.53 s; this branch took 11, 34, 22, 17 s for
  35e_Alice, 35e_Bard, 35e_Ivan, 35e_L10 where develop took 3, 7, 4, 3 s: about 4 to 5 times slower per file, and the
  run was cut at 560 s at the 15th file. So the 128 books make the import of one file about 4 to 5 times slower; the
  PR check of #462 can expect these three tests near 20 to 35 minutes (an estimate from that ratio, not a measure).
- Cause: not found in the time box. The work per file grows faster than the corpus did (57,262 -> 68,922 JSON files
  under `data/corpus`, 1.2 times: `git ls-tree -r --name-only <head> data/corpus | awk '/\.json$/{n++} END{print n}'`
  at 4d8403e04d and HEAD), which points at a lookup that grows worse than linearly; the place was not found
  (no profiler here: `perf` is refused, `perf_event_paranoid` 4). Todo: time `convert` of 35e_Bard.pcg at both heads
  and bisect which catalog lookup grew.
- Local again with the PR check's fixture set (`PCGEN_REPO_DIR` set to a scratch view holding only
  `code/testsuite/PCGfiles`, `data`, `system` of the oracle), the three tests, 900 s limit: rc 124, no result in
  900 s, where the PR check of develop had all three by 416 s. Consistent with the 4 to 5 times above.
- Status: these three tests are not stuck but much slower on this branch; red for time only if the PR check has a
  limit under their run time. Not fixed.

## Land, fix round 3: import speed (CODEX-213)

Tree `.worktrees/stc50-big`, from 17543363f0. Logs in `/tmp/claude-1000/s/494601503006/scratchpad/` (this host's
scratchpad). All times are local wall time on this host, `test` profile, with up to 3 cargo runs at once, so they
compare within one row, not across hosts.

### The loop

A throwaway test `zz_timing_probe` (kept as `scratchpad/probe.diff`, not committed) loads the catalog, then converts
`35e_Bard.pcg` twice and times `convert`, `build_pilot_headless_receipt` and the two corpus checks with
`std::time::Instant`; the second conversion is the warm one (statics already built). Command, in each tree:
`CARGO_TARGET_DIR=$HOME/cargo-target/<tree> cargo test --locked -p codex-ingest --lib -- zz_timing_probe --nocapture`.

| head | Bard, first convert | Bard, warm convert | warm receipt (one engine compute with its multiclass runs) |
|---|---|---|---|
| origin/develop 4d8403e04d (scratch tree, removed) | 21.6 s | 11.5 s, 12.6 s (two runs) | 5.0 s, 5.8 s (verdict, two runs) |
| 17543363f0, before | 57 s, 31 s, 38 s (three runs) | 19.3 s, 19.7 s, 19.4 s | 7.1 s, 7.8 s, 7.5 s |
| this fix | 18.7 s | 7.9 s | 2.6 s |

Locally the warm ratio before the fix was about 1.5 to 1.7 (not the 4 to 5 the broker log of round 2 showed; that
log's per-file seconds include the first file's static build and a busy guest, so it is not the per-file cost).

### Where the time went

`Instant` checkpoints in `compute_pilot_base_chassis` and below (removed): one compute was about 1.2 to 1.6 s, and
most of it was `held_set` (`src/rules_core/sheet_rule.rs`), which the casting blocks, the spell-use rows and the
granted casting levels each build again (`granted_casting_levels` 0.11 s, `explain_held_spell_lines` 0.34 s,
`explain_class_known_spell_lines` 0.24 s per compute). A counter in `held_set_skipping` (removed) gave per call:

| head | held_set, one call | fixpoint candidates over 5 rounds | fact-granted rules in the package | rules |
|---|---|---|---|---|
| origin/develop 4d8403e04d | 140 ms | 17,957 | 3,406 | 86,511 |
| 17543363f0, before | 183 ms | 27,992 | 5,413 | 101,459 |
| after cause 1 | 120 to 150 ms | 7,797 | 1,371 read for every character | 101,459 |
| after causes 1 and 2 | 61 ms | 7,797 | 1,371 | 101,459 |

The sum of all `held_set` time in the probe run: 49.7 s before, 25.3 s after cause 1
(`awk` over the `HS` lines of `scratchpad/hs-big.log` and `hs-big2.log`).

Two causes, both a scan over a population the lane books grew faster than the corpus (fact-granted rules 1.59 times,
rules 1.17 times, from the table):

1. **Every fact-granted rule was a fixpoint candidate for every character, every round.** `held_set_skipping`
   cloned all of `fact_granted` (every rule a `Class`, `Race`, `Deity` or `Choice` grants: every class's features,
   every race's traits) into the candidate set each round and checked each one's granters. Fix: `FactGranted`
   files each such rule under the class, race slug, deity or choice that grants it, and the fixpoint reads only the
   buckets of the character's own classes, race, deity and choices. A rule that also has a `Rule` granter or a class
   grant at level 0 is read for every character as before (`HeldSet::holds` reads counts-as, which the
   `grants_from_rule` walk does not), so the candidates that can be met are the same set: a grant the character's
   facts cannot meet was never satisfied.
2. **`sheet_line_join::rule_for_explanation` split every `class_feature` slug into words on every call**, three
   times per window of every class-feature explanation, in every `held_set` seed. Fix: the slugs and their words are
   made once per package (`SheetRulePackage::class_feature_words`, reset by `finish`), in the same slug order, and the
   bare tier skips a candidate whose word count differs from the tail's (its own test required both lengths equal).

Not done: the remaining 61 ms per `held_set` is the evaluation of the 7,797 candidates, mostly the 1,371 read for
every character; and the engine still builds the held set several times per compute. Both are the next places if
the import must get faster still.

### Same results

- A throwaway test `zz_dump_probe` (`scratchpad/dump_test.rs`) wrote the converted file and the engine verdict of 22
  files (the 13 repo fixtures and 9 oracle files: 35e_Bard, 35e_L10, pf_Cleric, pf_Paladin, pf_Rogue,
  pf_goldielocks, sf_soldier, sf_mechanic, 35e_Alice) at 17543363f0 (scratch tree, removed) and with this fix:
  `diff -r scratchpad/dump-before scratchpad/dump-after`: no difference, 22 of 22 files; 21 of them verdict Ok. The
  run took 592.6 s before and 275.6 s after (both `finished in` of `scratchpad/dump-*.log`, run beside other cargo
  runs). Not covered: the other oracle files and every character no fixture holds.
- `PCGEN_REPO_DIR=scratchpad/land3/pcgen-ci cargo test --locked -p codex-ingest --lib -- pcg_import::fixtures_tests`
  (the PR check's fixture set, so not `Everything.pcg`): 37 passed, 0 failed, finished in 618.41 s, beside two other
  cargo runs (`scratchpad/fx-after.log`). Round 2: the three slow tests alone gave no result in 900 s.
- `cargo test --locked -p codex --lib -- rules_core::sheet_rule rules_core::sheet_line_join`: 119 passed, 0 failed,
  1 ignored (a one-off measure) (`scratchpad/unit-after.log`). The new test
  `the_fixpoint_reads_only_the_fact_granted_rules_the_characters_facts_can_meet` holds the index: a fighter is handed
  the fighter's rules and the always-read one, never the 500 a wizard grants, and still holds what it held.

## Land, fix round 4: slow pins (CODEX-213)

Tree `.worktrees/stc50-big`, branch `stc50/big-join`, from 835fc45575. Logs in
`/tmp/claude-1000/s/494601503006/scratchpad/slow4/` (`run<A..M>-*.log`, `lits.py`, `lits.txt`). Every run local,
through `scripts/run_tests.sh` (no guest configured), `CARGO_TARGET_DIR=$HOME/cargo-target/stc50-big` (root) and
`$HOME/cargo-target/stc50-big-desktop` (desktop). Race rules D-2: no full suite, no wide `verify.sh`.

### Merge

`git merge origin/stc50/batch-2-4` (2f7cbda5ab, the roster-reason prestige pin 78 -> 79): no conflict, landed as 79;
commit b4f3abc8f3 makes it `fixture_prestige()` (108 here), as the census-count line above it already is. The
message in `apps/desktop/src/characterHub/classRoster.test.ts` states no number now.

### Static pass

`python3 scratchpad/slow4/lits.py` (run from the tree root) reads the body of every test of `scripts/slow-tier.tsv`
(378 rows; `awk -F'\t' 'NR>1' scripts/slow-tier.tsv | wc -l`) and prints each assert, `==` or `const` line holding a
literal of two or more digits: 106 tests printed (`grep -c '^##' scratchpad/lits.txt`; 10 of them `print_golden` macro
rows with no body). Read against the branch: the counts of classes, prestige classes, equipment rows, books, feats,
weapon sets and races. Looked stale before any run: the desktop equipment catalog pins (last moved by land 2-4,
5a317bef9c, before the 93 big-join books), the generic-class sweep 130, the market weapons (660, 548, 112), the
WeaponSet 71/30 and roster weapons (306, 64), the skill-bonus feats (59, ...). Every one of these was then run (below);
all were stale.

### Runs (98 of 98 root rows; 88 of 280 desktop rows)

| run | head | command (after `scripts/run_tests.sh --`) | result |
|---|---|---|---|
| A | b4f3abc8f3 | `cargo test --locked -p codex --lib -- --ignored --exact <the 48 [codex] lib rows>` | 43 passed, 5 failed (2057 s); class_census 6 of 6 green |
| B | b4f3abc8f3 | `cargo test --locked -p codex-ingest --lib --test <8 targets> -- --ignored --exact <names>` | 26 passed, 3 failed (stopped after `sheet_rule_convert_gate`, no `--no-fail-fast`) |
| F | tree at b587c43fb1's content | the 4 targets B did not reach (`sheet_rule_gated_fact_grants`, `_link_repair`, `_natural_attack_suffix_collision`, `_weapon_selectors`) | 14 passed |
| D | b4f3abc8f3 | `cargo test --locked -p codex --test class_levels --test race_rules -- --ignored --exact <7 names>` | 7 passed (`alternate ... computed 415` holds) |
| C | b4f3abc8f3 | desktop `--bin codex-desktop -- --ignored equipment_catalog::tests:: abilities::tests:: pcg_sample_dir_import:: <7 named character_hub tests>` | 33 passed, 7 failed (4284 s); stopped before its market binaries |
| G, H | b587c43fb1's content | the 5 failed lib tests; the 3 failed gate tests (after the converter write) | G 4 passed, 1 failed; H 3 passed |
| J, L, M | d83855f7aa (content) | desktop: `equipment_catalog::tests::` in `--bin codex-desktop --test market_counts --test market_price_census` and the two sweeps; L the two last pins; M market weapons | J bin 23 of 26 then 24 + 24 passed; L 4 passed; M 0 passed, 1 failed (847 s; red below) |

Counts: `grep -h '^test result' scratchpad/slow4/run<X>*.log | awk '{p+=$4; f+=$6} END{print p, f}'`.

### Fixed (each from its test's own failing output)

- Root, b587c43fb1: equipment resolver free-form collisions 63 -> 95 names; skill-bonus feats (59,51,6,0,2) ->
  (69,54,12,0,3); roster weapons (306,64) -> (312,67) (Axe (Boarding), Hurlbat, Throwing Arrow Cord); wizard school
  options 23 -> 33 (dragon_empires_primer 1, elemental_masters_handbook 9); WeaponSet grants 71 -> 75 and member sets
  30 -> 31 (re-derived also by a walk of `data/sheet_rules/*/*/*.json`: 75, 31, 4 multi-label); the proficiency-reader
  remainder takes devoted_muse, lion_blade, stargazer (171 census classes, 5 Unknown; evidence `python3
  docs/stc/stc-36-consolidation/artifacts/epic-f/scripts/closure_defects.py devoted_muse lion_blade stargazer`).
- **Not a pin:** `token_census_names_the_row_for_every_token_and_the_head_under_each_refusal` found `unmapped:FAVCLASS`
  (4 second_darkness monster lines). FAVCLASS gets a Metadata row (`table.rs`, `convert.rs`); `sheet_rule_convert
  --write` (degraded records 539 -> 535, `_report.json`, `_tokens.json`), `--check` rc 0, `token_coverage.py --check`
  PASS after it rewrote `data/token_mapping/token-coverage.json`, `book_counts.py --pins-only --check` rc 0.
- Desktop, d83855f7aa: generic classes 130 -> 164 (and its `checked` line now reads `names.len()`); market
  weapons (660,548,112) -> (744,612,132); catalog rows 10556 -> 11603 (two tests); cross-book keys 435 -> 520;
  ArmsArmor filter 1333 -> 1528; described rows 6625 -> 7094, AG 20 -> 22, UE 598 -> 597 (one UE row now meets a
  same-named big-join record and answers none; not attributed by key).

### Red on the final head

- `rules_core::ability_budget::tests::ability_budget_class_features_granted_pools_on_the_data_gap_list_render_their_sentence`
  (`cargo test --locked -p codex --lib -- --ignored --exact --nocapture <that path>`): the Viking (ultimate_wilderness,
  now named by full id because people_of_the_north reprints it) no longer shows the `Viking Bonus Feat` gap notice at
  level 20: 0 notices, 1 wanted. Not a pin: the gap comes from `feat_budget` pools `granted > 0 &&
  lists_no_feat`; no feat record carries a Viking tag, so the pool itself is likely no longer granted. Cause not found
  in the time box; a guess, not checked: the two printings' `viking_viking_bonus_feat` rules fold by slug
  (`repeats_the_line`, fix round 1) and the kept one is the people_of_the_north copy. A real defect for a player who
  picks the Viking, if so.

- `character_hub::tests::no_required_gear_every_market_weapon_has_an_attack_row_and_ammunition_none` (`cd
  apps/desktop/src-tauri && cargo test --locked --bin codex-desktop -- --ignored --exact --nocapture <that path>`): its
  count pin is moved and green, the next assertion is red: `left: ["Sharpstones", "Sharpstones (10)"]`, ammunition
  that gets an attack row. Both are halflings_of_golarion `TYPE:Ammunition...Bullet` rows that also state `DAMAGE:1d4`
  (`haog_equip_arms_armor.lst:17`); the other ammunition rows state no `DAMAGE`. Not a pin: the attack-row source
  likely takes a row with a damage die as a weapon. Not fixed in the time box.

### Not run

- 192 desktop rows (280 - 88): `print::*` (blocks, golden, smoke), `sf_*`, `cpr_adapter`, `pcg_import_parity_desktop`,
  most `character_hub::tests` (worn items, ledgers, sidecar), `pf_seed_render_hash`, `pf_catalog_dump_hash` (a
  determinism check, no count), `pf1_adapter`, `character_custom`, `import_operator_file`, `import_writes_equipment_sets`,
  `packaged_resources`. Read only (static pass): their literals are seed values (Aldric, Elowen), layout sizes and
  Starfinder or Cyberpunk seeds, none a count of the lane books' records. They are the PR check's.
- The root rows of A, B, D, F that passed were not rerun on the final head; the files changed after them are the pins
  and the converter row (they read the converter only through the package, unchanged but for `_report.json` and
  `_tokens.json`).

## Land, fix round 5: two defects (CODEX-213)

Tree `.worktrees/stc50-big`, branch `stc50/big-join`, from 5a65103895. Logs in
`/tmp/claude-1000/s/494601503006/scratchpad/slow5/` (`r<N>-*.log`, `conv-*.log`, `ue_keys.py`). Every run local, through
`scripts/run_tests.sh` (no guest configured), `CARGO_TARGET_DIR=$HOME/cargo-target/stc50-big` (root) and
`$HOME/cargo-target/stc50-big-desktop` (desktop). Race rules D-2: no full suite, no wide `verify.sh`.

### Defect 1: the Viking Bonus Feat gap notice (0, 1 wanted)

Cause, from the test's own output (round 4's `runG-lib-fix.log`: the Viking 20's options list no `viking_bonus_feat`
pool at all): not the slug fold of `repeats_the_line` (it folds only `always_held` lines; the two printings'
`viking_viking_bonus_feat` rules are of two books, so never one record). The pool lost its member filter:
`viking_bonus_feat` left `data/sheet_rules/_pool_members.json` in the big join (`git diff 4d8403e04d HEAD --
data/sheet_rules/_pool_members.json | grep -n viking`). `pool_link::category_declarations` dropped a category
declared under two parents, and people_of_the_north declares it again under another parent:
`uw_abilitycategories.lst:47` `CATEGORY:FEAT`, `potn_abilitycategories.lst:12` `CATEGORY:Special Ability`
(`grep -rn "ABILITYCATEGORY:Viking Bonus Feat" $PCGEN_CORPUS_ROOT`). With no filter the pool is not restricted, so
`lists_no_feat` is false and no gap notice renders.

Fix (`crates/codex-ingest/src/pcgen_import/sheet_rule/pool_link.rs`): a slug declared under two parents takes the
declarations of the newest printing by `SOURCEDATE:` (the supersession ruling, as `reprint.rs` dates books); with no
single newest book (one undated, or a tie) it is left out as before. Unit test, red first
(`r1-red.log`: `left: None`), then green (`r2-green.log`, 7 passed):
`pool_link::tests::a_category_declared_under_two_parents_takes_the_newest_printing`.
`sheet_rule_convert --write` (`conv-write.log`): one generated change, `viking_bonus_feat` back in
`_pool_members.json` (`git diff --stat` on the commit: `_pool_members.json | 7 +`). `sheet_rule_convert --check` rc 0
(`conv-check.log`), `python3 scripts/book_counts.py --pins-only --check` rc 0 (pins 14, stale 0).

Runs: the red test, `cargo test --locked -p codex --lib -- --ignored --exact <that path>`: 1 passed (`r5-gap.log`).
`rules_core::ability_budget` and `rules_core::feat_budget` unit tests: 34 passed (`r6-unit.log`); their slow tests,
`cargo test --locked -p codex --lib -- --ignored rules_core::ability_budget rules_core::feat_budget`: 29 passed (3170.8 s)
(`r10-slow-ab.log`). `pcgen_import::sheet_rule::` unit tests (`r8-ingest-unit.log`): 163 passed, 2 failed, both
round 4's, not this change (below).

### Round 4 left two converter unit pins red (found by the run above)

- `table::tests::table_is_a_transcription_of_the_json`: round 4 gave `FAVCLASS` a row in `table.rs` and not in
  `data/token_mapping/mapping-table.v1.json` (ROWS 279, JSON 278). The JSON gets the row (a `rows_added` entry names
  b587c43fb1); pins 278 -> 279 rows, 274 -> 275 types. `token_coverage.py --check` then rewrote
  `data/token_mapping/token-coverage.json` (FAVCLASS leaves `unmapped_token_types`; round 4 had not committed it) and
  PASS on the second run.
- `term_level_refusal_gate::every_degraded_record_converted_and_prints_its_words`: degraded 539 -> 535 (round 4's
  own write; `jq .degraded_records data/sheet_rules/_report.json` = 535) and numbered lines 672 -> 617, the 55 lines of
  the four second_darkness monsters that left degraded (siren 11, maftet 10, mothman 24, charda 10, by the test's own
  predicate over their files). Rerun with `table::`, `term_level_refusal_gate::`, `pool_link::`: 14 passed (`r11-ingest-pins.log`).

### Defect 2: Sharpstones get an attack row

Cause: `pilot_compute_corpus::is_weapon_in_hand` takes any record with a damage die as a weapon in hand; the
halflings_of_golarion Sharpstones rows are `TYPE:Ammunition...Bullet` with `DAMAGE:1d4`
(`haog_equip_arms_armor.lst:17`, `:18`). Fix (`src/rules_core/pilot_compute_corpus.rs`): a record whose type tags
(`data/equipment_types.json`, the source `tagged_weapon_entry` reads) say `Ammunition` and not `Weapon` is not in
hand; a Shuriken (both) still is. The one predicate feeds the three callers (attack lines, the carried-weapon lines,
the main hand). Unit test, red first (`r3-red2.log`: sharpstones and sharpstones10 lines), then green:
`weapon_line_per_copy_tests::ammunition_with_a_damage_die_has_no_attack_line`; `rules_core::pilot_compute_corpus`
43 passed (`r4-pcc.log`; the module has no slow test). No generated file changes. The red desktop test,
`cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml --bin codex-desktop -- --ignored --exact
character_hub::tests::no_required_gear_every_market_weapon_has_an_attack_row_and_ammunition_none`: 1 passed
(2311.4 s, `r7-desk.log`).

### Defect 3: the UE described row (598 -> 597), found, not fixed

The row is `Horns of Naraga` (UE `equipment_tables.json` key). In the big join the UE record was rewritten under the
neutral identifier `ultimate_equipment:equipment:codex_named_unit_equipment_dungeons_of_pi_dung_equip_magic_items_lst_4`
(its label still `Horns of Naraga`; dungeons_of_golarion, a big-join book, prints the same item under a
product-identity name), and `horns_of_naraga.json` left `data/sheet_rules/ultimate_equipment/equipment/`
(`git diff --stat 4d8403e04d HEAD -- data/sheet_rules/ultimate_equipment`: one file added, one removed). The
catalog join (`converted_prose::rule_id_for`) reads the UE row by its key: book step, source-row step (placeholder
keys only), name step all miss, so it answers none. Not fixed: the choice is between the converter keeping the UE
printing's own slug when UE does not declare the name product identity, and a join step by label within the book;
either moves other pins and needs the desktop description run (about 40 min under this load) to prove. Left for
an operator ruling; the pin 597 stands, now attributed.

### Not run

- The other slow tests of `character_hub::tests` (worn items, ledgers): the change reaches them only through
  `is_weapon_in_hand`; they are the PR check's.
- The codex-ingest slow gate (`--test sheet_rule_convert_gate`): `sheet_rule_convert --check` rc 0 holds the package
  as written.

## Land, fix round 5: desktop slow rows (CODEX-213)

Tree `.worktrees/stc50-big-slow`, branch `stc50/big-join-slow`, from origin/stc50/big-join 5a65103895. Build folder
`$HOME/cargo-target/stc50-big-slow-desktop` (cold). Logs in `/tmp/claude-1000/s/494601503006/scratchpad/slow5/`
(`runA.log`, `runB-hash.log`, `runB.log`, `runC.log`; `todo.txt` the row list). Every run local, through
`scripts/run_tests.sh` (no guest configured). Race rules D-2: no full suite, no wide `verify.sh`.

### Rows

The desktop rows round 4 did not run: 192 (`awk -F'\t' '$1=="desktop"{print $3}' scripts/slow-tier.tsv | sort -u >
all.txt`; `cat slow4/run{C,I,J,K,L,M}*.log | awk '/^test .* \.\.\. /{print $2}' | sort -u > ran.txt`;
`comm -23 all.txt ran.txt | wc -l`): 191 in `--bin codex-desktop`, 1 in `--test packaged_resources`.

| run | head | command (after `scripts/run_tests.sh --`) | result |
|---|---|---|---|
| A | 5a65103895 | `cargo test --locked --no-fail-fast --manifest-path apps/desktop/src-tauri/Cargo.toml --bin codex-desktop --test packaged_resources -- --ignored --exact <the 192 names>` | bin 190 passed, 1 failed (8430 s); packaged_resources 1 passed |
| B | this commit's content, companion part | `... --bin codex-desktop -- --include-ignored companion_catalog:: pf_catalog_dump_hash::` | 15 passed, 1 failed (the hash test, now at the monster catalog) |
| C | this commit's content | `... --bin codex-desktop -- --include-ignored companion_catalog:: monster_catalog:: pf_catalog_dump_hash::` | 41 passed, 2 failed (below); the hash test green |

Counts: `grep -h '^test result' slow5/run<X>.log`. 191 of 192 rows green in A; the one red row
(`pf_catalog_dump_hash::pf_catalog_dump_hash_renders_every_catalog_deterministically`) is green in C. So 192 of 192
desktop rows have now run, all green on this commit's content: A for 191, C for the hash row. No pin was stale.

### Fixed (not a pin; a real defect)

`pf_catalog_dump_hash` panicked: `companion_catalog: no wire code for companion book
"curse_of_the_crimson_throne_players_guide"`, then (after that fix) `monster_catalog: no wire code for chassis book
"andoran_spirit_of_liberty"`. The big join registered 8 companion books and 35 monster books with no wire code, so the
companion screen and the monster screen panicked for every player. Fixed:

- `companion_catalog.rs` `book_wire_code`: 8 rows (COTCTPG, KMPG, AP55, FF, LoD, DTT, HOTJ, AquA), each the book's
  `SOURCESHORT:` and the code `equipment_catalog` or `spell_catalog` already serves it under (KMPG from the pinned
  oracle's `.pcc`); `CompanionCatalogScreen.tsx` labels and its test's served list.
- `monster_catalog.rs` `book_display_name` and `book_wire_code`: 35 rows each, derived by a script from
  `data/corpus/<book>/book.json` (`campaign`, less " (Conversion)" and the setting prefix; the code from its
  `registry` `equipment_catalog_book` / `spell_catalog_book` / `spell_resolver_rows` rows; AP7 from the `.pcc`); no
  code repeats and none clashes with a `BOOK_*` constant. `MonsterCatalogScreen.tsx` labels and its test's served list.
- `node scripts/run-tests.mjs MonsterCatalogScreen CompanionCatalogScreen` (in `apps/desktop`): 2 of 2 files pass.

### Red on this commit (fast tests the panic had hidden)

- `monster_catalog::tests::bonus_bestiary_ability_keys_carry_the_namespace`: owner-less record pin `left: 1210,
  right: 1126`. A pin, but its message asks for `reach_gate.rs`'s matching entries to move with it, re-derived by
  `scripts/transcribe_monster_tables.py <book>`; not done in the time box.
- `monster_catalog::tests::every_row_carries_the_fields_the_screen_renders`: `skull_and_shackles_ap55:monster:dodo`
  has no source page and is not in `NO_SOURCE_PAGE`. The test asks for the row to be checked before it is listed;
  not checked in the time box.

Both ran with `cargo test ... --bin codex-desktop -- --include-ignored monster_catalog::` (run C). They are not slow
rows; before this commit every monster catalog test that builds the catalog panicked at the wire code.

### Not run

- No desktop slow row is left unrun. Root rows: not rerun (round 4 ran 98 of 98).
- The other `book_wire_code`-style registries of the desktop catalogs were not swept for the big-join books beyond
  what the hash test reaches.

## Land, fix round 6: catalogs (CODEX-213)

Tree `.worktrees/stc50-big`, branch `stc50/big-join`, from b7d32cc129 with origin/develop merged in (61e86ad2ec; the
merge changes no file: `git diff --stat b7d32cc129 61e86ad2ec` is empty). Logs in
`/tmp/claude-1000/s/494601503006/scratchpad/slow6/` (`r<N>-*.log`). Every run local, through `scripts/run_tests.sh` (no
guest configured), `CARGO_TARGET_DIR=$HOME/cargo-target/stc50-big` (root) and `$HOME/cargo-target/stc50-big-desktop`
(desktop). Race rules D-2: no full suite, no wide `verify.sh`.

### The two red monster catalog tests

- `bonus_bestiary_ability_keys_carry_the_namespace`: owner-less pin 1126 -> 1210 (+84). The 84 are rows with empty
  `owners` in 16 big-join books (andoran_birthplace_of_freedom 16, dark_markets 12, monster_summoners_handbook 10,
  dungeons_of_golarion 9, rival_guide 8, blood_of_shadows 6, elemental_masters_handbook 6, second_darkness_ap18 4, and
  8 books with 1 or 2). Two counts agree: the test's own `left` (`r1-monster.log`) and
  `for f in data/rules_tables/*/monster_data/MONSTER_ABILITIES.json; do jq '[.rows[] | select((.owners // []) == [])] | length' $f; done | awk '{s+=$1} END{print s}'`
  = 1210 (per book against origin/develop: `/tmp/claude-1000/s/494601503006/scratchpad/ownerless.py`). The message's "matching `reach_gate.rs`
  entries" have no home: `reach_gate.rs` was retired (b8ff0e895b), and these books are not in
  `transcribe_monster_tables.py`'s `BOOKS`, so no per-book owner-less module pins them. Only the pin moves.
- `every_row_carries_the_fields_the_screen_renders`: six rows serve no page, not one (the test stops at the first;
  `jq` over every `MONSTERS.json` for `source_page == null` lists 8, the 2 held ones included). Each corpus row was
  read at its `source_file:source_line`: `fap_races.lst:12`, `:14`, `ap55_races.lst:9`, `:10`, `:11`, `:12` carry no
  `SOURCEPAGE:` token (`sed -n <line>p <file> | tr '\t' '\n' | grep -c SOURCEPAGE` -> 0 each, oracle at the pin
  7f818006e3) and no `.MOD`/`.COPY` row names them. A corpus fact, not an import defect: the six join
  `NO_SOURCE_PAGE`. Rerun: 1 passed (`r2-monster.log`).

### The sweep: book maps that panic or fall back

Maps keyed by a book id or code in `apps/desktop/src-tauri/src` and `apps/desktop/src` (`grep -rn 'no wire code\|fn
book_wire_code\|fn book_display_name\|fn book_code\|BOOK_LABELS\|bookLabel'`), each against its own book list:

| map | on an unknown book | books it lacked |
|---|---|---|
| `companion_catalog::book_wire_code` | panics | 0 of 25 (`COMPANION_BOOKS.json`) |
| `monster_catalog::book_display_name`, `book_wire_code` | panic | 0 of 57 (`MONSTER_BOOKS.json`) |
| `CompanionCatalogScreen` `BOOK_LABELS` | shows the code | 0 of 25 served codes |
| `MonsterCatalogScreen` `BOOK_LABELS` | shows the code | 10 of 57: HA UW UI UM B6 B5 PU ARG MYTHIC OA (held books, since before this package); added, and to the test's `SERVED_BOOKS` |
| `race_catalog::book_code`, `corpus_ingest_diagnostic::diagnostic_book_id` | passes the id through | 0 (`RACE_CORPUS_BOOKS`, 11 books) |
| `IntelligentItemCatalogScreen` `BOOK_LABELS` | shows the id | 0 (2 books hold `Intelligent Item` records: `grep -rl "Intelligent Item" data/corpus/*/equipment/equipmods \| cut -d/ -f3 \| sort -u`) |
| `starfinderCatalogModel::bookLabel` | words of the id | none: a rule, not a table |
| `EquipmentCatalogScreen` `BOOK_LABELS` | shows the code | 6 labels; the catalog serves 132 gap-row codes besides (`jq -r '.registry.equipment_catalog_book[]?.code' data/corpus/*/book.json \| sort -u \| wc -l`). NOT added |
| `SpellCatalogScreen` `BOOK_LABELS` | shows the code | 10 labels; 88 `spell_catalog_known_book` codes besides. NOT added |
| `manageItems` `FEAT_BOOK_LABELS` | shows the `RuleSetId` variant | 5 labels; 139 `rule_set_variant` books besides. NOT added |

The last three are not round 5's shape (a screen that panics). Their tests pin `BOOK_LABELS` to exactly the screen's
own short `BOOK_ORDER` (`testLabelsDefineNoBookTheCatalogDoesNotServe`), a hand list stale since before this package;
labelling the rest changes the test oracle and the filter row's copy. Left on the todo list, not done.

Registry: the five maps of the two screens that panic are now generated blocks of `scripts/book_registry.py`
(`companion_wire_code`, `monster_display_name`, `monster_wire_code`, `companion_screen_label`,
`monster_screen_label`), their rows moved from the files into 67 `data/corpus/*/book.json` `registry` entries
(`git diff --name-only | grep -c book.json`), history comments kept less their package citations. `--join` gives a new
chassis book its wire code from `SOURCESHORT` and names the display name and the screen labels as todo (test
`test_join_gives_a_chassis_book_its_screen_codes_and_lists_its_names_as_todo`). The panic messages now name the
registry entries. `python3 scripts/book_registry.py --check`: 38 of 38 lists current; `python3 -m unittest
scripts/tests/test_book_registry.py`: 14 passed.

Names: no third-party game name is in a new label. Six monster book titles hold a product-identity term of
`scripts/pi_scrub.py`'s list (Andoran 2, Golarion 2, Qadira, Katapesh). The registry holds no neutral title for any
book; its neutral form for such a book is the code (`rule_set_variant`: `Asol`, `Abof`, `Goog`, `Qgtte`). So
ASoL, ABOF, DUNG, GOOG and QGTTE serve their code as the label and display name; Dark Markets (an id with no term)
serves the id's words, `Dark Markets`. Lead decision under the away rule; for todd-review.

### The missing description (Horns of Naraga)

`converted_prose::rule_id_for` gains a last step, `id_by_label_in_book`: the one non-`#` rule of the row's own book
and kind whose label is the key (a label two rules of the book share resolves to neither), built once per process.
Unit test, red first (`r3-cp-red.log`: `left: None`), then green: `converted_prose::tests::
a_record_under_a_neutral_id_is_found_by_its_label_in_the_book`; `rules_core::converted_prose::` 8 passed
(`r4-cp-green.log`). The description test then read (`r5-desc.log`) UE 598 (597 pinned) and UC 105 (104): UC's row
is Throwing Shield, the book's own record `special_quality_throwing_shield_shield` (`uc_equipmods.lst:47`). Pins
moved: UE 597 -> 598, UC 104 -> 105, total 7094 -> 7097 (`r11-desc.log`'s `left`; the third row is in a book with
no per-book pin, not attributed by key).

### Runs

Code commit 6e19e4f507 holds the above; the class and Market pins below are in this receipt's commit.

| run | command (after `scripts/run_tests.sh --`) | result |
|---|---|---|
| r1 | `cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml --bin codex-desktop -- monster_catalog::` | 26 passed, 1 failed (the page test; fixed, r2) |
| r2 | `... --bin codex-desktop -- monster_catalog::tests::every_row` | 1 passed |
| r3, r4 | `cargo test --locked -p codex --lib -- rules_core::converted_prose::` | red first, then 8 passed |
| r10 | `cargo test --locked --no-fail-fast -p codex --lib -- rules_core::converted_prose:: rules_core::class_feature_pool_catalog:: rules_core::damage_total:: rules_core::race_resolver:: rules_core::pilot_compute::class_feature_grant_consumer::` (the root callers of `converted_prose`, `grep -rln "converted_prose::" src`) | 180 passed, 2 ignored |
| r6 | `... --no-fail-fast ... --bin codex-desktop -- monster_catalog:: companion_catalog:: companion_pool_catalog:: equipment_catalog:: spell_catalog:: feat_catalog:: class_catalog:: class_catalog_generic:: race_catalog:: intelligent_item_catalog:: reference_library_catalog:: corpus_ingest_diagnostic:: character_hub::` (fast tests, on the code of 6e19e4f507 less the class and Market pins) | 798 passed, 5 failed, 115 ignored (7170.8 s); the 5 below, each green after its fix in r14/r15 |
| r5, r11, r12 | `... --bin codex-desktop -- --include-ignored --exact equipment_catalog::tests::description_coverage_is_pinned_per_book` | r5 UE 598, UC 105; r11 total 7097 (7094 pinned); r12 1 passed |
| r13, r14 | the 4 red class tests, then `... -- class_catalog:: class_catalog_generic:: character_hub::tests::worn_vs_carried_every_market_row_resolves_on_the_sheet_corpus` | r14: 14 passed, 1 failed (Market row, fixed in r15) |
| r15 | `... -- --exact character_hub::tests::worn_vs_carried_every_market_row_resolves_on_the_sheet_corpus` | 1 passed |
| r16 | `... -- equipment_catalog::` (on the final desktop code) | 13 passed, 24 ignored |
| r7 | `node scripts/run-tests.mjs MonsterCatalogScreen CompanionCatalogScreen` (in `apps/desktop`) | 2 of 2 files pass |
| r8 | `npm run typecheck` (in `apps/desktop`) | rc 0 |

Counts: `grep -E 'test result' slow6/r<N>.log`; r6 per test: `grep -E '^test .* \.\.\. (ok|FAILED)$' slow6/r6-desk-fast.log`.

r6 found five more fast tests red that the panic had hidden, all pins of the big join's books, fixed from their
own output:

- `class_catalog::tests::catalog_contains_all_eleven_classes_and_expected_counts`: rows 1864 -> 2172.
- `class_catalog_generic::tests::the_converted_package_carries_every_conventional_class_record`: 130 -> 164;
  `generic_catalog_entries_cover_every_class_with_no_overlap_into_crb_pu_names`: 118 -> 149;
  `class_family_books_end_with_crb_then_apg_and_every_shadowed_slug_is_named`: five new shadowed pairs, each a
  reprint shadowed by its newer printing (the supersession ruling; dates from `registry.book_source_dates`):
  arcane_trickster (undead_slayers_handbook 2014-04 over core_rulebook 2009-08; `ush_classes.lst:53` carries CRB's
  `SOURCEPAGE:p.376`), lion_blade (inner_sea_intrigue over taldor_echoes_of_glory), student_of_war and `_lst_279`
  (adventurers_guide over seekers_of_secrets), `_lst_397` (adventurers_guide over andoran_spirit_of_liberty);
  distinct slugs 127 -> 156 (164 records less 8 shadowed pairs).
- `character_hub::tests::worn_vs_carried_every_market_row_resolves_on_the_sheet_corpus`: Fate-Reader's Lenses
  (`hh_equip.lst:16`) is served from its gap row and sheet rule and has no corpus record: harrow_handbook's book.json
  lists it under `kinds.equipment.excluded` as left to the whole-tree generators, which have not made it. Named in
  the test's list with that reason; the missing corpus record is a todo, not fixed.

Other checks: `python3 scripts/test_inventory.py check` ok (1452 units = 1452 rows); `python3 scripts/book_counts.py
--pins-only --check` rc 0 (pins 14, stale 0); `python3 scripts/book_registry.py --check` 38 of 38;
`python3 scripts/package_name_guard.py --baseline scripts/package_name_guard_baseline.json` PASS (it failed first at
string_or_data 0 -> 13: twelve moved history comments citing packages and round 5's mapping-table `rows_added` `by`;
the citations are dropped).

### Not run, not green

- r6 is not rerun whole on the final code: its 5 red tests were rerun alone (r14, r15) after their pins moved, and the only files changed after r6's build are those pins and `equipment_catalog.rs`'s total pin (r12, r16).
- The PR check's slow tier, and the root crate beyond the five modules above. The book.json files most tests read
  changed only in their `registry` (`python3 scripts/affected_tests.py` widens on them); the generated blocks render
  byte for byte as before except the five new lists, so no wider run was made here.
- Equipment, spell and feat screen labels (the sweep table): not added, on the todo list.

## Land, fix round 7: root fast tests (CODEX-213)

Tree `.worktrees/stc50-big`, branch `stc50/big-join`, from 539d78a546. Logs in
`/tmp/claude-1000/s/494601503006/scratchpad/slow7/` (`r<N>-*.log`; `monster_triples.py`, `redact.py`,
`recount_license.py`). Every run local, through `scripts/run_tests.sh` (no guest configured),
`CARGO_TARGET_DIR=$HOME/cargo-target/stc50-big`; the reruns after the fixes in `$HOME/cargo-target/stc50-big-r7` (same
tree, deleted after), because r2 held the first build folder's lock. Race rules D-2: no full suite, no wide `verify.sh`.
`python3 scripts/affected_tests.py --base origin/develop` was stopped at 120 s with no output.

Which root fast tests had run green on this branch after the join: from rounds 4 to 6, only the slow rows (round 4,
98 of 98, its Runs table), five `rules_core` modules (round 6 r10) and the desktop catalogs. The rest of the `codex` lib, every root
integration target and `codex-ingest` had not run.

### Runs

| run | head | command (after `scripts/run_tests.sh --`) | result |
|---|---|---|---|
| r1 | 539d78a546 | `cargo test --locked --no-fail-fast -p codex --lib -- rules_core::` | 3372 passed, 5 failed, 54 ignored, 113 filtered out (642 s) |
| r2 | 539d78a546 | `cargo test --locked --no-fail-fast -p codex-ingest` | 1343 passed, 0 failed, 22 ignored in 81 targets; stopped at the time box, 98 of 125 integration targets not reached (below) |
| r3 | 539d78a546 | `cargo test --locked --no-fail-fast -p codex --test <the 10 root targets>` (character_records, class_features, both class_level_progression, class_levels, corpus_catalogs, race_rules, source_audits, both rules_catalog_*) | 3684 passed, 3 failed, 28 ignored |
| r4 | the fixes | `cargo test --locked --no-fail-fast -p codex --lib --test corpus_catalogs --test source_audits -- <the 8 red tests' modules> rules_core::body_slots::` | lib 64 passed, 1 failed (the monster digest, as expected); corpus_catalogs 8 passed; source_audits 5 passed |
| r5 | 16f6d3804f | `cargo test --locked --no-fail-fast -p codex --lib -- rules_core::rules_catalog::monster_chassis:: rules_core::rules_catalog::control_tests::` | 11 passed |
| r6 | 16f6d3804f | `cargo run --locked --quiet -p codex-ingest --bin sheet_rule_convert -- --check` | verdict PASS, rc 0, no file changed |

Counts: `grep -h '^test result' slow7/r<N>-*.log | awk '{p+=$4; f+=$6; i+=$8} END{print p, f, i}'`. Every root lib
test that reads the records the brief names is under `rules_core::` (a grep of each module for class, prestige,
archetype, feat, trait, spell, bloodline, equipment, monster, companion, book-list words matched all but 3 small
modules), so r1 is one filter. Round 6's suspect is not stale: `generic_class_chassis` 12 of 12 and `class_census` 30
of 30 fast tests pass in r1 (`grep -cE '^test rules_core::pilot_compute::generic_class_chassis::.* ok$' r1-lib-rules_core.log`).

### Red, and fixed (commit 16f6d3804f)

- `rules_catalog::control_tests::every_package_table_and_view_has_a_catalog_replacement`: 87 tables with no catalog
  replacement, the monster (35 books x 2), companion (8 x 2) and companion class (1) tables of the joined books. The
  `REPLACED` list was a hand list beside the generated package registration. Fixed at the source: three new lists of
  `scripts/book_registry.py` (`monster_data_replaced`, `companion_data_replaced`, `companion_classes_replaced`), the
  same `needs` as their `*_package` lists, so `--join` gives a new book its rows; 44 `book.json` registry entries take
  the `at` of the book's `*_package` entry. Test, red first (KeyError), then green:
  `test_join_registers_the_monster_and_companion_tables_a_transcriber_wrote` (`python3 -m unittest
  scripts/tests/test_book_registry.py`: 14 passed). `book_registry.py --check`: 41 of 41 lists current.
- `rules_catalog::monster_chassis::tests::widening_the_facet_vocabulary_does_not_reclassify_any_existing_record`: a
  pin. 3806 -> 4116, and the digest 0x874e04c147eebb76 -> 0x85e9052e1a70f825 (r4's `left`). Additions only: the
  (book, key, facet) triples of every `MONSTER_ABILITIES.json`, origin/develop (4bdd36822f) against HEAD, 3806 and
  4116, 0 removed, 310 added in 27 books (`python3 slow7/monster_triples.py origin/develop HEAD`).
- `rules_catalog::companion_chassis::tests::companion_class_record_generalizes_to_its_three_real_consumers`:
  `legacy_of_dragons` is a fourth consumer (`lod_classes_companion` lines 7 and 10: Drake Companion HD 12, max level
  20, and a bare level row granting CMB Output). The test now asserts its two rows and names it.
- `derived_evaluator_fixture_check::companion_skill_seam_tests::every_registered_skill_ability_diff_bonus_states_the_same_formula_and_skills`:
  the giant wasp familiar states `BONUS:SKILL|Fly,Swim|DEX-STR` (`dtt_races_companion.lst:11`, oracle at the pin), so
  the zero-variance claim holds for the formula, not for the skills. The test names that one row. The evaluator was
  already generic (`find` by the row's own skills).
- `trait_pool::tests::every_live_trait_record_gets_the_same_pool_from_the_converted_package`: 18 blood_of_the_moon
  traits, `TYPE:Trait.RaceTrait.Skinwalker Race Trait.SpecialQuality` (`botm_abilities.lst:15`). The converter's pool
  (`Skinwalker Race Trait`) is right. The test's oracle took the whole rest of the chain, so it now takes the one
  segment after the prefix. The other 1787 records agreed before (r1's message: `18 of 1805 records disagree`),
  so none of them has a dot after its pool.
- `corpus_catalogs::class_feature_corpus_keys_unique`: a duplicate (book, key) in arcane_anthology. The class-less
  copy `class_feature/codex_named_unit_..._lst_35/codex_named_unit_..._lst_35.json` (J3, 45683ca482) was left behind
  when the land wrote the record again under `class_feature/fighter/` (e9ba63ab56). `book.json` already counted 75
  held, which is what is now on disk. The stale copy was removed. The generators write and never remove a record
  whose path moved: a todo, not fixed here.
- `corpus_catalogs::corpus_license_counts_match_records_on_disk::every_owned_books_stated_redaction_count_equals_the_redactions_on_disk`:
  12 books' `LICENSE.json` `records_redacted` were stale against their folders (the generators wrote redacted records
  after the lane recount), plus arcane_anthology after the removal. Both predicates (the test's and `book_lane.py`'s)
  give the same count in every book (`python3 slow7/redact.py`). `book_lane.py run` would remake records (it rewrote
  templates and added a todo with no lane binary on PATH), so it was reverted. Instead `slow7/recount_license.py`
  calls `book_lane.py`'s own `records` and `write_license` for the 13 books, and only the counts and the note's
  quoted counts change.
- `source_audits::shipping_source_has_no_stubs_audit::no_zero_tolerance_forbidden_tokens_in_shipping_source`: two
  comments with the word the audit forbids (`spell_catalog.rs:2456`, 32f8ba7e23; `body_slots.rs:804`, acb7577f25).
  Reworded.

Other checks on 16f6d3804f: `python3 scripts/book_counts.py --pins-only --check` rc 0 (pins 14, stale 0);
`python3 scripts/test_inventory.py check` ok (1452 units = 1452 rows); `python3 scripts/package_name_guard.py
--baseline scripts/package_name_guard_baseline.json` PASS.

### r2: codex-ingest, not finished

`codex-ingest` lib: 853 passed, 0 failed, 12 ignored (4756.8 s). With the 54 `src/bin` unit-test targets and the 26
integration targets that finished, 81 results: 1343 passed, 0 failed, 22 ignored (`grep -h '^test result'
r2-ingest.log | awk '{p+=$4; f+=$6; i+=$8} END{print NR, p, f, i}'`). 27 of the 125 integration targets started
(`grep -oE 'Running tests/[a-z0-9_]+\.rs' r2-ingest.log | sort -u | wc -l`). The time box ran out, so
`equipment_sets_pcg_population::equipment_sets_default_round_trips_every_pcg_fixture` was stopped after 58 min with no
result. Cargo then went on to two more targets (both green), and r2 was stopped. The pcg import tests are slow here: the lib's three `pcg_import::fixtures_tests` that take 10 to 14 min
in PR check run of #462 (`root462b.log`, opt-level 1) took about 80 min, and the round-trip test about 5 min there.
The box was loaded (load average 9 to 16), so this is not attributed to the join; the PR check will show it.
r2 ran on 539d78a546's code. The book.json and LICENSE.json edits above landed in the tree while it ran. They add
registry keys and change two counts. No ingest test reads them by name: `grep -rn 'records_redacted\|_replaced'
crates/codex-ingest` finds the writers of the counts (`gen_book_cache.rs`, `sf_corpus.rs`) and the word in three
test names, nothing that reads a LICENSE count or a new registry key.

### Not run, not green

- 98 `codex-ingest` integration targets r2 did not reach (`comm -23 slow7/ingest_targets.txt slow7/ingest_ran.txt`,
  in alphabetical order from `feat_*`), and `equipment_sets_pcg_population` (stopped). They are left to the PR check.
- The root lib tests outside `rules_core::` (113: `campaign`, `saved_character`, `homebrew_authoring`, `support`) and
  the unit tests of the root `src/bin/*` targets: they read no book record. They are the PR check's.
- r1 and r3 are not rerun whole after the fixes. r4 and r5 reran the failed tests' modules. The files changed after
  r1 and r3 are those tests, the registry lists, 13 LICENSE counts and one removed record.

## Land, fix round 8: ahead of the check (CODEX-213)

Tree `.worktrees/stc50-big`, branch `stc50/big-join`, from 542b463a01, while the check of #463 ran on that head (run
51807724546). Logs in `/tmp/claude-1000/s/494601503006/scratchpad/slow8/`. Every cargo run local, through
`scripts/run_tests.sh` (`RUN_TESTS_GUESTS` empty), at most 3 cargo processes, host load average 9 to 11. Race rules
D-2: no full suite, no wide `verify.sh`. Not pushed.

### Part A: the 98 `codex-ingest` targets round 7 did not reach

The list: `comm -23 slow7/ingest_targets.txt slow7/ingest_ran.txt` (98, `slow8/unreached.txt`). Four of them hold
only slow-tier tests (`sheet_rule_gated_fact_grants` 2, `sheet_rule_link_repair` 4,
`sheet_rule_natural_attack_suffix_collision` 2, `sheet_rule_weapon_selectors` 6: `grep -c '#\[test\]'` equals
`grep -c 'ignore = "slow"'` in each file and the rows of `scripts/slow-tier.tsv`), so a plain `cargo test` runs none of
them; they were left out. `sheet_rule_convert_gate` (37 tests, 22 slow) was run for its 15 others. 94 targets
(`slow8/a_targets.txt`).

| run | head | command (after `scripts/run_tests.sh --`) | result |
|---|---|---|---|
| a1 | 542b463a01 | `cargo test --locked --no-fail-fast -p codex-ingest --test <the 94 targets>` | 94 targets, 666 passed, 1 failed, 49 ignored; rc 101 (8111 s) |
| a3 | 542b463a01 (+ the a2 test edit, not in a3's targets) | the same, the 39 targets after `rules_core_pilot_compute_corpus_via_converter`, own build folder (deleted after) | 39 targets, 201 passed, 0 failed, 22 ignored; rc 0 |
| a2 | the fix | `cargo test --locked --no-fail-fast -p codex-ingest --test racial_trait_prose_from_converted_package` | 4 passed, 0 failed |

Counts: `grep -h '^test result' slow8/<log> | awk '{p+=$4; f+=$6; i+=$8} END{print NR, p, f, i}'`; targets reached:
`grep -oE 'Running tests/[a-z0-9_]+\.rs' slow8/a1-ingest.log | sort -u | wc -l` (94). a3 was started beside a1 while
a1 sat in one long test; a1 then ran those 39 targets too, green both times.

One red, fixed:

- `racial_trait_prose_from_converted_package::every_racial_trait_renders_the_same_sentence_from_the_converted_package`:
  1 of 919 records. `beastiary` `Orc ~ Weapon Familiarity` renders "Orcs and half-orcs are proficient with ..."
  through the converted package, and the oracle (the record's own book's `DESC`) "Orcs are always proficient with
  ...". Cause: a joined book. `orcs_of_golarion`'s `Orc ~ Weapon Familiarity.MOD` (`oog_abilities.lst:7`,
  `DESC:.CLEAR` then its own `DESC`, oracle at the pin) is now in the converted record's `closure_rows`
  (`data/sheet_rules/bestiary/race_trait/orc_weapon_familiarity.json`, from 58d266a601), and the converter applies
  another book's `.MOD` row by design (`closure.rs`, `a_mod_row_the_shipped_list_already_holds_is_read_once`: "A
  `.MOD` row the shipped list does not hold (another book's printing of the same item) still applies"). The oracle
  reads only the record's own book, so this is not a converter or renderer defect. The test now names that one
  record with the words it must render; every other record is held to the oracle as before, and the count stays
  919. Not covered: the corpus record's stored `description` keeps the old words (it is the fallback the live path
  serves when there is no package), and the converted words hold for every character, whatever books are in play.

Also: `rules_core_pilot_compute_corpus_via_converter::...::every_catalog_feat_moves_both_compute_paths_identically`
took 5499.55 s here (its target's `finished in`, `slow8/a1-ingest.log`), against about 38 min in the slower #462
check run (`grep -n every_catalog_feat_moves scratchpad/root462b.log`: "running for over 60 seconds" at 10:59:30, `ok`
at 11:37:08). Feat records under `data/corpus/*/feat`: 2009 on origin/develop, 2661 here (`git ls-tree -r
--name-only <ref> data/corpus | awk -F/ '$4=="feat" && /\.json$/ && !/LICENSE|book\.json|_parity/' | wc -l`), a
proxy for the test's population, not its count.

### Part B: is the PCG import slower with the 93 books?

No. A throwaway integration test (`slow8/zz_r8_timing_probe.rs`, not committed) loads the catalog and times
`pcg_import::map::convert` per file over the PR check's fixture set: the 13 repo eqm fixtures and
`PCGEN_REPO_DIR=scratchpad/land3/pcgen-ci` (the CI cone's `code/testsuite/PCGfiles`, 42 files, plus `data/zen_test/Dex3.pcg`
through its `data` link: 56 files). Built in each tree with its own build folder (origin/develop 4bdd36822f in a
scratch worktree), then the two binaries run at the same time on this host, so the load is shared.

| head | catalog load | 56 files, total convert | per file, develop over branch |
|---|---|---|---|
| origin/develop 4bdd36822f | 0.557 s | 945.493 s | |
| 542b463a01 | 0.548 s | 608.694 s | 1.10 to 2.42 (54 files over 0.05 s; the 2 refused files 0 s) |

Commands: `grep 'TIMING total\|TIMING catalog' slow8/p1-*.log`; the ratios: `join <(awk '/^TIMING/ && NF>3{print $2,
$3}' slow8/p1-big.log | sort) <(awk '/^TIMING/ && NF>3{print $2, $3}' slow8/p1-dev.log | sort) | awk '$2>0.05{r=$3/$2;
...}'`. Same outputs: the (selections, report lines) digest of every file is identical in both trees (`diff` of the
two logs with the time column blanked: empty). Every file is faster here: the `FactGranted` index of round 2 is on
this branch and not on develop (`grep -c FactGranted src/rules_core/sheet_rule.rs` 5; `git show
origin/develop:src/rules_core/sheet_rule.rs | grep -c FactGranted` 0), and it outweighs the joined books. The slowest
files here: `35e_L7-3(fighter-cleric-dwarf).pcg` 100.0 s, `pf_Rogue.pcg` 96.1 s, `pf_goldielocks.pcg` 61.8 s. No
profile was taken (the branch is not slower) and nothing was changed.

Why round 7 saw 80 min and 58+ min: the tests walk `$PCGEN_REPO_DIR`, default `~/workspace/repos/pcgen`, the full
clone. It holds 52 `.pcg` (`find ~/workspace/repos/pcgen -name '*.pcg' -not -path './.git/*' | wc -l`), the CI cone 42
(`find -L scratchpad/land3/pcgen-ci/code -name '*.pcg' | wc -l`). The extra ones include `characters/Everything.pcg`
twice (also under `build/install/pcgen/characters/`): on this branch it gave no result in 1459 s (`slow8/p2-big-extra.log`:
the probe's 1500 s limit less the catalog and `CodeMonkey.pcg`, 40.4 s). Each fixture test converts it twice, so the
local runs are not the PR check's population. Round 7's comparison with #462 was across those two populations.

### The job time limit

`.github/workflows/pr-tests.yml` sets no `timeout-minutes` (`grep -c timeout-minutes` 0), so each job has GitHub's
default of 360 min. The root job runs the core tests, packs-full and the root slow tier in one job. #462's two runs:

| #462 run | core tests | slow tier | root job |
|---|---|---|---|
| last (run 51616078663) | 91 min | 105 min | 200 min |
| earlier (`scratchpad/root462b.log`) | 134 min (09:27:09 to 11:41:26) | 170 min (11:42:10 to 14:32:08) | 307 min |

Commands: `gh api repos/electricm0nk/codex/actions/jobs/159540560473 --jq '.steps[]|[.name,
(((.completed_at|fromdate)-(.started_at|fromdate))/60|floor)]|@tsv'`; `gh pr view 462 --json statusCheckRollup`
for the jobs (desktop slow part 2: 230 min, the longest); `awk '/##\[group\]Run cargo test --locked
--workspace/{a=$1} /##\[group\]Run bash scripts\/verify/{b=$1} /##\[group\]Run python3 scripts\/slow_tier/{c=$1}
END{print a, b, c, $1}' root462b.log` for the earlier run. The slow tier alone cannot reach 360 min on those
figures, but the root job can: on the slower runner it had 53 min to spare, and #463 adds the joined books' tests to
the core step. An estimate, not a measure: #463's root job started 15:34:13Z and is stopped at 21:34:13Z if it is
not done.

## Pull request #463, fix round 1 (CODEX-213)

Tree `.worktrees/stc50-big`, branch `stc50/big-join`, from c13695d7df (round 8, not pushed until now). The check on
542b463a01 (run 51807724546): `Test root workspace` red on one test (fixed in c13695d7df), `Test desktop (shell and
frontend)` red in `tests/market_price_census.rs`, both slow-tier parts green, Pack A green
(`gh pr view 463 --json statusCheckRollup`). Logs in `/tmp/claude-1000/s/494601503006/scratchpad/pr463r1/`. Code and
data commit 54ffa1b672. Race rules D-2: no slow tier, no wide `verify.sh`.

### The 54 unpriced Market rows

The list: the census's own panic line (`sed -n 5823p scratchpad/d463.log`, 54 keys, `pr463r1/keys.json`). Each key's
PCGen row was read at the pin (`pr463r1/lst-rows.txt`, from each record's `source.path` and `source.line`), and a
temporary trace in `settle_equipment_prices` (restored, `git diff` empty after) gave the converter's verdict per key
(`pr463r1/settle-dbg.log`). `settle_equipment_prices -- --check` before any change: 0 files (`pr463r1/settle-check.log`),
so no earlier settle was missing.

- **A cost the import lost, fixed at the source (1).** Korrigan Club (ironfang_invasion ap116): its `.COPY=` row
  states only `EQMOD:Material ~ Wood`; the next row, `Korrigan Club.MOD` (`ap116_equip.lst:9`), adds the enhancement
  cost, +1 and thundering. The converter price read only the cited row. `PriceContext::converter_price` now adds the
  `EQMOD`s of every `<identity>.MOD` row in the held books' equipment files (`Oracle::mod_rows`, which
  `mod_weights` now reads too). Test first: `a_held_books_mod_row_adds_its_eqmods_to_the_price` failed with
  `Priced(0.0)` against `Priced(5100.0)`, then passed. Korrigan Club: none -> 13,400 gp. The same walk over the corpus
  finds no other unpriced record with such a row in its own file (`pr463r1/` python walk: 1 hit); the settle priced 1
  record by the converter and 2 table rows (`pr463r1/settle.log`).
- **A cost the converter cannot sum, cited (1).** Rabbit's Blade (harrow_handbook) prices itself through a broken
  condition (`BONUS:ITEMCOST|TYPE.WEAPON|-BASECOST*.25`, `formula_not_evaluated`); d20pfsrd's page states 22,307 gp,
  added to `data/price_overrides/d20pfsrd-prices.json` and applied by the settle (`priced_by_d20pfsrd_list: 1`).
- **Listed in `price-unknown.json` (52),** each with its PCGen row in the reason and the d20pfsrd site search (and the
  page, where one names the item) in `tried`: 33 artifacts (TYPE Artifact, or an artifact by its d20pfsrd page; no page
  read states a price: `grep -c 'Price [0-9]'` 0 on each, `pr463r1/artifact-pages.json`); 2 weapon-mode twins whose
  price is on the shield row (Klar (as a Weapon), Madu (Shield Bash), as `War-Shield (Dwarven/as Weapon)` on develop);
  1 attack form (Shieldbash (Buckler), as `Shieldbash (Light)`); 2 that d20pfsrd lists at '—' (Sling (Stiched),
  Throwing Arrow Cord); 5 `.COPY=` rows of a COST:0 base and 4 COST:0 rows (improvised objects, a focus, dice, a cursed
  tome); 3 rows with no COST token; 2 rows priced only through eqmods the converter does not evaluate. Shapes:
  `python3` over the 52 new rows of `price-unknown.json` by reason prefix. File: 562 -> 614 rows
  (`git show <ref>:data/price_overrides/price-unknown.json | python3 -c 'import json,sys; print(len(json.load(sys.stdin)))'`).
  Searches: `pr463r1/tools/search.py` (`https://www.d20pfsrd.com/?s=<key>`, results in `pr463r1/search.json`).
  Pages of another publisher were not cited.

**Not closed: two rows whose PCGen row does state a price.** Radiance (wrath_of_the_righteous ap73: a +1 cold iron
longsword with `Legendary Item`) and Warden's Cudgel (faiths_and_philosophies: `Enhancement Cost|9850`, +1, greenwood)
are priced by PCGen through eqmods whose `ITEMCOST` chains carry a prerequisite the converter does not evaluate
(`itemcost_prerequisite_not_evaluated`), and the d20pfsrd site search names no page for either. They are listed with
that reason, as develop lists the same shape (Blade of the Willing Martyr, Stake of the Righteous). Evaluating those
prerequisites is a converter change beyond this round: todo.

After the settle: `gen_settled_corpus` (162 bundles, drifted 0), `rules_tables_package --write` and `--check` (693
tables, PASS), and `sheet_rule_convert --one` for the two repriced records, each equal to its file on disk
(`pr463r1/one-*.log`; sheet rules carry no price). The full `sheet_rule_convert --check` was stopped by its 40 min
limit with no output on this loaded host (`pr463r1/src-check.log`, rc 124): not run to the end. Moved: the
`lookup:equipment_gap_rows` golden digest (the test's own printed line), `tests/fixtures/market/corpus-price-causes.json`.

### Runs (local, this tree)

| run | command | result |
|---|---|---|
| desktop | `cd apps/desktop/src-tauri && cargo test --locked --no-fail-fast` (CI env: test opt-level 1, no debuginfo; `pr463r1/tools/desktop.sh`) | 7 targets, 1755 passed, 0 failed, 285 ignored |
| typecheck | `cd apps/desktop && npm ci && npm run typecheck` | rc 0 |
| frontend | `cd apps/desktop && npm test` | 255/255 test files passed |
| root | `cargo test --locked -p codex --lib -- rules_core::rules_catalog::golden_tests:: rules_core::body_slots:: rules_core::equipment_resolver:: rules_core::equipment_record::` | 37 passed (after the digest re-pin; before: 1 failed, the digest) |
| root | `cargo test --locked -p codex --test corpus_catalogs -- equipment_modifier_price_comes_from_its_corpus_cost crb_equipment_and_spell_field_completion equipment_gap_tables` | 16 passed |
| ingest | `cargo test --locked -p codex-ingest --lib -- pcgen_import::corpus_equipment_json pcgen_import::corpus_literal_sweep pcgen_import::equipment_price_settle` | 59 passed |

Desktop counts: `grep -h '^test result' pr463r1/desktop-cargo.log | awk '{p+=$4; f+=$6; i+=$8} END{print NR, p, f, i}'`
(6 lines, 1753 passed, 0 failed, 285 ignored) plus `old_save_loads_unchanged`, which prints no summary line (2 `ok`);
targets: `grep -c 'Running ' pr463r1/desktop-cargo.log` (7). The census target: 122 passed. The desktop run started
on the tree of 54ffa1b672 less the golden digest line (a root-crate test file the desktop crate does not compile).
`scripts/run_tests.sh` was not used for it: with `RUN_TESTS_WIDE_REASON` set it still ran `affected_tests.py`, which
had used 15 min of CPU without an answer; it was stopped and the same cargo command run directly.

Slow tier part 2 of 2 on 542b463a01 ended green (`gh pr view 463 --json statusCheckRollup`), so it had no red to fix.

### Gates

`python3 scripts/test_inventory.py check`: 1452 units = 1452 rows. `python3 scripts/book_counts.py --pins-only
--check`: rc 0. `python3 scripts/book_registry.py --check`: 41 of 41 lists current. `python3
scripts/package_name_guard.py --baseline scripts/package_name_guard_baseline.json`: PASS.

### Not run, not covered

- The slow tier and the full root workspace: the PR check.
- `sheet_rule_convert --check` over the whole package (stopped at its time limit, above).
- The census proves each Market row is priced or listed; it does not prove a listed reason true. The reasons rest on
  the PCGen rows read and the d20pfsrd lookups named in `tried`; a site search that names no page is not proof that
  no page exists.
