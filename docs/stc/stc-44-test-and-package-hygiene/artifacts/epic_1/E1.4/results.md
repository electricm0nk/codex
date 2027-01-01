# E1.4 nextest trial results

Tree `b0fc97aa9d` (lane speed), cargo-nextest 0.9.87, config profile (`.cargo/config.toml`), `pgrep -x cargo` = 0
before each run. Raw logs: `/home/ubuntu/cargo-target/stc44-speed-logs/e14/{root,desktop,desktop2}.log`; extracts
beside this file (`key-lines.txt`, `meta.txt`, `cargo-samples.txt`, `*-tests.tsv.gz`).

| Suite | Runner | Tests run | Passed | Failed | Skipped/ignored | Build s | Run s | Source |
|---|---|---:|---:|---:|---:|---:|---:|---|
| root | `cargo test --locked --workspace --no-fail-fast` (E3.MC, `24780a3d5d`) | 8711 | 8711 | 0 | 166 | 433.8 | 513.9 | `epic_3/E3.MC/timing-root.json` |
| root | `cargo nextest run --locked --workspace --no-fail-fast` | 8711 | 8711 | 0 | 166 | 395.4 | 4563.7 | `key-lines.txt` Summary line |
| desktop | `cargo test --locked --no-fail-fast` (E3.MC) | 1522 (+2 harness-free) | 1522 | 0 | 271 | 719.0 | 206.4 | `epic_3/E3.MC/timing-desktop.json` |
| desktop | `cargo nextest run --locked --no-fail-fast` | — | — | — | — | 721 | 0 | exit 104: `creating test list failed` on `old_save_loads_unchanged` (`harness = false`) |
| desktop | `cargo nextest run … --bins --test <the 5 libtest targets>` | 1522 | 1522 | 0 | 271 | 25.3 (warm) | 1052.6 | `key-lines.txt` Summary line |

Doc tests: root 0 (`Doc-tests codex` and `Doc-tests codex_ingest` both `running 0 tests` in E3.MC's root.log);
desktop has none (bin crate).

Decision: **REJECTED.** Counts are equal, but nextest's run step is 8.88x slower at root (4563.7 / 513.9 s) and
5.10x slower on desktop (1052.6 / 206.4 s), and it cannot run the desktop `harness = false` target at all.
`scripts/verify.sh` and `.github/workflows/pr-tests.yml` are unchanged.

Mechanism: nextest runs each test in its own process. The codex lib tests load shared fixtures once per process,
so each test pays that load: mean per-test time 12.40 s at root (sum 108,028 s over 8711 tests) and 16.52 s on
desktop (sum 25,138 s over 1522), against a whole-suite cargo-test run step of 513.9 s / 206.4 s.
