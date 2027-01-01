# Timing after Epic 1 (E1.MC)

**Root and desktop default suites together, warm, build + run: 15,762.6 s → 977.0 s (−93.8 %). The E0.G target
(5,900 s; root ≤ 4,100 s, desktop ≤ 1,800 s) is met with 4,923.0 s to spare: root 630.8 s, desktop 346.2 s.**

Most of that drop is not Epic 1. Two changes did most of it: E1.9 (the PR check's test profile, run step
11,813 → 4,165 s at root) and E3.3 (364 slow tests moved out of the default run; their time now sits in the `slow`
stage, which no row here times). The Epic 1 build cards (E1.1 – E1.3) save minutes on a cold or a new-tree build.
They change almost nothing on a warm run.

## The run (one full run, `decisions.md §19`)

Tree `.worktrees/stc44-speed` at `acb5040bf6` (every kept E1 change is in it). The driver is
`E1.MC/drive.sh.txt`: it sources `scripts/compile-cache.sh` (E1.1, `RUSTC_WRAPPER` = `scripts/sccache-rustc.sh`, see
`E1.MC/drive-progress.txt`). It uses the config profile from `.cargo/config.toml` (E1.9: `[profile.test] opt-level = 1,
debug = 0`, no `CARGO_PROFILE_*` env) and the mold linker from the same file (E1.2). The build folder is the lane's
`/home/ubuntu/cargo-target/stc44-speed` (warm: it last built E1.5's tree). Run 2026-12-02 16:18:42Z – 16:35:00Z.

```
python3 scripts/test_timing.py run root    --out root-warm.json    --tests-tsv root-warm.tsv    --log root-warm.log
python3 scripts/test_timing.py run desktop --out desktop-warm.json --tests-tsv desktop-warm.tsv --log desktop-warm.log
```

Quiet box: `cargo_processes_before` = 0 in both JSONs, and `test_timing.py` refuses to start otherwise. During the
run `pgrep -x cargo` was sampled every 15 s: `awk '{print $2}' E1.MC/cargo-samples.txt | sort | uniq -c` → `1 0`,
`64 1`. Only this card's own cargo ran (0 samples above 1).

| Suite | Build s | Run s | Build + run s | Tests run / ignored / failed | Source |
|---|---:|---:|---:|---|---|
| root | 0.9 | 629.9 | **630.8** | 8,711 / 166 / 0 | `E1.MC/root-warm.json` |
| desktop | 73.0 | 273.2 | **346.2** | 1,522 / 271 / 0 (+2 harness-free checks `ok`) | `E1.MC/desktop-warm.json` |
| together | | | **977.0** | | |

Re-derive: `python3 -c "import json;[print(s,r['build_seconds'],r['run_seconds']) for s in ('root','desktop') for r in [json.load(open(f'E1.MC/{s}-warm.json'))]]"`.
Second count of tests: `awk '/test result:/{p+=$5;f+=$7;i+=$9} END{print p,f,i}' <log>` → root `8711 0 166`, desktop
`1522 0 271`. Both match the JSON `counts`.

The desktop warm build (73.0 s) includes one `Compiling codex-desktop` (`grep -c` on the log → 1). The tree's HEAD
had moved since the folder's last desktop build, and E1.10 makes that recompile on purpose.

## Against the target (E0.G, `artifacts/epic_0/run-plan.md §5`)

| | Baseline, warm (E0.1) | Target | After (E1.MC) | Met |
|---|---:|---:|---:|---|
| Root | 11,193.7 | ≤ 4,100 | 630.8 | yes |
| Desktop | 4,568.9 | ≤ 1,800 | 346.2 | yes |
| Together | 15,762.6 | 5,900 | 977.0 (16.6 % of the target) | yes |

`python3 -c "t=630.815+346.22;print(round(t,1),round(100*(t-15762.6)/15762.6,1),round(5900-t,1))"` → `977.0 -93.8 4923.0`.

## Per change: before, after, the command

Each row is the figure the card measured, with its own command and conditions. `§19` cut the per-card full runs, so
E1.1 – E1.3 measured the build step only. Rows are not additive.

| Card | Change | Before → after | Command and conditions | Source |
|---|---|---|---|---|
| E1.9 | test profile = PR check's (`opt-level 1`, `debug 0`) | root build + run 461.7 + 11,813.3 → 541.2 + 4,164.6 s; desktop 437.0 + 4,168.9 → 728.8 + 1,049.8 s | `test_timing.py run`, cold, quiet | `E1.9_cycle_receipt.md` |
| E1.10 | desktop `build.rs` watches the real git HEAD | warm desktop `--no-run` 52.2 → 10.3 s; `Compiling codex-desktop` 1 → 0 | `cargo test --locked --no-run`, warm, worktree | `E1.10_cycle_receipt.md` |
| E1.1 | shared compile cache (sccache) | new tree, empty build folder: root 266.7 → 185.6 s, desktop 709.3 → 436.7 s | `cargo test --locked --no-run` | `E1.1_cycle_receipt.md` |
| E1.2 | mold linker | link time summed per link, cold: root 6.0 → 4.4 s, desktop 19.8 → 16.0 s; wall within noise | `--no-run`, same tree | `E1.2_cycle_receipt.md` |
| E1.3 | release check keeps one warm tree and build folder | second check, `--no-run`: root 191.6 → 0.2 s, desktop 542.6 → 19.9 s | `verify.sh --release` | `E1.3_cycle_receipt.md` |
| E1.4 | cargo-nextest | **rejected**: run step root 513.9 → 4,563.7 s, desktop 206.4 → 1,052.6 s | one nextest run vs E3.MC's `cargo test` | `E1.4_cycle_receipt.md` |
| E1.5 | release check runs resumable shards | `codex-ingest` warm run step 488 → 513 s (+5.1 %); a killed check resumes and does not re-run finished shards | `verify.sh --release` | `E1.5_cycle_receipt.md` |
| E1.6 | PR check: two parallel jobs; docs-only PRs skip | docs-only PR 4,280 → 14 s; code PR 4,209 → 2,858 s | `gh pr checks` / run times | `E1.6_cycle_receipt.md` |
| E1.7 | promotion-evidence check fixed | no timing (correctness card) | — | `E1.7_cycle_receipt.md` |
| E1.8 | `FILES YOU OWN` by script | no timing (process card) | — | `E1.8_cycle_receipt.md` |
| E3.3 (not E1) | 364 slow tests moved to the `slow` stage | root run 4,164.6 (E1.9) → 513.9 s (E3.MC, cold) | `test_timing.py run` | `artifacts/epic_3/E3.MC_cycle_receipt.md` |

## Tests run against E0.1 (acceptance: not lower, or each missing test named)

The count is lower. Root 8,890 → 8,711 (−179). Desktop 1,789 → 1,524 counted the same way (1,522 libtest + the 2
harness-free `old_save_loads_unchanged` checks, which E0.1's 1,789 also counts: `E0.1/local-desktop-cold.json`
`counts.run` = 1787). Every missing test is named by its cause:

- **root: 8,890 − 6 archived − 76 merged away − 97 moved to `slow` = 8,711.** This is E3.3's equation (its receipt,
  "Conservation"), and this run measures 8,711. The names: the 97 slow tests are the `root` rows of
  `scripts/slow-tier.tsv`. The 6 archived tests are in the 3 files E3.3 names (`archived-tests/INVENTORY.tsv`). The 76
  merged-away tests are counted per file in `artifacts/epic_3/E3.3/merge-outcomes.tsv`, and their content now sits in
  the named partner file.
- **desktop: 1,789 − 267 moved to `slow` + 2 added by E1.10 (`watched_git_head_exists`,
  `watched_git_head_is_the_file_git_reports`) = 1,524.** The 267 are the `desktop` rows of `scripts/slow-tier.tsv`.
- **Second implementation, by leaf test name** (`python3 E1.MC/missing_by_leaf.py`; the lists are
  `E1.MC/missing-{root,desktop}.tsv` and the totals are in `missing-*-summary.txt`). Root: 221 names missing, 42 new
  names (E3.4's function renames and the merge partners' new names), net 179. Desktop: 270 missing, 5 new, net 265 =
  267 − 2. By leaf name, 96 of root's 97 slow tests and all 267 desktop slow tests match a `slow-tier.tsv` name. The
  rest is renames. The leaf method cannot tell a rename from a merge, which is why the equation above is the
  authoritative count.

## Does not cover

- **One run** (n = 1) for each suite. The E3.MC cold root run took 513.9 s for the same tests, and this warm one took
  629.9 s. Run-to-run spread is at least 116 s (23 %) and is not modelled. The target holds even at 6× this figure.
- **The `slow` stage** (364 tests) is not timed and not run here. DoD row 2 is the default suites only.
- **Warm only.** A cold run in a new tree is E1.1's build (185.6 + 436.7 s) plus these run steps, which comes to about
  1,525 s. That is an estimate: no cold run was made at this commit.
- **The sharded release path** (E1.5) is not this run. `test_timing.py` runs plain `cargo test`. E1.5 measured the
  shard wrapper's run-step cost at +5.1 % on `codex-ingest`.
- **Not covered at all:** the frontend and `verify.sh`'s non-cargo stages (not timed), macOS and Windows, and CI's
  runners (E1.6's figures are the only CI timing).
