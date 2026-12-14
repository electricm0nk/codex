# STC-47 batch 3: the one full run (run 3)

Branch `stc47/batch1`, head before this run `76c2fb569b` (packets P1-P7, the middle merge, the chain, the re-pins).
Rulings: `decisions.md` §7.10, §7.11, lead rulings D-41 to D-44. This run fixed nothing and re-pinned nothing.

Logs (outside the repo), under `/home/ubuntu/cargo-target/stc47-handoff/batch3/`: `integ3/` (comparison run,
classify, failure lists, the desktop suites run, door usage before and after), `parity-out/` (the dumps),
`verify-full.log` and `verify-logs/` (the full run and its stage logs), retro events in `retro/integrator.jsonl`.

## 1. The comparison run and the difference count

One door call ran both comparison tests on guest `test-01` (`integ3/parity.sh`, 1089 s, result file
`20261212T045117Z-1909920`). The door passes no environment to a guest, so the command set
`CODEX_OPERATOR_PCG=/nonexistent/operator.pcg`, sourced `scripts/fetch-pcgen-oracle.sh --check` (OK at `7f818006e3`
on the guest), wrote `PCG_PARITY_OUT` in a temporary folder there, and sent the dump back on stdout as a base64 tar,
unpacked into `parity-out/{root,desktop}`. Commands, as in run 2:

- root: `cargo test --locked --no-fail-fast -p codex-ingest --test pcg_import_parity`
- desktop: `cargo test --locked --no-fail-fast --manifest-path apps/desktop/src-tauri/Cargo.toml --bin codex-desktop -- --include-ignored pcg_import_parity_desktop_`

Both failed only on list drift and stale ledger rows. Root: 114 listed rows gone, 10 new. Desktop: 467 gone, 40
new, 23 stale ruled ledger rows, and "1113 differences, below the committed 1217"
(`awk '{sub(/:.*/,""); print}'` over each section of `integ3/parity-tests.log`, then `sort | uniq -c`).

Lists remade as in runs 1 and 2. Sheet: every `<build>.differences.tsv` of the desktop dump, `LC_ALL=C sort`, under
the header. Import: the root dump's `differences-import.tsv`. Run 2's method reproduces its own committed sheet list
from its dump, less its 137 ruled rows (`comm -3`: 137 dump-only, 0 committed-only).

| | after run 2 | after run 3 | command |
|---|---|---|---|
| sheet list | 961 | 534 | `awk 'NR>1&&NF' tests/fixtures/pcg_characters/differences-sheet.tsv \| awk 'END{print NR}'` |
| import list | 256 | 152 | same on `differences-import.tsv` |
| `difference-count.txt` | 1217 | 686 | `cat tests/fixtures/pcg_characters/difference-count.txt` |

Sheet: 961 - 467 + 40 = 534. Import: 256 - 114 + 10 = 152. Start of the package: 10298; after run 1: 2290.

**Ruled rows.** `ruled_rows.py --table <new table>` made 0 new ledger rows and dropped none. Checked by running it
first into a copy of the ledgers: `comm -23` of the old and new ledger is 0 rows for both files
(`explained_desktop.tsv` 168 rows, `explained.tsv` 12). Afterwards `ruled_rows.py --check` exits 0.
**23 stale ledger rows were removed by hand** from `explained_desktop.tsv` (168 -> 145 data rows). They are the
gate's own "stale ruled row (covers no difference)" list, matched on build, field, pcgen and codex by awk. All 23 are
two-weapon rows (CRB Two-Weapon Fighting, answer 1). P6's reader for the two-weapon iteratives (`70c55d399d`) makes
these fields equal now (vigilante: 188 fields compared in run 2 and in run 3, 187 equal now). `ruled_rows.py` keeps
every ledger row the table does not measure again, so it cannot see a stale row. That is a gap in the script; it is
logged as a retro incident and was not fixed here.

**Rows that look ruled but are not matched by their ruling's `fields` pattern** (listed, not edited):
`pf_Paladin weapon.stake_thrown_wood.damage 1d4 / 1d4+4` (thrown-weapon-line; the pattern needs `_thrown.damage`)
and `ninja weapon.shuriken.damage 1d2 / 1d2+2` (weapon-damage-ability). The owner is
`scripts/oracle_harness/pcg_import_parity/ruled_rows.tsv`.

**Table and owner map** (`e0.3/classify.py --prior <run-2 table>`). Two edits to `classify.py`:
(a) a gear line whose item name *starts* with `natural_` is a natural attack (`gear.natural_primary_wing@equipped`
and `..._slap_tail`, 4 goldielocks import rows; before this, 2 rows had no name and the 2 weight rows were counted as
gear weight). (b) The drone file now imports onto its mechanic (`a984f151ae`), so it has no `import` row. Its 59
rows (every Codex side `absent`) are named `drone-values-not-on-the-import` (card E4.13l2), not
`drone-file-refused`. Without edit (b), 43 of the 59 kept the old name only through `--prior`, and 16 took unrelated
names. Nine mechanisms with no row left were deleted from `mechanisms.tsv`, among them `drone-file-refused`,
`combat-maneuver-totals`, `armour-class-misc-part`, `armour-class-total-unattributed`,
`class-granted-proficiency-feats`, `dragon-disciple-ability-boost`, `special-ability-row-not-read` and
`weapon-line-parts-no-engine-row`. One prior row changed its name: `weapon-attack-total` -> `firearm-attack`
(`integ3/disagree.tsv`). It kept `weapon-attack-total` because the owner map has no `firearm-attack`.
`check_difference_table.py ... --counts` -> `686 rows, 37 mechanisms, 17 cards: OK`. `populations.tsv` was remade
with `integ3/pop.py`, which reproduces run 2's committed file from run 2's table byte for byte. Its rows sum to 686.
`mechanism-counts.txt` was remade by the awk in its header (686 over 37). Commit `c7cb0a0068`.

Per mechanism: `after-run-3-mechanism-counts.tsv` (the awk is in its header). Largest moves:

- creature-race-not-on-the-sheet 198 -> 111
- item-spell-numbers 113 -> 35
- feat-target-not-resolved 74 -> 4
- per-spell-numbers 92 -> 41
- weapon-damage-ability 32 -> 5
- worn-item-skill-bonus 26 -> 3
- weapon-line-parts 23 -> 0
- class-spell-not-imported 22 -> 2
- combat-maneuver-totals 13 -> 0

Grew: natural-attack-as-a-gear-line 3 -> 9, armour-class-dexterity-part 4 -> 6, spell-only-codex-holds 4 -> 6.

50 rows of the new table are not in the run-2 table by (character, value, pcgen, codex). The awk is run 2's, with
the base `76c2fb569b`. By mechanism: creature race 17, natural attack 8, weapon-with-no-codex-row 7,
weapon-attack-total 5, casting-total 4, and 2 each for worn-item skill, spell-only, skill parts and AC Dex part.

## 2. The full run

The door ran `bash scripts/verify.sh --local --full`, which is what `scripts/verify.sh --full` itself execs through
the door. The only additions were `VERIFY_LOG_DIR` in a temporary folder and the stage logs streamed back as a base64
tar (`integ3/verify.sh`). `RUN_TESTS_GUESTS` was not set. Result: `RESULT: FAIL`, `VERIFY EXIT=1`, 53 stages, 48
passed and 5 failed (`grep -E '^    (PASS|FAIL)' integ3/verify-text.log | awk '{print $1}' | sort | uniq -c`).
No stage returned 75 and there was no slot wait.

**Where it ran.** The whole run is one door call, so all 53 stages ran on guest `test-01` and none ran here. It took
20229 s (result file `20261212T051334Z-1948497`, `seconds`), against 25624 s for run 2, all on this box.
`scripts/run_tests.sh --usage` before the run showed runs on a guest 760 (test-01 529, test-02 231) and runs local
411. After: guest 762 (test-01 531), local 411, and every local-reason count unchanged (`local: guest free: 30`
before and after). So neither of this run's calls ran locally while a guest was free. The run outlived the door's
lock limit (`RUN_TESTS_LOCK_LIMIT` default 14400 s). After 4 h, the `test-01` lock reads as stale to another caller.
No other door run started in that window (results 1171 -> 1173, both mine), so no stage was cut. This is a defect
risk of the door for any full run on a guest; it is logged as a retro incident.

Seconds per stage are an estimate: the difference between successive stage log mtimes on the guest (`stat -c %Y`
over `verify-logs/`). root-lib 324, root-full 691, ingest-full 1068, desktop 1423, slow 9655, sheet-rules-check 210,
declared-pi-audit 96, corpus-sweep 85, frontend-test 85, class-census 6328. Every other stage took under 45 s.

| Failed stage | Result |
|---|---|
| `root-lib` | 4 failed (the same 4 as root-full's `unittests`) |
| `root-full` | 7071 passed across 16 suites; 5 failed in 2 suites |
| `ingest-full` | 1926 passed across 177 suites; 2 failed in 2 suites |
| `desktop` | bin unit tests 1439 passed, 4 failed, 234 ignored; integration suites not reached (`awk '/^     Running /' verify-logs/desktop.log \| awk 'END{print NR}'` -> 1) |
| `slow` | root 97 of 100, desktop 272 of 280 listed tests passed; 11 failed lines in 4 suites |

Run 2's `clippy` failure is gone (`root:0 desktop:0 ingest:0`). Baseline notes, which are not failures:
`BASELINE_CORPUS_LITERAL_RECORDS=49100 (was 48727)`, `BASELINE_FRONTEND_TEST_FILES 236 recorded, 240 measured`.

Every comparison gate passed on the new lists:

- `ingest-full`: `pcg_import_parity_every_difference_is_listed_and_the_count_only_goes_down ... ok`
- `desktop`: `pcg_import_parity_desktop_pf_goldielocks ... ok`
- `slow`: `_pf_cleric`, `_pf_rogue`, `_pf_paladin`, `_committed_characters ... ok`

**Desktop integration suites, run by themselves once** (the stage stopped early again):
`scripts/run_tests.sh -- bash -c "cd apps/desktop/src-tauri && cargo test --locked --no-fail-fast --test '*'"` on
`test-01` (log `integ3/desktop-suites.log`). 6 suites, 243 ok (`grep -c ' \.\.\. ok$'`), and 2 failed, both in
`tests/market_price_census.rs`.

## 3. Every failed test, attributed to its `Running` line, with a first guess

The failed lines come from `awk '/^     Running /{r=$2} /^test .* \.\.\. FAILED$/{print r"\t"$2}' <stage log>`. The
lists are `integ3/{root-lib,root-full,ingest-full,desktop,slow,desktop-suites}-failed.tsv` (4, 5, 2, 4, 11 and 2
lines). root-lib's 4 are counted once, under root-full.

**root-full (5: `unittests` 4, `tests/class_levels/main.rs` 1)**

| Test | Guess | Owner file | Why |
|---|---|---|---|
| `equipment_record::container_tests::ammunition_population_is_87_77_228_34`, `container_capacity_population_is_210_132_78`, `container_tag_population_is_232_files_265_rows` | moved pin as meant | `src/rules_core/equipment_record.rs` (tests) | (87,77,228,34) -> (89,78,243,38); (210,132,78) -> (221,132,89); (232,265,123) -> (243,284,126). The two newest books' equipment (`1766d2d0c5`) |
| `spellcasting::casting_block_tests::a_worn_ring_of_wizardry_doubles_the_base_slots_of_its_level` | **defect** (unsure) | `src/rules_core/pilot_compute/spellcasting.rs` / `class_casting_tables.rs` (`SPELL_CAST_MULTIPLIER_FACT`, `1d7f79b186`) | 19 vs 13. The ring now converts (`SPELLCASTMULT`, regeneration `5ad16d6c2b`). The likely cause is that the doubling is applied twice; not traced |
| `multiclass_sheet_line_details::unchained_monk_flurry_in_a_mix_reads_the_total_base_attack_bonus` | **defect** (repin-3 D4, open) | `src/rules_core/pilot_compute/multiclass_fold.rs` + `class_monk.rs` | 2 attacks, 3 expected at total BAB 6 |

**ingest-full (2)**

| Test | Guess | Owner file | Why |
|---|---|---|---|
| `feat_prerequisite_enforcement.rs::the_pre_kind_census_is_the_real_one` | moved pin as meant | that test | PREABILITY 1663 -> 1690, PRECLASS 135 -> 140: the newest books' feats (`2a70a072c2`) |
| `rules_core_equipment_record_via_converter.rs::every_live_corpus_equipment_record_carries_the_same_armour_skill_and_weapon_values_the_token_reads_produced` | **defect** (twin) | the converter (P3, Bracers of Archery as WeaponAttack lines) or the token read in `src/rules_core/equipment_record.rs` | 2 of 8152 records disagree: Bracers of Archery (Greater, Lesser). The converter path holds a weapon enhancement, the token read holds None |

**desktop (4; `unittests src/main.rs`)**

| Test | Guess | Owner file | Why |
|---|---|---|---|
| `character_hub::tests::no_required_gear_every_item_stowed_saves_and_computes` | unsure | `apps/desktop/src-tauri/src/character_hub.rs` (test) | "10, base attack, Str, Dex": 19 vs 18. This may be the class/feat AC bonuses now in CMD (middle merge `9dd3b05706`); not read |
| `corpus_ingest_diagnostic::tests::every_book_landed_in_rules_tables_is_reported` | **defect** | `apps/desktop/src-tauri/src/corpus_ingest_diagnostic.rs` | `adventurers_armory_2` and `melee_tactics_toolbox` are landed but not reported (newest-books card) |
| `sf_adapter::tests::the_frontend_starfinder_sheet_fixtures_are_the_adapters_load_responses` | moved pin, blocked by D2 | `.../starfinderSheetFixtures/SF-Envoy-3.json` | a rewrite would pin D2 |
| `sf_sheet_print::tests::sf_seed_printed_features_equal_the_features_the_converted_records_grant` | **defect** (D2, open since batch 1) | converter / `src/sf_sheet_print.rs:415` | `core:ability:skill_expertise` printed, not granted |

**slow (11 lines; root `unittests` 3, desktop `unittests` 6, `tests/market_counts.rs` 1, `tests/market_price_census.rs` 1)**

| Test | Guess | Owner file | Why |
|---|---|---|---|
| `equipment_resolver::tests::the_two_lookups_agree_on_every_catalog_key_but_the_one_pinned_collision` | moved pin, needs a disambiguation answer | `src/rules_core/equipment_resolver.rs` | new cross-book collisions (`Bolt (Acid)`, `Bolt (Alchemical Fire)`, ...) from the newest books |
| `class_facts_sheet_rules::tests::every_roster_class_prints_only_weapon_records` | moved pin as meant | that file | (302, 62) -> (306, 64): Cat-O'-Nine-Tails and Machete in the exotic pool (as in repin-3's class-facts wire) |
| `feat_skill_bonus_sheet_rules::tests::every_skill_bonus_feat_is_counted` | unsure | that file | (43,40,2,0,1) -> (43,39,2,0,2): one feat moved from "folds into a skill total" to "no skill line on the fixture" (`aquatic_combatant`, `sociable` listed) |
| `character_hub::tests::every_equipmods_row_the_picker_offers_is_recognized_by_the_attach_gate` | moved pin as meant | `character_hub.rs` (test) | 1894 -> 2014 offered rows (newest books) |
| `character_hub::tests::every_offered_modifier_row_charges_the_price_the_picker_displayed` | moved pin as meant (unsure) | same | 258 -> 356 |
| `character_hub::tests::ledger_migration_runs_on_the_adapter_load_of_a_pathfinder_character_and_no_other` | moved pin as meant | same | (3,3) -> (4,3): the seventh starter, the imported ranger (`2a6cbac905`) |
| `character_hub::tests::no_required_gear_every_market_weapon_has_an_attack_row_and_ammunition_none` | moved pin as meant | same | (480,416,64) -> (529,464,65); market weapons 480 -> 529 as in repin-3 `market_counts` |
| `character_hub::tests::worn_item_applies_a_derived_armor_reads_its_base` | moved pin as meant | same | Celestial Armor 18 -> 21: the twin of repin-3's `worn_vs_carried` 6 -> 9 (its +3 from the regeneration); the test's text "its own +3 is DEF-1" is no longer true |
| `equipment_catalog::tests::description_coverage_is_pinned_per_book` (3 binaries: desktop `unittests`, `market_counts`, `market_price_census` include the module) | unsure (coverage fell) | `apps/desktop/src-tauri/src/equipment_catalog.rs` / the regeneration | UE 586 -> 565, ISG 139 -> 136: fewer descriptions, not more |

**desktop integration suites (2; `tests/market_price_census.rs`)**: `market_prices_are_positive_or_listed`,
`market_price_census`. Guess: **defect** (repin-3 P1, open). 18 rows of the newest book have price 0. The owner is
the converter's price read (`crates/codex-ingest/src/lst_parser/equipment.rs` / the corpus generator) or a ruling.

**Count by guess (24 failed test lines, one per suite; root-lib's 4 are not counted again):**

- moved pin as meant: 11 (root-full 3, ingest 1, slow 7)
- defect: 7 (root-full 2, ingest 1, desktop 2, desktop suites 2)
- blocked pin: 1 (D2 fixture)
- unsure: 5 (desktop 1, slow 4)

Pins expected to move when these are re-pinned:

- the three container populations, the PRE-kind census, the resolver's pinned collision set, the roster weapon
  count, the equipmods and modifier-price counts, the starter count, the market weapon triple, Celestial Armor 21
- `SF-Envoy-3.json` (after D2)
- the description pins (after the drop is explained)
- `scripts/verify-baselines.env`: corpus literal records 49100, frontend test files 240

## 4. What did not run or was not checked

- The desktop stage again stopped after the bin unit tests. Its 6 integration suites ran by themselves once
  (section 2), outside verify.sh.
- Not run: `--release`, the ui-smoke run, and the operator's file. `ruled_rows.py`'s own unit test was not run by
  hand.
- I made no fix and no re-pin. The guesses come from the failure messages and `git log`; none was run on the base.
- Not read: the cause of the ring of wizardry 19, the stowed-gear 19 vs 18, which feat left the skill fold, and why
  the description coverage fell.
- The two oracle pilot parity tests passed on the guest. Repin-3 says a guest has no runnable PCGen engine and these
  tests skip there while still passing. Whether they ran or skipped was not checked (cargo hides a passing test's
  output).
- The per-stage seconds are mtime differences, an estimate.
- `creature-race-not-on-the-sheet` still names 111 rows by one cause. They were not checked row by row.
- `natural-attack-as-a-gear-line` also takes `pf_Rogue gear.2_amulet_armor_natural_of@equipped.weight` (an amulet of
  natural armor, not an attack) because of the `_natural_` substring rule. It has been named wrongly since batch 1
  and was left as is.
