# STC-47 full-verify baseline (E0.MC, Run A)

**Measured 2026-12-07 at `e12b915ef60abaa5a3d934131bf0f98f3aa0cac6`** (`origin/tranche-47`; the tree was clean when the run
started: unfiltered `git status --porcelain | awk 'END{print NR}'` printed 0). The later merge checks (E5.MC, E6.MC,
E4.MC, E7.1) compare their full verify against this file.

- **Command:** `scripts/run_tests.sh --clean --tree "$PWD" -- bash scripts/verify.sh --local`. This is the command
  `bash scripts/verify.sh` runs when it enters the door (`scripts/verify.sh` line 116), with the door's `--clean`
  added (`workflow-instruction.md §10` item 4: a merge check may use it). The first start, plain
  `bash scripts/verify.sh`, landed on guest test-01 with its root 97 % used and 2 G free; `preflight-disk` failed at
  once and the run was stopped before any cargo stage (retro incident, key `disk-full`).
- **Host:** guest test-01, wiped first (log line 1 to 3). **Door result:** id `20261207T092352Z-3449182`, exit 0,
  6982 s, cold build folder (`python3 -c "import json;d=json.load(open('$HOME/.local/state/codex-run-tests/results/20261207T092352Z-3449182.json'));print(d['exit'],d['seconds'],d['guest'])"`).
- **Log:** `e0.mc/verify_full.log` (179 lines: `awk 'END{print NR}' e0.mc/verify_full.log`). It is the stage log
  of `verify.sh`, not a raw test log (D-26); the name scan of the file prints 0 hits.
- **Oracle pin:** `7f818006e371188e5717fd18d74d18a420747fc6` (stage `preflight-oracle`; `scripts/pcgen-oracle-pin.env`).

## Result

`RESULT: PASS`. **53 of 53 stages passed, 0 failed**; `verify.sh --list` names 53 stages.

```bash
cd docs/stc/stc-47-pcgen-import/artifacts/epic_0
awk '/^    (PASS|FAIL)  /{n[$1]++} END{print n["PASS"]+0, n["FAIL"]+0}' e0.mc/verify_full.log      # 53 0
python3 -c "import re;print(sum(bool(re.match(r'^    (PASS|FAIL)  ',l)) for l in open('e0.mc/verify_full.log')))"   # 53 (second count)
bash ../../../../../scripts/verify.sh --list | awk '$2=="yes"||$2=="no"{n++} END{print n}'               # 53
awk '/test result: FAILED/{n++} END{print n+0}' e0.mc/verify_full.log                              # 0
```

## `test result: FAILED` lines, by suite

**0 lines.** No suite failed, so there is nothing to attribute. The stage log holds no `Running` line: each
cargo stage's result line below carries its own suite and test counts, and `verify.sh` fails a stage whose log
holds a `test result: FAILED` line or whose executed-suite count is short.

## Every stage's result line

| # | Stage | Result | Result line |
|---|---|---|---|
| 1 | `preflight-disk` | PASS | disk budget OK |
| 2 | `preflight-oracle` | PASS | oracle at pin 7f818006e371188e5717fd18d74d18a420747fc6 |
| 3 | `oracle-pin-selftest` | PASS | 16 passed, 0 failed |
| 4 | `producer-selftest` | PASS | 30 cases passed |
| 5 | `doneness-selftest` | PASS | 5 cases passed |
| 6 | `package-name-guard-selftest` | PASS | 29 cases passed |
| 7 | `package-name-guard` | PASS | no class rose above the baseline |
| 8 | `name-terms` | PASS | name-terms: 1 of 5 folders present, 3 files scanned, 0 hits |
| 9 | `slow-list-check` | PASS | slow tier: 376 listed tests, every one marked |
| 10 | `doc-links-selftest` | PASS | 7 cases passed |
| 11 | `doc-links` | PASS | 0 broken relative links in docs/**/*.md |
| 12 | `test-inventory` | PASS | 10 selftest cases; ok: 1374 units = 1374 inventory rows |
| 13 | `pi-redaction-selftest` | PASS | 49 cases passed |
| 14 | `provenance-selftest` | PASS | 32 cases passed |
| 15 | `reachability-audit-selftest` | PASS | 11 cases passed |
| 16 | `reachability-audit` | PASS | reachable ceiling 100.00% |
| 17 | `groundtruth-guard-selftest` | PASS | 17 cases passed |
| 18 | `supersession-gate-selftest` | PASS | 16 cases passed |
| 19 | `shape-coverage-standing-gate-selftest` | PASS | 20 cases passed |
| 20 | `shape-coverage-standing-gate` | PASS | population=2485 unclassified=0 no_record=0 corpus_sha=7f818006e371188e5717fd18d74d18a420747fc6 |
| 21 | `cycle-scope-gate-selftest` | PASS | 51 cases passed |
| 22 | `missing-engine-tables` | PASS | population=0 kinds=0 |
| 23 | `corpus-bundle` | PASS | files_copied=14029 pattern_sync=ok scoped_residue_hits=0 full_gate=live_files=0 live_hits=0 verdict=PASS |
| 24 | `tauri-resources-tracked` | PASS | resources_checked=16 verdict=PASS |
| 25 | `pcgen-residue-gate` | PASS | live_files=0 live_hits=0 verdict=PASS |
| 26 | `crate-wall` | PASS | 0 codex-ingest in normal+build graph, dep direction codex-ingest->codex confirmed, manifest + residue gate clean |
| 27 | `token-coverage-selftest` | PASS | 26 cases passed |
| 28 | `token-coverage` | PASS | non_done=0 tokened=0 token_less=0 refused=0 refused_non_done=0 token_types=232 shapes=0 verdict=PASS |
| 29 | `pi-sweep` | PASS | 17 hits over src/rules_core/rules_catalog (1) + data/rules_tables (16), 16 baseline rows, 0 package stamps disagree |
| 30 | `declared-pi-audit` | PASS | clean |
| 31 | `audit-selftest` | PASS | 28 passed, 0 failed |
| 32 | `reclaim-selftest` | PASS | 13 passed, 0 failed |
| 33 | `driver-selftest` | PASS | 9 passed, 0 failed |
| 34 | `corpus-sweep-selftest` | PASS | 15 passed, 0 failed |
| 35 | `corpus-trap-audit-selftest` | PASS | 14 passed, 0 failed |
| 36 | `root-lib` | PASS | 3284 passed |
| 37 | `root-full` | PASS | 6969 passed across 16 suites, all 10 tests/*.rs suites executed |
| 38 | `ingest-full` | PASS | 1858 passed across 176 suites, all 122 tests/*.rs suites executed |
| 39 | `packs-full` | PASS | codex-pack: 14 passed across 2 suites |
| 40 | `desktop` | PASS | 1579 passed |
| 41 | `slow` | PASS | slow tier root: 99 of 99 listed tests passed; cargo exit 0;slow tier desktop: 277 of 277 listed tests passed; cargo exit 0; |
| 42 | `corpus-sweep` | PASS | 48727 records examined of 51523 read, 413346 tokens compared (9 synthesized), 51463 digests checked, 0 findings |
| 43 | `sheet-rules-check` | PASS | records=49450 converted=49450 refused=0 rules=75540 var_tables=6350 verdict=PASS (149.2s) |
| 44 | `sf-sheet-rules-check` | PASS | package: records=8582 converted=8582 refused=0 rules=11416 var_tables=238 verdict=PASS (9.8s); corpus: records=8582 redacted=289 renamed=137 description_redacted=192 files=8590 verdict=PASS |
| 45 | `rules-schema-check` | PASS | 3 schemas regenerate byte-equal; 3 schema tests pass |
| 46 | `corpus-trap-audit` | PASS | records_examined=27681 defects[wiring-class-mismatch=0 disabled-line=165 key-differs-from-name=650 mod-record=2117 shared-name-distinct-records=249] traps=407 — all defect kinds at their registered counts |
| 47 | `supersession-gate` | PASS | 116 objects, all clean |
| 48 | `frontend-install` | PASS | npm ci |
| 49 | `frontend-test` | PASS | 231/231 files |
| 50 | `frontend-typecheck` | PASS | tsc --noEmit clean |
| 51 | `clippy` | PASS | root:0 desktop:0 ingest:0 warnings, 0 errors |
| 52 | `class-dump` | PASS | 31/31 computing |
| 53 | `class-census` | PASS | ids=137 computed=63 prestige_alone_blocked=74 mix_panel_computed=185 prestige_mix_computed=68; OK class-coverage table matches the census (ids=137 computed=63 prestige_swept=74 mix_panel_computed=185 of 185) |

## The numbers a later merge check compares

| Stage | Figure at this base |
|---|---|
| `root-lib` | 3284 passed |
| `root-full` | 6969 passed across 16 suites, all 10 tests/*.rs suites executed |
| `ingest-full` | 1858 passed across 176 suites, all 122 tests/*.rs suites executed |
| `packs-full` | codex-pack: 14 passed across 2 suites |
| `desktop` | 1579 passed |
| `slow` | slow tier root: 99 of 99 listed tests passed; cargo exit 0;slow tier desktop: 277 of 277 listed tests passed; cargo exit 0; |
| `corpus-sweep` | 48727 records examined of 51523 read, 413346 tokens compared (9 synthesized), 51463 digests checked, 0 findings |
| `sheet-rules-check` | records=49450 converted=49450 refused=0 rules=75540 var_tables=6350 verdict=PASS (149.2s) |
| `frontend-test` | 231/231 files |
| `clippy` | root:0 desktop:0 ingest:0 warnings, 0 errors |
| `class-dump` | 31/31 computing |
| `class-census` | ids=137 computed=63 prestige_alone_blocked=74 mix_panel_computed=185 prestige_mix_computed=68; OK class-coverage table matches the census (ids=137 computed=63 prestige_swept=74 mix_panel_computed=185 of 185) |

Each figure is the stage's own result line: `awk '/^    PASS  <stage> /' e0.mc/verify_full.log`. A later run with
fewer passed tests in a stage, fewer executed suites, or a stage missing from its summary is a regression against
this baseline even when that run prints `RESULT: PASS`.

## Baseline notes printed by the run (not failures)

- BASELINE_INGEST_FULL_TESTS baseline is stale: 1856 recorded, 1858 measured. Update scripts/verify-baselines.env.
- BASELINE_DESKTOP_TESTS baseline is stale: 1578 recorded, 1579 measured. Update scripts/verify-baselines.env.

`scripts/verify-baselines.env` is a `gate` file and E0.MC holds no `gate` token, so the two figures are not
updated here. The next card that holds `gate` (E4.2) updates them; until then every full verify prints the same
two notes.

## What this baseline does not cover

- `verify.sh --release` (E7.1 runs it in the release check's own tree); the UI smoke and the `linux-build-check`
  workflow (DoD row 10; E7.1 and E7.5).
- The 38 local sample files and the operator's file: a guest holds neither, so no stage of this run read them.
- A warm build folder: the 6982 s is a cold run on a wiped guest. A warm run is shorter and is not measured here.
- A local run on the lead box: every stage ran on guest test-01.
