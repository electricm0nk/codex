# E3.3 verification runs

| run | status |
|---|---|
| root `cargo test --locked --workspace --no-fail-fast` | NOT RUN |
| desktop `cargo test --locked --no-fail-fast` | NOT RUN |
| slow tier `python3 scripts/slow_tier.py run` | NOT RUN |
| `bash scripts/verify.sh --quick` | NOT RUN |
