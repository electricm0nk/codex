# Timing baseline (E0.1)

**The cause, in one sentence:** CI is faster because it builds the tests with optimisation on
(`CARGO_PROFILE_TEST_OPT_LEVEL: "1"` and debuginfo off in `.github/workflows/pr-tests.yml`) and the local suite
builds them at opt-level 0: on this box, with the box quiet, the same root run took **11,813 s** at the local
profile and **3,458 s** with CI's profile variables set.

It is not skipped tests. CI runs the same 8,890 root tests and 1,789 desktop tests as the local run, and ignores
the same 70 and 4 (skip-difference count below: 0 each way). Seven root suites do take a skip branch inside a
passing test in CI (list below). That is 222.5 s of local run time, a small part of the gap.

## Measurements

Instrument: `scripts/test_timing.py` (test: `python3 -m unittest scripts/tests/test_test_timing.py`, 5 tests).
Box: 24 CPUs, `jobs = 6` from `.cargo/config.toml`, libtest's default thread count (24). Each run started with
`pgrep -x cargo | awk 'END{print NR}'` = 0 (`cargo_processes_before` in each JSON). Commands are in
`E0.1/drive.sh.txt`. Each run is the suite's own `cargo test --locked [--workspace] --no-fail-fast`. Build is the
same command with `--no-run`. Link is every `cc` link call during that build.

| Run | Build s | Link wall s (calls; summed s) | Run s | Tests run / ignored | Source file |
|---|---:|---:|---:|---|---|
| root, local, cold | 461.7 | 352.9 (555; 1,297.4) | 11,813.3 | 8,890 / 70 | `E0.1/local-root-cold.json` |
| root, local, warm | 2.3 | 0 (0) | 11,191.4 | 8,890 / 70 | `E0.1/local-root-warm.json` |
| root, local, **CI profile**, cold | 430.6 | 109.0 (555; 140.8) | **3,457.9** | 8,890 / 70 | `E0.1/local-root-ci-profile-cold.json` |
| root, CI (run 46445725217) | 245.3 | n/a, not in the log | 1,927.3 | 8,890 / 70 | `E0.1/ci-root.json` |
| desktop, local, cold | 437.0 | 54.1 (160; 60.2) | 4,168.9 | 1,789 / 4 | `E0.1/local-desktop-cold.json` |
| desktop, local, warm | 54.8 | 35.5 (14; 42.8) | 4,514.1 | 1,789 / 4 | `E0.1/local-desktop-warm.json` |
| desktop, CI (run 46445725217) | 162.4 | n/a | 1,452.5 | 1,789 / 4 | `E0.1/ci-desktop.json` |

Re-derive one row: `python3 -c "import json;r=json.load(open('E0.1/local-root-cold.json'));print(r['build_seconds'],r['link_seconds_wall'],r['run_seconds'])"`.
All runs merged: `timing-baseline.json`, built from `E0.1/*.json` with the per-suite lists dropped. The merge
command is in the receipt.
CI figures: `python3 scripts/test_timing.py ci <job log> --out-dir E0.1`, job log from
`gh api repos/electricm0nk/codex/actions/jobs/141942683019/logs`. Build is step start to cargo's `Finished`
line. Run is `Finished` to the next step. These add up to GitHub's step times: 2,172 s and 1,615 s.

Tests run and ignored are counted twice, and the two counts agree. The first count is the `test result:` lines
(`counts`). The second is the per-test lines: `gunzip -c E0.1/<f>.tsv.gz | awk -F'\t' '{c[$3]++} END{print c["ok"], c["ignored"]}'`.
For the CI log only the second count is valid (see "CI log streams" below).

### Where the gap is

- **Run time is the gap. Build time is not.** At the local profile, the root run is 11,813 s and the root build
  is 462 s. Desktop: run 4,169 s, build 437 s.
- **The profile accounts for 8,355 s of the 9,886 s root run-time gap.** 11,813 − 3,458 = 8,355, and
  11,813 − 1,927 = 9,886. That is 84.5 %.
  Largest suite: `unittests src/lib.rs [codex]` (3,256 tests) took 2,912 s locally, 667 s with the CI profile,
  and 800 s in CI.
- **A 1,531 s remainder (3,458 − 1,927) is not the profile.** It is in long suites with a single test or a few.
  `class_census` took 223 s with the CI profile locally and 84 s in CI. `class_proficiency_line_gate` took 164 s
  and 79 s. `sheet_rule_convert_gate` took 157 s and 75 s. The lib suite, which runs many tests at once, is
  *faster* here (667 s against 800 s). Per-core speed of this guest against the GitHub runner is the likely
  reading. **That is an estimate.** No run measured it.
- **Link time:** 353 s of the 462 s cold root build at the local profile (76 %). With CI's profile it is 109 s,
  because debuginfo is off. Input for E1.2 (mold).
- **Desktop under the CI profile was not timed locally.** The desktop ratio (4,169 s local against 1,453 s CI) is
  consistent with the same cause, but this card does not show it.

## Skip-difference list

**Tests that run locally and are skipped (ignored) or absent in CI: 0. The reverse: 0.** Both workspaces.

```
python3 scripts/test_timing.py diff <(gunzip -c E0.1/local-root-cold.tsv.gz) <(gunzip -c E0.1/ci-root.tsv.gz)
python3 scripts/test_timing.py diff <(gunzip -c E0.1/local-desktop-cold.tsv.gz) <(gunzip -c E0.1/ci-desktop.tsv.gz)
```

Each prints `a_only 0` and `b_only 0`. Predicate: a test name counts as "runs" when its line is `ok` or `FAILED`
(not `ignored`). Names are compared with their counts, so a name that appears in two suites is compared twice.

**Tests that pass in both places but take a skip branch in CI.** libtest captures the `[skip]` / `SKIPPED:`
message of a passing test, so neither log shows it. Suite time does show it. Predicate: local time ≥ 5 s with the
CI profile, and CI time ≤ 10 % of local. Seven root suites match, 222.5 s locally. Command: the receipt's
"Figures" row.

| Suite | Local s (CI profile) | CI s | Skip guard in the source |
|---|---:|---:|---|
| `crates/codex-ingest/tests/pcgen_runner_smoke.rs` | 57.9 | 0.011 | `[skip] … real PCGen engine not runnable` |
| `crates/codex-ingest/tests/sd26_pcgen_runner.rs` | 36.3 | 0.002 | same |
| `crates/codex-ingest/tests/v06_wizard_pilot_case_verification.rs` | 32.6 | 2.237 | same family |
| `crates/codex-ingest/tests/sd27_advanced_race_guide_parity.rs` | 29.9 | 0.002 | PCGen runnable check |
| `crates/codex-ingest/tests/sd27_pathfinder_unchained_parity.rs` | 29.5 | 0.002 | same |
| `crates/codex-ingest/tests/sd26_pilot_case_verification.rs` | 28.9 | 0.002 | same |
| `crates/codex-ingest/tests/pcg_import_operator_file.rs` | 7.4 | 0.002 | `SKIPPED: operator .pcg absent` |

Desktop has no suite that matches the predicate. Seventeen `.rs` files carry a guard of this kind:
`git grep -lE 'eprintln!\("\[skip\]|SKIPPED:|not runnable' -- '*.rs' | awk 'END{print NR}'`. In the other 10, the
skip branch is not visible at suite level, so it is not measured. This goes to E0.G as a finding
(`technical-design.md §2`). Making CI run these tests needs Java and the PCGen engine on the runner. That is new
infrastructure.

## Other findings

- **The desktop crate rebuilds on every `cargo test` in a worktree.** `apps/desktop/src-tauri/build.rs` prints
  `cargo:rerun-if-changed=../../../.git/HEAD`. In a git worktree `.git` is a file, so that path does not exist,
  and cargo re-runs the build script every time. The warm desktop build took 54.8 s, with 14 link calls, and the
  run phase compiled `codex-desktop` again (41.9 s). Evidence: `grep -c 'Compiling codex-desktop'` on the warm
  desktop log gives 2. Every lane and the release check run in worktrees. This is a card for E0.4 to size.
- **CI log streams.** GitHub writes cargo's `Running` line (stderr) and the test output (stdout) as two streams.
  A `test result:` line therefore often lands under the next suite. In this run, CI's result-line totals read
  8,711 passed, against 8,890 per-test lines. The instrument counts CI tests from the per-test lines, and its diff
  keys on test names.

## Does not cover

- **Suites not timed:** the frontend (`npm run typecheck`, `npm test`), the UI smoke suite, `scripts/verify.sh`'s
  non-cargo stages, and `ingest-full` on its own. `ingest-full` runs inside the root `--workspace` run and is
  counted there.
- **Not run:** desktop under the CI profile (see above). Each configuration was run once, so there is no
  run-to-run variance figure. The two root runs at the local profile differ by 622 s (5 %).
- **CI cold build:** CI restores dependencies from `rust-cache`, so its 245 s build is a warm-dependency build.
  No CI run without a cache was read.
- **Per-test time:** doc tests and the harness-less `old_save_loads_unchanged` (2 tests) have none. A per-test time is
  wall time while up to 24 tests share the CPUs, so it is not CPU cost. The slowest root test took 2,912 s, the
  whole length of the lib suite.
- **Quiet box:** the box was quiet at the start of every run. A second cargo process was seen during two runs:
  `root-cold` (9 of 205 one-minute samples) and `desktop-cold` (4 of 77). The other three runs saw none. The cause
  figure holds on the clean runs too: `root-warm` (0 busy samples) took 11,191 s, against 3,458 s with the CI
  profile (0 busy samples). Counts: `E0.1/cargo-load-samples.log`, command in the
  receipt. macOS and Windows are not measured.
