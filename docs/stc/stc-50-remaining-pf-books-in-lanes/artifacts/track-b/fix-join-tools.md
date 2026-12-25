# Tool fix "join-tools": the join tools stop fighting the join

**Status: partial.** Items 1, 4, 6, 7, 8 are committed and tested. Items 2, 3, 5 are written in the tree
(`.worktrees/stc50-fix-join-tools`, uncommitted: the four `crates/codex-ingest/src/bin/` files below) and **not
tested**: the test door waited 2400 s for a cargo slot twice and ran nothing (exit 75), a third wait ran out of the
time box. What is missing is one run:
`scripts/run_tests.sh -- cargo test --locked --release -p codex-ingest --bin gen_equipment_gap_tables --bin gen_cache_feat_gap --bin gen_cache_equipment_gap --bin enrich_equipment_raw_tokens`,
then the fixed `gen_equipment_gap_tables` on this head (`git status --porcelain data/rules_tables` must print
nothing), then a commit of those four files and the section 5 lines of items 3 and 5. The two `gen_cache_*` bins gain their first
`#[test]`, so they need rows in `docs/testing/test-inventory.tsv` (`python3 scripts/test_inventory.py check` lists both
as `unlisted` in the tree), then `render` and `check`.

Tree `.worktrees/stc50-fix-join-tools`, branch `stc50/fix-join-tools` from `origin/tranche-50` at bd00293914.
Race ruling D-2: narrow tests only (no full set, no slow tier, no wide `verify.sh`). Oracle env set
(`eval "$(bash scripts/fetch-pcgen-oracle.sh --quiet)"`), `PATH=$HOME/cargo-target/stc50-lane-tool/bin:$PATH`,
`CARGO_TARGET_DIR=$HOME/cargo-target/stc50-fix-join-tools`.

## The eight items

| # | Defect | Cause | Fix | Test (red first) |
|---|---|---|---|---|
| 1 (T-11) | `book_lane.py run` drops `book.json` `registry` and re-stamps `ingested_at` of unchanged records | `run` wrote a fresh manifest; the Python ingests stamp every record they rewrite | `run` keeps every key of the old `book.json` it does not make itself (`registry`); a record that differs from its old bytes only in `ingested_at` gets its old bytes back (`keep_unchanged_stamps`) | `test_book_lane.Lane.test_a_rerun_keeps_the_registry_and_the_stamp_of_an_unchanged_record`: red on `registry` before; the stamp half red with `keep_unchanged_stamps` taken out (mutation), green after |
| 2 (T-12) | `gen_equipment_gap_tables` rewrites 7 held gap tables (weights) on every run (J1 todo; `git status --porcelain data/rules_tables \| wc -l` after a run) | `settle_equipment_prices` writes each record's PCGen weight (a `.MOD` `WT`, an eqmod `WEIGHTDIV`) into the tables; the generator kept settled prices but not settled weights | (in the tree, untested) the generator reads each corpus equipment record's `weight_lbs` by (book, key) and keeps it on the non-eqmod rows, as the settle step writes it (`settled_weights`, `keep_settled_weight`) | `settled_price_tests::a_regenerated_row_keeps_the_weight_the_settle_step_wrote` (bin test) |
| 3 | `gen_cache_equipment_gap`, `gen_cache_feat_gap` exit 1 "zero records written" when nothing is new | the FATAL test counted written records only; a rerun skips every record already on disk (`skipped_pre_existing`) | (in the tree, untested) FATAL only when nothing was written **and** nothing was found on disk (`nothing_resolved`) | `a_rerun_that_finds_every_record_on_disk_is_not_a_failure` in each bin |
| 4 | `book_lane.py check` green on a book with zero records | no rule | `check` fails `FAIL zero records on disk ...` when the folder holds no record and no unit waits for the join; with the new `--after-join` it fails on any empty folder. Section 5 drops such a book after the checkout with a `LEFT OUT <id>` line, and runs `check --after-join` after the lane reruns | `test_book_lane.EmptyBook` (2 tests): red before (exit 0, then `unrecognized arguments: --after-join`) |
| 5 | `ENRICH_FORCE_MOD_REFRESH=1 enrich_equipment_raw_tokens` rewrites 371 held records (J2 todo; run it, then `git status --porcelain data/corpus \| wc -l`) | the forced mode re-applies the `.COPY=` base fold to records enriched before that fold (the tool's own comment in `main`; measured below) | not made stable (that is a regeneration of those held records and their converted rules, outside this fix). Control (in the tree, untested): a forced sweep of the whole corpus is refused (exit 2) unless `ENRICH_TARGET_LIST` names the records; section 5 says a join never sets it | `forced_sweep_tests::a_forced_refresh_of_the_whole_corpus_is_refused` |
| 6 | `gen_settled_corpus` ran before the enrichers (J4 decision 3) | section 5 named no order | section 5 lists the generators in order, `gen_settled_corpus` after the enrichers | doc only |
| 7 (T-15) | `BY_HAND` desktop command uses `--lib`; the crate has none | text | `--bin codex-desktop` | `test_book_counts.BookCountsTest.test_a_desktop_by_hand_command_names_a_target_the_crate_has`: red before, green after |
| 8 (T-13) | ignored `class_census` tests pin class counts | fix round 2 of J1 already moved them to 78 / 141; the next batch with prestige classes moves them again | the slow tests `census_id_set_matches_the_published_partition`, `prestige_alone_is_blocked_with_the_game_rule`, `no_computed_class_is_unoffered_without_a_named_reason` read the prestige population of the entry-requirement fixture (`prestige_class_entry_requirements().len()`) and the pinned non-prestige 63; the fixture is written by `scripts/census_prestige_class_entry_requirements.py` and its own pin is a `BY_HAND` row | no red: the pins were right on this head; the run below is the check |

## Proof on real books (nothing of it committed)

- Item 1: `book_lane.py run` then `check --after-join` on three books the join already holds, with their `registry`
  blocks: `distant_worlds`, `dark_markets`, `dragon_empires_gazetteer`: all green; `git status --porcelain data/corpus | wc -l`
  prints 0 (before the fix the joins restored such records by hand: 46, 39, 20, 69 in J1 decision 7, J2 decision 2, J3 decision 4, J4 decision 4); `python3 scripts/book_registry.py --check`:
  `20 of 20 lists current`.
- Item 4: `git checkout origin/stc50/book/<id> -- data/corpus/<id>` for `blood_of_the_ancients` (`kinds: {}`) and
  `carrion_crown_players_guide` (6 trait units, all waiting for the join, no generator makes trait):
  `check` exit 1 / exit 0; `check --after-join` exit 1 / exit 1, each printing `FAIL zero records on disk (0|6 unit(s)
  wait for the join) ...`. The section 5 loop printed `LEFT OUT blood_of_the_ancients: zero records on disk and none to make`
  and left the other. Both folders removed after.
- Item 2: the old binary run on this head (`$CARGO_TARGET_DIR/release/gen_equipment_gap_tables`) changed exactly the
  7 tables J1 named (`git status --porcelain data/rules_tables | wc -l`: 7; 13 lines). Every changed row is the
  record's settled weight going back to the line's stated weight. Five against PCGen (`sed -n <line>p $PCGEN_CORPUS_ROOT/<path>`):

  | Row (book) | PCGen | Record / committed table | Generator before the fix |
  |---|---|---|---|
  | Mithral Heavy Shield (UE) | `ue_equip_arms_armor.lst:133` `WT:5`, `EQMOD:Material ~ Mithril ~ Shield` | 2.5 | 5.0 |
  | Blanket (AA) | `aa_equip.lst:11` `WT:1`; `ue_equip_general.lst:363` `Blanket.MOD` `WT:3` | 3.0 | 1.0 |
  | Manacles (Mithral) (AA) | `aa_equip.lst:45` `WT:2`, mithral eqmod | 1.0 | 2.0 |
  | Wizard's Mail (MTT) | `mtt_equip_arms_armor.lst:45` `WT:15`, `Material ~ Mithril ~ Armor / Light` | 7.5 | 15.0 |
  | Shears (B3) | `b3_equip_arms_armor.lst:11` `WT:4`, `Material ~ Mithril ~ Weapon / Item` | 2.0 | 4.0 |

  The fixed binary was not run (not built: see Status).
- Item 5: `ENRICH_FORCE_MOD_REFRESH=1 ENRICH_TARGET_LIST=<the 1503 core_rulebook equipment records whose cited line is a
  .COPY= row>` (old binary) rewrote 102 files (`git status --porcelain data/corpus | wc -l`), J2's core_rulebook figure;
  in all 102 only `raw_tokens` grew, every old token kept and the rest of the record equal (a JSON compare against
  `git show HEAD:<file>`); the added tokens are the base row's (`axe_throwing.json`: `KEY Throwing Axe (Base)`,
  `SORTKEY zzBase`, `PROFICIENCY ...`). Restored with `git checkout -- data/corpus`.

## Tests

- `cd scripts && python3 -m unittest tests.test_book_lane`: 16 tests OK (58 s). `python3 -m unittest tests.test_book_counts`: 5 OK.
- The four bin tests: not run (Status).
- `scripts/run_tests.sh -- cargo test --locked --release --no-fail-fast -p codex --lib -- --include-ignored --exact` the 3 slow census tests plus `prestige_list_matches_the_entry_requirement_fixture` and `every_registry_is_swept_once`: `5 passed; 0 failed`, 3891.82 s.
- `python3 scripts/package_name_guard.py --baseline scripts/package_name_guard_baseline.json`: PASS (exit 0).
- No test file added, so no inventory row. Not run: the slow tier, the full sets, `verify.sh` (D-2).

## How a join uses it

In the order of `workflow-instruction.md` section 5 (now written there):

1. Checkout loop, `LICENSE.json` fix-up line, then `python3 scripts/book_lane.py check --id <id>` per book: a book printing
   `FAIL zero records` leaves at once (`LEFT OUT <id>`), before any generator.
2. `book_registry.py --join` / `--write`, release generators in the listed order. Until items 2 and 3 are
   committed: restore the 7 held gap tables after `gen_equipment_gap_tables`, and read exit 1 "zero records
   written" of `gen_cache_equipment_gap` / `gen_cache_feat_gap` on a rerun as nothing new. After: nothing to
   restore, and the rerun exits 0.
3. `enrich_equipment_raw_tokens` without `ENRICH_FORCE_MOD_REFRESH` (after item 5 lands, a whole forced sweep is
   refused), the other enrichers, then `gen_settled_corpus` after them, then `rules_tables_package --write`.
4. `book_lane.py run` per book: `registry` and unchanged records stay; no save-and-restore step. Then
   `book_lane.py check --id <id> --after-join`: a book still empty leaves the batch (`git rm -r`, `--write`, inventory).
5. Pins that move: none of those slow census tests (they read the fixture); the fixture's pin
   (`registry_loads_and_matches_the_re_derive_command`) and `every_registry_is_swept_once` still move by hand
   (`BY_HAND` rows). The desktop `BY_HAND` command now runs.

## Not covered

- Item 1 restores a record only when `ingested_at` is the sole difference (top-level key). A record the ingest really
  changed is written new, stamp and all. Only the Python ingests' records were tried; `book_lane_data` does not stamp.
- Item 2 keeps a weight only where a corpus record of the same book and key holds `weight_lbs`. A new book's rows get
  no settled weight until `settle_equipment_prices` runs, and section 5 does not list that step (it was not in J1 to J4
  either). Eqmod rows are left as the settle step leaves them.
- Item 3: a run that writes nothing because every citation failed but some other row was on disk exits 0; the
  WARNING line still lists the unresolved citations.
- Item 4: `--after-join` is the join's word that the generators ran; the tool cannot tell. The zero-record rule does
  not see a book whose records are all `_settled` or `_parity` (they are not records).
- Item 5: the held records J2 counted stay without their `.COPY=` base tokens; only the core_rulebook 102 were measured here.
- Item 8: the non-ignored census pins still move by hand; the slow tests were run once (see Tests), not the slow tier.
