# STC-47 tail: the one full run (run 5)

Branch `stc47/batch1`, head of the run `136a666f8e` (the tail merge: t-A, t-B, t-C, the needsOtherFiles items and the
re-pin to 436). Rulings: `decisions.md` §7.13, lead rulings D-49, D-51 to D-53. This run fixed nothing and re-pinned
nothing. The docs table commit is `983a4e832f`.

Logs (outside the repo), under `/home/ubuntu/cargo-target/stc47-handoff/tail/`: `integ/` (comparison run, classify,
door usage before and after, the failed-stage list), `parity-out/` (the dumps), `verify-full.log` and `verify-logs/`
(the full run and its stage logs), retro events in `retro/stc47-tail-run5.jsonl`. The scripts are run 4's
`integ4/parity.sh` and `integ4/verify.sh` with the log folder changed (`integ/parity.sh`, `integ/verify.sh`).

## 1. The comparison run and the difference count

One door call ran both comparison tests on guest `test-01` (result file `20261213T080711Z-3295637`, 1915 s, exit 0).
The dump came back on stdout as a base64 tar, as in runs 3 and 4.

- root (`-p codex-ingest --test pcg_import_parity`): 19 passed, exit 0.
- desktop (`--bin codex-desktop -- --include-ignored pcg_import_parity_desktop_`): 33 passed, 0 failed, exit 0.
- No list drift and no stale ruled row: `grep -a -c` on `integ/parity-tests.log` gives 0 for `no longer measured`,
  0 for `committed list does not hold`, 0 for `stale ruled row`.
- Both dumped lists are byte-equal to the committed ones (`cmp`): the sheet list (every `<build>.differences.tsv` of the
  desktop dump, `LC_ALL=C sort`, under the header) and `differences-import.tsv`.

| list | after run 4 (committed at `e99c1a948a`) | re-pinned by the tail merge (`136a666f8e`) | after run 5 | command |
|---|---|---|---|---|
| sheet list | 352 | 284 | 284 | `awk 'NR>1&&NF' tests/fixtures/pcg_characters/differences-sheet.tsv \| awk 'END{print NR}'` |
| import list | 152 | 152 | 152 | same on `differences-import.tsv` |
| `difference-count.txt` | 504 | 436 | 436 | `cat tests/fixtures/pcg_characters/difference-count.txt` |

Rows: 10298 at the start of the package; 2290, 1217, 686, 504 after runs 1 to 4; **436 after run 5**. The count did
not go up. The 504 -> 436 move is the tail's one sheet load (R4-1), re-pinned by the merge before this run; run 5
confirms it on a fresh dump and moves nothing beyond it.

**Ruled rows** (`ruled_rows.py --table <new table> --out-dir integ/ruled-try --stale integ/parity-tests.log`, into a copy
of the ledgers): `explained_desktop.tsv` 177 rows, `explained.tsv` 12 rows, both byte-equal to the committed ledgers
(`cmp`). So no ruled row was added or dropped, and none that still covers a difference was dropped (0 dropped rows
to check). `ruled_rows.py --check` exits 0.

**Table and owner map** (`e0.3/classify.py --prior <the 136a666f8e table>`): `436 rows, 31 mechanisms`; the disagree
file holds only its header (no prior row changed its name). The 70 closed rows leave the table and 2 rows change
value (pf_Rogue `skill.disabledevice` 29/24 -> 29/27, `.misc` 11/6 -> 11/9), 72 diff lines in all. One mechanism has
no row left and leaves `mechanisms.tsv`: `armour-class-dexterity-part` (4 -> 0). `populations.tsv` remade with
`batch3/integ3/pop.py` (rows sum to 436: `sed -n 2,200p populations.tsv | awk -F'\t' '{s+=$2}END{print s}'`).
`mechanism-counts.txt` remade by the awk in its header. `check_difference_table.py ... --counts` ->
`436 rows, 31 mechanisms, 14 cards: OK`. `python3 -m unittest test_classify test_ruled_rows`: 12 ok.

Per mechanism: `after-run-5-mechanism-counts.tsv` (the awk is in its header). Moves, all from the one sheet load:

- skill-parts-no-engine-row 49 -> 19
- armour-check-penalty 21 -> 7
- worn-item-skill-bonus 19 -> 3
- armour-and-shield-lines-no-engine-row 6 -> 2
- armour-class-dexterity-part 4 -> 0

Every other mechanism is unchanged (`awk -F'\t' '!/^#/&&$2!=$3' after-run-5-mechanism-counts.tsv` prints the 5 lines
above plus the header).

## 2. The full run

The door ran `bash scripts/verify.sh --local --full` with `VERIFY_LOG_DIR` in a temporary folder and the stage logs
streamed back as a base64 tar (`integ/verify.sh`). `RUN_TESTS_GUESTS` was not set. Result: `RESULT: FAIL`,
`VERIFY EXIT=1`, 53 stages, **52 passed, 1 failed** (`preflight-disk`), from the `SUMMARY` block of
`integ/verify-text.log` (`passed: 52`, `FAILED: 1 preflight-disk`). No stage returned 75; no slot wait
(`grep -a -c 'exit 75\|slot wait' integ/verify-text.log` -> 0).

**Where it ran.** One door call; all 53 stages ran on guest `test-01`, none here. 20521 s (result file
`20261213T083918Z-3389577`, `seconds`), against 18675 s for run 4. `scripts/run_tests.sh --usage` before the comparison
run: 1331 runs, guest 903 (test-01 641, test-02 262), local 428. After the full run: 1333 runs, guest 905 (test-01
643), local 428, every local-reason count unchanged (`local: guest free: 30` before and after). Both of this run's door
calls went to a guest. The full run again outlived the door's lock limit (`RUN_TESTS_LOCK_LIMIT` default 14400 s); no
other door run started in that window (the only result file after `20261213T083918Z` is this run's), so no stage was
cut. Logged as a retro incident (`door-lock-limit-shorter-than-full-run`).

Seconds per stage, an estimate (differences of successive stage-log mtimes in `verify-logs/`): root-lib 444, root-full
1053, ingest-full 1709, desktop 2138, slow 9029, class-census 5516, sheet-rules-check 156, declared-pi-audit 99,
corpus-sweep 78, frontend-typecheck 65. Every other stage took under 45 s.

| Stage | Result |
|---|---|
| `preflight-disk` | **FAIL**: guest `test-01` had 14G free, 82% used; the floor is 20G free (run 4: 35G, 54%) |
| `package-name-guard` | PASS (no class rose above the baseline) |
| `name-terms` | PASS, 0 hits |
| `test-inventory` | PASS |
| `root-lib` | PASS, 3416 passed |
| `root-full` | PASS, 7103 passed across 16 suites |
| `ingest-full` | PASS, 1936 passed across 177 suites |
| `packs-full` | PASS |
| `desktop` | PASS, 1700 passed; 7 `Running` lines (`awk '/^     Running /' verify-logs/desktop.log \| awk 'END{print NR}'`) |
| `slow` | PASS: root 100 of 100, desktop 280 of 280 listed tests |
| `clippy` | PASS, root 0, desktop 0, ingest 0 |
| `frontend-test`, `frontend-typecheck` | PASS |
| `class-dump`, `class-census` | PASS (31/31 computing; ids=137 computed=63 ...) |

The other 38 stages (selftests, guards, sweeps, audits) passed; the full list is the `passed:` line of the summary.
The disk shortfall did not break a build: no `Bus error` or `No space left` in `verify-full.log`
(`grep -a -i -c -E 'bus error|no space left'` -> 0). Logged as a retro incident (`disk-full`).

Every comparison gate passed: `ingest-full` `pcg_import_parity_every_difference_is_listed_and_the_count_only_goes_down`,
`desktop` `_pf_goldielocks`, `slow` `_pf_cleric`, `_pf_paladin`, `_pf_rogue`, `_committed_characters`, `_operator_file`
(all `ok`). Run 4's failed tests all passed here: `every_skill_bonus_feat_is_counted` (D-51),
`description_coverage_is_pinned_per_book` (3 binaries), `print_pf_blocks_every_ranked_skill_prints_the_load_responses_total`,
and the package-name guard.

Baseline notes (not failures): ROOT_LIB_TESTS 3284 -> 3416, ROOT_FULL_TESTS 6969 -> 7103, INGEST_FULL_TESTS 1856 -> 1936,
INGEST_TEST_BINARIES 176 -> 177, DESKTOP_TESTS 1608 -> 1700 (`verify-text.log`, `BASELINE NOTES`). Not updated here.

## 3. Every failed test, attributed to its `Running` line

No test failed. `for f in verify-logs/*.log; do awk '/^     Running /{r=$2" "$3} /^test .* \.\.\. FAILED$/{print r"\t"$2}' $f; done`
prints 0 lines; `grep -a -h -c 'test result: FAILED' verify-logs/*.log` sums to 0 of 439 `test result:` lines.
The one failed stage is in `integ/preflight-disk-failed.tsv`.

| Stage | Check | Guess | Owner | Why |
|---|---|---|---|---|
| `preflight-disk` | disk budget floor (90% used, 20G free) | **environment**, not code | the guest `test-01` (whoever runs `scripts/reclaim.sh` on it); no repo file | 14G free at the start, 35G in run 4. Other trees' build folders on the shared guest, not traced. Every build stage passed, so the shortfall did not change a result |

## 4. What did not run or was not checked

- Not run: `--release`, the ui-smoke run. The operator's file test passed with `CODEX_OPERATOR_PCG=/nonexistent/...`;
  whether it compared or skipped was not checked, nor whether the oracle pilot parity tests ran or skipped on the guest.
- I fixed nothing and re-pinned nothing; `scripts/verify-baselines.env` was not updated.
- I did not free disk on the guest or rerun `preflight-disk`: it needs write access to the guest, which this run does
  not hold. A rerun of that one stage on a guest with 20G free would turn the run green.
- Per-stage seconds are mtime differences, an estimate.
- `creature-race-not-on-the-sheet` still names 100 rows by one cause; not checked row by row. The 436 rows left go to
  STC-48 (§7.13).
