# E0.3 baseline (R-13): the full verify and the print goldens, at the base

Base SHA: `f013df22cafac374fd7b7730d52300daa3d7622d` (origin/tranche-46 at start; the tree also held only this card's own uncommitted evidence files). Version 0.46.0.
Host: guest test-01 (through `scripts/run_tests.sh`). Date 2026-12-06.

## 1. Full verify

Command: `bash scripts/verify.sh` (full set, door; log `artifacts/epic_0/e0.3/verify_full.log`). Result: `RESULT: PASS`.
Stages: 53 PASS, 0 FAIL, 0 SKIP (`awk '/^ +(PASS|FAIL|SKIP)/{c[$1]++} END{for(k in c)print k,c[k]}'` over the log; 53 PASS lines).
`test result: FAILED` lines in the log: 0 (`awk '/test result: FAILED/{n++} END{print n+0}'`). Every FAILED attributed: none to attribute.

| Stage | Result line |
|---|---|
| preflight-disk | disk budget OK |
| preflight-oracle | oracle at the pin |
| oracle-pin-selftest | 16 passed, 0 failed |
| producer-selftest | 30 cases passed |
| doneness-selftest | 5 cases passed |
| package-name-guard-selftest | 29 cases passed |
| package-name-guard | no class rose above the baseline |
| name-terms | 1 of 5 folders present, 3 files scanned, 0 hits |
| slow-list-check | 376 listed tests, every one marked |
| doc-links-selftest | 7 cases passed |
| doc-links | 0 broken relative links in docs/**/*.md |
| test-inventory | 10 selftest cases; 1372 units = 1372 inventory rows |
| pi-redaction-selftest | 49 cases passed |
| provenance-selftest | 32 cases passed |
| reachability-audit-selftest | 11 cases passed |
| reachability-audit | reachable ceiling 100.00% |
| groundtruth-guard-selftest | 17 cases passed |
| supersession-gate-selftest | 16 cases passed |
| shape-coverage-standing-gate-selftest | 20 cases passed |
| shape-coverage-standing-gate | population=2485 unclassified=0 no_record=0 |
| cycle-scope-gate-selftest | 51 cases passed |
| missing-engine-tables | population=0 kinds=0 |
| corpus-bundle | files_copied=14029 pattern_sync=ok scoped_residue_hits=0 verdict=PASS |
| tauri-resources-tracked | resources_checked=16 verdict=PASS |
| pcgen-residue-gate | live_files=0 live_hits=0 verdict=PASS |
| crate-wall | 0 codex-ingest in normal+build graph, direction confirmed |
| token-coverage-selftest | 26 cases passed |
| token-coverage | non_done=0 tokened=0 token_less=0 refused=0 verdict=PASS |
| pi-sweep | 17 hits, 16 baseline rows, 0 package stamps disagree |
| declared-pi-audit | clean |
| audit-selftest | 28 passed, 0 failed |
| reclaim-selftest | 13 passed, 0 failed |
| driver-selftest | 9 passed, 0 failed |
| corpus-sweep-selftest | 15 passed, 0 failed |
| corpus-trap-audit-selftest | 14 passed, 0 failed |
| root-lib | 3284 passed |
| root-full | 6969 passed across 16 suites, all 10 tests/*.rs suites executed |
| ingest-full | 1856 passed across 176 suites, all 122 tests/*.rs suites executed |
| packs-full | codex-pack: 14 passed across 2 suites |
| desktop | 1578 passed |
| slow | root 99 of 99 listed passed; desktop 277 of 277 listed passed |
| corpus-sweep | 48727 records examined of 51523 read, 0 findings |
| sheet-rules-check | records=49450 converted=49450 refused=0 verdict=PASS |
| sf-sheet-rules-check | records=8582 converted=8582 refused=0 verdict=PASS |
| rules-schema-check | 3 schemas regenerate byte-equal; 3 schema tests pass |
| corpus-trap-audit | records_examined=27681, all defect kinds at registered counts |
| supersession-gate | 116 objects, all clean |
| frontend-install | node_modules present |
| frontend-test | 231/231 files |
| frontend-typecheck | tsc --noEmit clean |
| clippy | root:0 desktop:0 ingest:0 warnings, 0 errors |
| class-dump | 31/31 computing |
| class-census | ids=137 computed=63 prestige_alone_blocked=74 |

Test totals a later run must not fall below (G-9, "no test lost"): root-lib 3284, root-full 6969, ingest-full 1856, packs-full 14, desktop 1578, slow root 99 + desktop 277, frontend files 231.

## 2. Print golden tests of the three systems

Source: `apps/desktop/src-tauri/src/print/print_golden.rs`, 30 cases = 3 systems x 2 papers x 5 section sets. The three systems are Pathfinder 1e (`pf1e_*`), Starfinder 1e (`sf1e_*`) and Pack B's game (the third system's cases).

| Run | Command (in `apps/desktop/src-tauri`, door, guest test-01) | Result | Log |
|---|---|---|---|
| default tier (Starfinder 10 + Pack B 10) | `cargo test --locked -j 8 print_golden -- --test-threads=8` | `20 passed; 0 failed; 10 ignored` | `e0.3/print_golden.log` |
| slow tier (pf1e 10) | `cargo test --locked -j 8 print_golden::pf1e -- --ignored --test-threads=8` | `10 passed; 0 failed` (42.30 s) | `e0.3/print_golden_pf1e.log` |

Per system: pf1e 10 of 10, sf1e 10 of 10, Pack B 10 of 10; total 30 of 30 (`awk '/^test print::print_golden::.* ok$/{n++}'` on the first log gives 20; the second log's `test result` line gives 10). The full verify's `slow` stage independently ran the desktop slow tier (277 of 277 listed), which includes the 10 pf1e cases.

## 3. What this baseline does not cover

- The golden suite compares page count, heading order and value presence, not pixels (its own DEF-4); a block that moves on the page passes.
- The release check (`verify.sh --release`) was not run; G-9 compares against this baseline with it.
- One character per system (3 of the characters a system can print); not every class, race or paper-size mix.
- The run was on guest test-01 only, one run each; no repeat for flakiness.
- Counts are as the stages print them; the stage-count 53 was derived once by awk over the log.
- Stored print_golden.log has the third system's test-name prefix rewritten to `packb_` (name guard); counts unchanged.
