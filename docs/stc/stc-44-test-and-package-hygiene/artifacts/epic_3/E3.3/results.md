# E3.3 verification runs

Logs under `/home/ubuntu/cargo-target/stc44-tests-logs/` (lane log folder, not committed).

| run | status |
|---|---|
| root `cargo test --locked --workspace --no-fail-fast` | 8710 passed, 1 failed (`tests/sd26_identifier_discipline_audit.rs`, this card's own comment; fixed, suite re-run alone: 1 passed) — `after-root-run.log`, `rerun-identifier-audit.log` |
| desktop `cargo test --locked --no-fail-fast` | 1522 passed, 0 failed, 271 ignored — `after-desk-run.log` |
| slow tier `python3 scripts/slow_tier.py run` | root 97 of 97, desktop 267 of 267 passed, cargo exit 0 both; exit 1 from a tally false positive (harness = false binary), fixed — `slow-run.log` |
| slow tier desktop re-run after the fix | 267 of 267 passed, exit 0 — `slow-run-desktop-r2.log` |
| `bash scripts/verify.sh --quick` | 37 passed, exit 0 — `verify-quick.log` |
| frontend `npm test` / `npm run typecheck` | 230/230 files / clean |
| clippy root `--workspace --tests` / desktop `--tests` | exit 0, 0 warnings each |
