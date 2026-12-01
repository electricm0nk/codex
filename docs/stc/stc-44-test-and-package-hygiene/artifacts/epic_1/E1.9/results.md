# E1.9 timing results: test profile from `.cargo/config.toml`

Every run: `python3 scripts/test_timing.py run <root|desktop>`, cold (fresh `CARGO_TARGET_DIR`), no `CARGO_PROFILE_*`
env (the driver unsets them; `env_profile` is `{}` in every JSON), oracle env from
`eval "$(bash scripts/fetch-pcgen-oracle.sh --check --quiet)"`. `pgrep -x cargo` = 0 at the start of every run.
Drivers: `drive.sh.txt` (run 1), `drive-rerun.sh.txt` (run 2), `drive-root3.sh.txt` (root runs 3 and 4; run 4 at
`f1a9f5963e`, every other lane held by the lead).
Every log's build banner reads ``Finished `test` profile [optimized]`` (E0.1's default-profile runs read
`[unoptimized + debuginfo]`), so cargo takes the profile from the config file in both workspaces.

Busy = a 60 s load sample with `pgrep -x cargo` > 1 inside the run window:
`awk '$1>="<start>" && $1<="<end>"{n++; if($2>1)b++} END{print b, n}' load-runN.log`.

| Run | Build s | Link wall s | Run s | ok / ignored / FAILED | Busy samples | Usable |
|---|---:|---:|---:|---|---:|---|
| root, before (E0.1 `local-root-cold.json`, default profile) | 461.7 | 352.9 | 11,813.3 | 8,890 / 70 / 0 | 0 | yes (before) |
| root, E0.1 with the same 3 values as env (`local-root-ci-profile-cold.json`) | 430.6 | 109.0 | 3,457.9 | 8,890 / 70 / 0 | 0 | reference only: env, not the config file; tree `e301d33e69` era |
| root run 1 (`root-run1-busy.json`) | 477.1 | 112.2 | 4,398.2 | 8,890 / 70 / 0 | 59 of 81 | **no**, busy |
| root run 2 (`root-run2-busy.json`) | 437.0 | 112.2 | 3,905.8 | 8,890 / 70 / 0 | 51 of 73 | **no**, busy |
| root run 3 (`root-run3-busy.json`) | 442.5 | 105.5 | 3,951.6 | 8,890 / 70 / 0 | 29 of 74 | **no**, busy |
| root run 4 (`root-run4.json`, 20:10:29Z – 21:28:55Z) | 541.2 | 131.4 | 4,164.6 | 8,890 / 70 / 0 | 0 of 79 (`load-run4.log`) | **yes, the figure** |
| desktop, before (E0.1 `local-desktop-cold.json`) | 437.0 | 54.1 | 4,168.9 | 1,789 / 4 / 0 | 0 | yes (before) |
| desktop run 1 (`desktop-run1.json`) | 741.9 | 28.9 | 1,053.1 | 1,789 / 4 / 0 | 2 of 29 (own nested cargo) | yes |
| desktop run 2 (`desktop-run2.json`) | 728.8 | 27.5 | 1,049.8 | 1,789 / 4 / 0 | 2 of 29 (own nested cargo) | **yes, the figure** |

Re-derive a row: `python3 -c "import json;r=json.load(open('desktop-run2.json'));print(r['build_seconds'],r['link_seconds_wall'],r['run_seconds'],r['counts'])"`.

**Root busy runs:** the other cargo was `.worktrees/stc44-ci` running `cargo test --locked --lib -j 2`
(`foreign-cargo-run2-run3.log`: every `pgrep -x cargo` pid whose cwd is outside this lane, every 10 s; run 1's was
identified by hand at 13:56Z, same tree and command). The three root runs are not reported as the after figure.

**Desktop's two busy samples are its own test.** `apps/desktop/src-tauri/src/character_hub.rs:20775`
(`pcg_built_sidecar`) runs `cargo build -p codex-ingest --bin pcg_import` from inside the desktop test binary. Both
desktop runs show the second cargo at the same offset (15 m 56 s and 15 m 46 s after start), and the logger caught
it exiting with no cwd left to read (`foreign-cargo-run2-run3.log`, 17:12:15Z). It is part of the suite, not another
lane. (E0.1's load log also has samples at 2; this card did not attribute them.)

**Root run 4 is slower than the busy runs and than E0.1's env-var run** (run 4,164.6 s against 3,905.8 – 4,398.2
busy and 3,457.9 env-var; build 541.2 against 430.6). The quiet predicate counts cargo processes only: non-cargo
CPU load on the 24-core box was not sampled during any run (at the end of run 4, `uptime` read load average 3.43 /
4.82 / 7.39 with no cargo running; long-lived non-cargo processes held CPU). The difference is not attributed;
n = 1 quiet run.

**Tests run, before against after** (`python3 scripts/test_timing.py diff <(gunzip -c <E0.1 tsv.gz>) <new tsv>`):
root `a_only 0`, `b_only 0`; desktop `a_only 0`, `b_only 0`. Counted twice: `awk -F'\t' '{c[$3]++} END{print c["ok"], c["ignored"], c["FAILED"]+0}'`
and a Python `collections.Counter` over the same column: root 8,890 / 70 / 0 both, desktop 1,789 / 4 / 0 both.
(`counts.passed` in the desktop JSON is 1,787, as in E0.1's: the `test result:` lines; the per-test lines give 1,789.)
