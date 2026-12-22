---
title: STC-50 — progress
artifact_type: progress
bundle_id: STC-50
date: 2026-12-22
---

# STC-50 — progress

Only the lead writes this file. Card state lives in YouTrack (`youtrack.md`).

## Launch values (set after P0, decisions.md D-9)

| Value | Start (lead's estimate) | Set after the pilot | Source |
|---|---|---|---|
| Time box per lane | 45 min | | P0 receipt |
| Lanes in flight | 8 | | P0 receipt (peak memory) |
| Join fix time box | 2 h | | |

## Cycle log

- 2026-12-22 package built (`tranche-50`). No card started.
- 2026-12-22 B4 (CODEX-207) Done: root sweep `--no-fail-fast` in `pr-tests.yml`; `concurrency` with `cancel-in-progress: true` keyed per PR on the 7 pull request workflows that lacked it; test `scripts/tests/test_pr_tests_workflow.py` (class `Concurrency`).

## Batches

| Batch | Lanes Done | PR | Check | Merged | Alpha |
|---|---|---|---|---|---|

## Open blockers

Questions for the operator only (D-2). Card lines go in the cycle log, never here.

## Operator replies

- 2026-12-22 (OPERATOR): version `0.50.x` (D-12: J1 sets `0.50.0`); waiting cards out; no knowledge graph. The operator asked what the card deck is; it stays out until the operator says otherwise (OPEN-4).
- 2026-12-22 (lead): go. The operator answered the lead's start question with these rulings. Run 1: P0, B1, B4, B5 at once; B2 then B3 after B1.
