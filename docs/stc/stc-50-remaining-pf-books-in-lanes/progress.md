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
- 2026-12-22 P0 (CODEX-203) Done: pilot on today's tools, two books (`dragon_empires_gazetteer` 42 records, `pathfinder_society_field_guide` 518); about 14 min wall for both, cold cargo build 201 s and 2.3 GB, largest generator run 471 MB; the 14-row list of shared-file touches for B1 is at the top of `artifacts/lanes/p0-pilot.md`.

## Batches

| Batch | Lanes Done | PR | Check | Merged | Alpha |
|---|---|---|---|---|---|

## Open blockers

Questions for the operator only (D-2). Card lines go in the cycle log, never here.

## Operator replies

- 2026-12-22 (OPERATOR): version `0.50.x` (D-12: J1 sets `0.50.0`); waiting cards out; no knowledge graph. The operator asked what the card deck is; it stays out until the operator says otherwise (OPEN-4).
- 2026-12-22 (lead): go. The operator answered the lead's start question with these rulings. Run 1: P0, B1, B4, B5 at once; B2 then B3 after B1.
