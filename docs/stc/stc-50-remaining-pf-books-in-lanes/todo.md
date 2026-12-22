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
