---
title: STC-50 — todo list (planned entries, decisions.md D-2)
artifact_type: todo-register
bundle_id: STC-50
date: 2026-12-22
---

# STC-50 — todo list

Planned work named at launch by `decisions.md` D-2: an item that did not yield inside its time box. Not a blocker,
not a skip. One row per entry, one YouTrack card each (tag `STC-50-todo`, `relates to CODEX-201`). Lanes never write
this file: a lane puts its entries in `book.json` and its receipt; the batch join copies them here.

| # | What | Where | Command that shows it | Card | From |
|---|---|---|---|---|---|
| T-1 | The test door cannot lease a machine from the test broker | `scripts/run_tests.sh` | `grep -c lab_lease scripts/run_tests.sh` prints 0 | CODEX-345 | intake; STC-48 retro §3 item 7 |
| T-2 | Verify stage `class-dump` is too slow for a batch join and no workflow runs it | `scripts/verify.sh` stage `class-dump` | `timeout 900 bash scripts/verify.sh --local --only class-dump` (exit 124 at 900 s) | CODEX-353 | B5 receipt |
| T-3 | Verify stage `class-census` is in no join list and no workflow runs it; B5 did not measure it | `scripts/verify.sh` stage `class-census` | `grep -n class-census .github/workflows/*.yml` prints nothing | CODEX-354 | B5 receipt |
| T-4 | 12 registration places per book are still written by hand (B2 generates 20 lists); the list is in `artifacts/track-b/B2.md` | the files that receipt names | `python3 scripts/book_onboarding_check.py <id>` | CODEX-355 | B2 receipt |
| T-5 | `book_onboarding_check.py` `PLACES` misses 12 of the generated lists | `scripts/book_onboarding_check.py` | `python3 -c "import sys;sys.path.insert(0,'scripts');import book_registry as B;print(len(B.LISTS))"` | CODEX-356 | B2 receipt |
| T-6 | The batch join makes no spell records: no generator runs from the generated lists | by-hand spell places and a `rules_catalog/<id>/` module per book | `python3 -c "import json;[print(t['what']) for t in json.load(open('data/corpus/dark_markets/book.json'))['todo']]"` | CODEX-357 | J1 receipt |
| T-7 | The batch join makes no monster and monster ability records | `crates/codex-ingest/src/bin/gen_book_cache.rs` `MONSTER_BOOK_SPECS` | same command per book | CODEX-358 | J1 receipt |
| T-8 | The batch join makes no class records (the sheet rules exist through the converter) | no class generator from the lists | same command per book | CODEX-359 | J1 receipt |
| T-9 | The batch join makes no companion records (first book: `aquatic_adventures`) | `gen_book_cache.rs` `companion_book_spec` | same command | CODEX-360 | J1 receipt |
| T-10 | Third-party COPYRIGHT review per joined book | each `book.json` todo | `grep -l COPYRIGHT data/corpus/*/book.json` | CODEX-361 | J1 receipt |
| T-11 | `book_lane.py run` drops the `book.json` registry on a rerun | `scripts/book_lane.py` | `python3 scripts/book_lane.py run --id <id> --pcgen-path <path>; python3 scripts/book_registry.py --check` | CODEX-362 | J1 receipt |
| T-12 | `gen_equipment_gap_tables` rewrites held books' gap tables on every run | the generator | `cargo run --locked --release -p codex-ingest --bin gen_equipment_gap_tables; git status --porcelain data/rules_tables` | CODEX-363 | J1 receipt |
| T-13 | Ignored `class_census` tests pin old class counts | `src/rules_core/class_census.rs` | `grep -n -E '\b(75\|138)\b' src/rules_core/class_census.rs` | CODEX-364 | J1 receipt |
| T-14 | Screen test figures not run after the batch joins | `apps/desktop/scripts/ui-smoke/spec.json` | the screen tests, once after the last batch | CODEX-365 | J1 receipt |
| T-15 | `book_counts.py` `BY_HAND` desktop command uses `--lib`; the crate has none | `scripts/book_counts.py` `BY_HAND` | `cd apps/desktop/src-tauri && cargo test --locked --lib` | CODEX-366 | J1 receipt |
