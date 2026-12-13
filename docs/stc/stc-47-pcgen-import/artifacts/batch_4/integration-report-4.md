# STC-47 batch 4: the one full run (run 4)

Branch `stc47/batch1`, head before this run `ba0a533aed` (packets, the middle merge, the chain, the re-pins).
Rulings: `decisions.md` §7.10, §7.11, lead rulings D-41 to D-50. This run fixed nothing and re-pinned nothing.

Logs (outside the repo), under `/home/ubuntu/cargo-target/stc47-handoff/batch4/`: `integ4/` (comparison run, classify,
failure lists, door usage before and after), `parity-out/` (the dumps), `verify-full.log` and `verify-logs/` (the full
run and its stage logs), retro events in `retro/stc47-batch1.jsonl`.

## 1. The comparison run and the difference count

One door call ran both comparison tests on guest `test-01` (`integ4/parity.sh`, run 3's script with the log folder
changed; result file `20261212T192209Z-812826`, 1242 s). The dump came back on stdout as a base64 tar, as in run 3.

- root (`-p codex-ingest --test pcg_import_parity`): 19 passed, exit 0. The import list did not move: the dump's
  `differences-import.tsv` is byte-equal to the committed one (`cmp`).
- desktop (`--bin codex-desktop -- --include-ignored pcg_import_parity_desktop_`): 30 passed, 3 failed
  (`_pf_paladin`, `_pf_rogue`, `_committed_characters`), only on list drift: 266 listed rows gone, 121 new
  (`grep -a -c "no longer measured"` / `"committed list does not hold"` on `integ4/parity-tests.log`; the same two
  numbers from `comm -23` / `comm -13` of the old and new sorted lists), and 1 stale ruled ledger row.

Sheet list = every `<build>.differences.tsv` of the desktop dump, `LC_ALL=C sort`, under the header (378 rows), less
the 26 rows `ruled_rows.py` now writes to the ledger (below).

| | after run 3 (committed at `ba0a533aed`) | after run 4 | command |
|---|---|---|---|
| sheet list | 523 | 352 | `awk 'NR>1&&NF' tests/fixtures/pcg_characters/differences-sheet.tsv \| awk 'END{print NR}'` |
| import list | 152 | 152 | same on `differences-import.tsv` |
| `difference-count.txt` | 675 | 504 | `cat tests/fixtures/pcg_characters/difference-count.txt` |

Sheet: 523 - 266 + 121 - 26 = 352. Run 3's report gave 686; the goldielocks re-pin (R6, batch-4 `repin-4.md`) took it to
675 before this run. Start of the package 10298; after run 1 2290; after run 2 1217; after run 3 686.

**Ruled rows** (`ruled_rows.py --table <new table> --stale integ4/parity-tests.log`, first into a copy of the ledgers).
`explained_desktop.tsv` 152 -> 177 data rows: 26 new (item-spell-numbers 22, casting-total-unattributed 4: the item spell
DC and arcanist per-day rulings), 1 dropped. The dropped row is the gate's one stale row,
`unchained_rogue weapon.cold_iron_short_sword.attack.0 3 7` (two-weapon, answer 1). Checked by awk before commit: of the
dropped rows, 0 are in the new table by (build, field, pcgen, codex) and 0 are in the new sheet list by (build, field).
Every one of the 26 new rows is a table row of its ruled mechanism (awk join, 0 not in the table). `explained.tsv`
unchanged (12). `ruled_rows.py --check` exits 0 afterwards. The script removed the stale row itself; nothing by hand.

Rows of ruled mechanisms that stay open because the ruling's `fields` pattern does not take them (not edited):
gear-weight-not-read 57, weapon-with-no-codex-row 10, casting-total-unattributed 6, weapon-damage-ability 6,
class-granted-bonus-feats 3, casting-no-engine-row 2, thrown-weapon-line 2, psionic-manifesting-numbers 1.

**Table and owner map** (`e0.3/classify.py --prior <the ba0a533aed table>`). One edit to `classify.py`: with Uncanny
Dodge, the Dexterity part of AC may explain a flat-footed total. Without it `pf_Rogue ac.flatfooted 27 24` took
`uncanny-dodge-flat-footed`, a name the owner map dropped in run 2, and the script stopped. Now it is
`armour-class-dexterity-part`, like the same build's `ac`, `ac.ability` and `ac.touch` rows. One prior row changed its
name (`integ4/disagree.tsv`): `pf_Rogue gear.2_amulet_armor_natural_of@equipped.weight`
natural-attack-as-a-gear-line -> gear-weight-not-read (the run-3 caveat, closed by the natural-attack names fix in
`078a3e8d57`). Five mechanisms with no row left `mechanisms.tsv`: total-parts-no-engine-row,
weapon-row-names-the-base-weapon, baseline-attack-figure, second-copy-of-a-weapon, item-spell-numbers.
`check_difference_table.py ... --counts` -> `504 rows, 32 mechanisms, 14 cards: OK`. `populations.tsv` remade with
`integ3/pop.py` (it reproduces the `ba0a533aed` file from that table byte for byte); its rows sum to 504.
`mechanism-counts.txt` remade by the awk in its header. `python3 -m unittest test_classify test_ruled_rows`: 12 ok.
Commit `e99c1a948a`.

Per mechanism: `after-run-4-mechanism-counts.tsv` (the awk is in its header). Largest moves:

- per-spell-numbers-no-engine-row 41 -> 7
- item-spell-numbers 35 -> 0 (22 ruled into the ledger)
- weapon-attack-total 43 -> 21
- weapon-with-no-codex-row 31 -> 10
- baseline-attack-figure 22 -> 0, total-parts-no-engine-row 22 -> 0
- thrown-weapon-line 17 -> 2, weapon-row-names-the-base-weapon 16 -> 0, second-copy-of-a-weapon 13 -> 0
- creature-race-not-on-the-sheet 111 -> 100, class-speed-bonus 13 -> 3

Grew: skill-parts-no-engine-row 26 -> 49, worn-item-skill-bonus 3 -> 19, armour-check-penalty 14 -> 21. Most of the
growth is `pf_Rogue`: 26 new rows, all one shape (`armor_check 0 / -3`, `max_dex 6 / 3`, AC and every Dex or
armour-check skill 3 lower in Codex; `awk -F'\t' '{print $1}' integ4/sheet-added.tsv | sort | uniq -c`). Not traced;
the max Dex row now reads the engine's cap (`27b1b07aea`). Other new rows by build: fighter 11, brawler 10, skald 10,
oracle 16, summoner 16.

## 2. The full run

The door ran `bash scripts/verify.sh --local --full` (what `scripts/verify.sh --full` execs through the door), with
`VERIFY_LOG_DIR` in a temporary folder and the stage logs streamed back as a base64 tar (`integ4/verify.sh`, run 3's
script). `RUN_TESTS_GUESTS` was not set. Result: `RESULT: FAIL`, `VERIFY EXIT=1`, 53 stages, 51 passed, 2 failed
(`grep -a -E '^    (PASS|FAIL)' integ4/verify-text.log | awk '{print $1}' | sort | uniq -c`). No stage returned 75; no
slot wait (`grep -a -c "exit 75\|slot wait"` -> 0).

**Where it ran.** One door call; all 53 stages ran on guest `test-01`, none here. 18675 s (result file
`20261212T195402Z-910779`, `seconds`), against 20229 s for run 3. `scripts/run_tests.sh --usage` before the comparison
run: guest 868 (test-01 616, test-02 252), local 425. After the full run: guest 870 (test-01 618), local 425, every
local-reason count unchanged (`local: guest free: 30` before and after). Both of this run's door calls went to a guest.
The full run again outlived the door's lock limit (`RUN_TESTS_LOCK_LIMIT` default 14400 s). No other door run started in
that window (results 1293 -> 1295, both mine), so no stage was cut. This is the same defect risk of the door as in
run 3; logged again as a retro incident (`door-lock-limit-shorter-than-full-run`).

Seconds per stage, an estimate (differences of successive stage-log mtimes): root-lib 336, root-full 678, ingest-full
1191, desktop 1545, slow 8675, class-census 5550, sheet-rules-check 169, declared-pi-audit 95, corpus-sweep 78,
frontend-test 68. Every other stage took under 45 s.

| Stage | Result |
|---|---|
| `package-name-guard` | **FAIL**: `package_path_read: 0 -> 1` |
| `root-lib` | PASS, 3407 passed |
| `root-full` | PASS, 7094 passed across 16 suites |
| `ingest-full` | PASS, 1936 passed across 177 suites |
| `packs-full` | PASS |
| `desktop` | PASS, 1696 passed; 7 `Running` lines (`awk '/^     Running /' verify-logs/desktop.log \| awk 'END{print NR}'`), so `--no-fail-fast` reached the integration suites |
| `slow` | **FAIL**: root 99 of 100, desktop 276 of 280 listed tests passed |
| `clippy` | PASS, root 0, desktop 0, ingest 0 |
| `class-census` | PASS (ids=137 computed=63 ...) |

Every comparison gate passed on the new lists: `ingest-full`
`pcg_import_parity_every_difference_is_listed_and_the_count_only_goes_down`, `desktop` `_pf_goldielocks`, `slow`
`_pf_cleric`, `_pf_paladin`, `_pf_rogue`, `_committed_characters`, `_operator_file` (all `ok`).

Baseline notes (not failures): ROOT_LIB_TESTS 3284 -> 3407, ROOT_FULL_TESTS 6969 -> 7094, INGEST_FULL_TESTS 1856 -> 1936,
INGEST_TEST_BINARIES 176 -> 177, DESKTOP_TESTS 1608 -> 1696 (`verify-text.log`, `BASELINE NOTES`).

## 3. Every failed test, attributed to its `Running` line, with a first guess

`awk '/^     Running /{r=$2" "$3} /^test .* \.\.\. FAILED$/{print r"\t"$2}' verify-logs/slow.log` -> `integ4/slow-failed.tsv`
(5 lines). Only `slow.log` holds a `test result: FAILED` line (4 of them: lines 89, 2277, 2334, 2379). The guard's hit:
`integ4/package-name-guard-failed.tsv`.

| Suite (`Running`) | Test | Guess | Owner file | Why |
|---|---|---|---|---|
| `unittests src/lib.rs` (root) | `feat_skill_bonus_sheet_rules::tests::every_skill_bonus_feat_is_counted` | **defect**, waits on a lead ruling | `src/rules_core/sheet_rule.rs` `SheetRulePackage::find` or `data/sheet_rules/melee_tactics_toolbox/feat/aquatic_combatant.json` | (43,39,2,0,2) vs (43,40,2,0,1): `aquatic_combatant` reads the newest book's record. Same failure as run 3; the D-49 count stopped at 102 names > 20 (`batch4/Q3b-lookup-order.md`) |
| `unittests src/main.rs`, `tests/market_counts.rs`, `tests/market_price_census.rs` (desktop) | `equipment_catalog::tests::description_coverage_is_pinned_per_book` | moved pin (unsure) | `apps/desktop/src-tauri/src/equipment_catalog.rs` (pins) | UE pinned 565, now 587; ISG 136 -> 138. Coverage went back up to about run 2's 586. Likely `ba0a533aed` (spell-line words served); not traced |
| `unittests src/main.rs` (desktop) | `print::blocks::print_pf_blocks::print_pf_blocks_every_ranked_skill_prints_the_load_responses_total` | unsure | `apps/desktop/src-tauri/src/print/blocks/print_pf_blocks.rs` (the book table), or the source of the check penalty | skills-elowen fly: the load response says 7, the book pin says 8. The row's own detail has "armor check penalty -3". Same shape as the 26 new `pf_Rogue` rows (Codex 3 lower on armour-check skills). Not traced |
| stage `package-name-guard` | `scripts/oracle_harness/pcg_import_parity/test_classify.py:7` | **defect** | that file (added by `078a3e8d57`) | it loads `classify.py` by a literal package path. Fix: find it by glob, as `ruled_rows.py`'s `STC_ROOT` glob does |

Count by guess (4 failed tests, one row each; the description test runs in 3 binaries): defect 2 (skill feat, name
guard), moved pin 1 (description coverage), unsure 1 (elowen fly). All of run 3's other failed tests passed here.

Pins expected to move when re-pinned: the description pins (UE 587, ISG 138); `scripts/verify-baselines.env` test counts
(3407, 7094, 1936, 177, 1696); the skill-feat tuple after the lookup ruling; elowen fly only if the -3 is right by the
rule.

## 4. What did not run or was not checked

- Not run: `--release`, the ui-smoke run. The operator's file test passed with `CODEX_OPERATOR_PCG=/nonexistent/...`;
  whether it compared or skipped was not checked, nor whether the oracle pilot parity tests ran or skipped on the guest.
- I fixed nothing and re-pinned nothing. The guesses come from the failure messages and `git log`; none was run on a base.
- Not traced: the cause of the `pf_Rogue` -3 shape and the elowen fly 7, why the description coverage rose, and the 121
  new sheet rows beyond their build and mechanism.
- The `classify.py` edit has no unit test of its own; its proof is the one real row it renames.
- `creature-race-not-on-the-sheet` still names 100 rows by one cause; not checked row by row.
- Per-stage seconds are mtime differences, an estimate.
