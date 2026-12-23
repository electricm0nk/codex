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
