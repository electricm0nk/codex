# Close-out after the full run of the tail (run 5)

Tree `/home/ubuntu/workspace/repos/codex/.worktrees/stc47-batch1`, branch `stc47/batch1`. Run 5 ran at `136a666f8e`
(branch head then `96a9a534a0`, which adds docs only). Close-out head: **`3dc9117b4c`** (pushed). Logs:
`/home/ubuntu/cargo-target/stc47-handoff/tail/closeout/`. Retro events: `tail/retro/stc47-batch1.jsonl`.

## 1. Failed tests, re-pins and fixes

Run 5 had **no failed test** (integration report 5, §3: 0 `test result: FAILED` of 439). Its one failed stage was
`preflight-disk`, an environment check: guest test-01 had 14G free against a 20G floor.

- **Re-pin (`3dc9117b4c`)**: `scripts/verify-baselines.env`, the five floors run 5 printed as stale:
  root-lib 3284 -> 3416, root-full 6969 -> 7103, ingest-full 1856 -> 1936, ingest binaries 176 -> 177,
  desktop 1608 -> 1700. Each re-derived from run 5's stage logs (`tail/verify-logs/`) two ways, both equal:
  `awk '/^test result:/{for(i=1;i<=NF;i++) if($(i+1) ~ /^passed/) s+=$i} END{print s}' <stage>.log` and a Python regex
  `test result: \w+\. (\d+) passed` summed over the same log; binaries by
  `awk '/^     Running /' ingest-full.log | awk 'END{print NR}'` -> 177. Moved pin as meant: the floors are raised to
  the measured counts; no floor went down.
- **Disk on the guest (no repo change)**: `scripts/reclaim.sh` (dry run, through the door on test-01) would free
  1.3KB; it does not scan `~/cargo-target`, where the guest keeps per-tree build folders. `du` there:
  `stc47-batch1` 23G, `stc47-b4-chain` 18G, `stc47-t-B` 9.1G, `stc47-t-A` 2.5G (`closeout/guest-disk.log`).
  The three trees `stc47/b4-chain`, `stc47/t-A`, `stc47/t-B` are all merged into `stc47/batch1`
  (`git merge-base --is-ancestor origin/<b> HEAD` -> yes for each). One door call, after checking no cargo/rustc ran
  on the guest, removed those three build folders: `/` went 63G used / 15G free (82%) -> 33G / 44G (44%)
  (`closeout/guest-free.log`). Not a guest reset; only build caches of finished trees. Logged as retro incident
  `disk-full`.
- **Fixes**: none needed; no shipping code changed.

## 2. Defects left

None found in this close-out. (The 436 difference rows go to STC-48 by §7.13; not chased.)

## 3. Stage table

`git diff --name-only 136a666f8e 3dc9117b4c` lists only docs under `docs/stc/stc-47-pcgen-import/artifacts/` and
`scripts/verify-baselines.env`. No Rust, TS or script that a stage compiles or runs changed; the baselines file now
holds floors equal to run 5's measured counts. The stages that read repo text were rerun at `3dc9117b4c`.

| stage | result | head | command |
|---|---|---|---|
| preflight-disk | FAIL (14G free) | 3dc9117b4c | `closeout/rerun.sh pf1 preflight-disk` (door, test-01), before freeing disk |
| preflight-disk | **PASS** (43G free, 44%) | 3dc9117b4c | `closeout/rerun.sh pf2 preflight-disk` (door, test-01) |
| preflight-disk, package-name-guard, name-terms (0 hits), doc-links (0 broken), test-inventory (1419 = 1419), pi-sweep, declared-pi-audit, pcgen-residue-gate | **PASS**, 8 of 8, VERIFY EXIT=0 | 3dc9117b4c | `closeout/rerun.sh text <those 8 stages>` (door, test-01; `closeout/text.log`) |
| the other 45 stages of the full set (root-lib 3416, root-full 7103, ingest-full 1936, packs-full, desktop 1700, slow 100/100 + 280/280, clippy 0, frontend-test, frontend-typecheck, class-dump, class-census, the selftests, guards and sweeps) | **PASS** | 136a666f8e | run 5: `integ/verify.sh` (`bash scripts/verify.sh --local --full` through the door, test-01), integration report 5 §2 |

`closeout/rerun.sh` is batch 4's `closeout/rerun.sh` with the log folder changed. Door usage after:
`scripts/run_tests.sh --usage` -> 1339 runs, guest 911 (test-01 649), local 428 (unchanged from 428; every
close-out door call went to test-01). No exit 75.

## 4. Outside checks (each once)

| check | result | log |
|---|---|---|
| `python3 scripts/book_onboarding_check.py adventurers_armory_2 melee_tactics_toolbox` (oracle env from `scripts/fetch-pcgen-oracle.sh --check --quiet`) | exit 0, no fault line (no race record asked for, D-52) | `closeout/onboard.log` |
| `python3 scripts/equipment_name_census.py --check` | exit 0; list (a) 0 rows of 8468 served; list (b) 55 of 234 lines not matched | `closeout/census.log` |
| `python3 -m unittest scripts/tests/test_equipment_name_census.py` | 10 tests OK | `closeout/census-ut.log` |
| `cargo run --locked --bin rules_tables_package -- --check` (door, test-01) | tables=299, verdict=PASS, exit 0 | `closeout/bins.log` |
| `cargo run --locked -p codex-ingest --bin gen_settled_corpus -- --check` (door, test-01) | records=9389, drifted=0, verdict=PASS, exit 0 | `closeout/bins.log` |
| `git diff origin/develop...HEAD \| python3 scripts/name_term_guard.py --scan-stdin --token-shapes` | 742213 lines, 0 hits | `closeout/nameguard-develop.log` |
| UI smoke rows `import-errors-section`, `import-report-decline`, `load-restore-starter-characters` (E4.4 names `import-errors-section`; E5.1, epic-breakdown lines 1740-1771, names no smoke row) | **NOT RUN** | `closeout/smoke.log` |

UI smoke: `RUN_DESKTOP_AGENT=closeouttail node scripts/ui-smoke/run.mjs --only <3 rows>` from `apps/desktop`, through
the door. The door chose guest test-01. The app built (`Finished dev profile`), then `driver.sh launch failed: Xvfb did
not come up`; `which Xvfb xvfb-run` on the guest printed nothing (node and npm present). All three rows `not-run`,
SMOKE EXIT=1. What is missing: Xvfb (and xvfb-run) on the test guests. This box has `/usr/bin/Xvfb`, but the door
sends every run to a free guest and the rules forbid bypassing it, so I did not run the rows here. Retro incident
`ui-smoke-guest-no-xvfb`.

## 5. Verdict

**Every stage of the full set is green at `3dc9117b4c`**: 8 stages rerun at that head, the other 45 green in run 5 at
`136a666f8e` with no shipping-code change after (only docs and the raised floors). Not covered: `--release`, the UI
smoke rows (no Xvfb on the guest), and whether the operator-file and oracle pilot tests compared or skipped (not
checked).
