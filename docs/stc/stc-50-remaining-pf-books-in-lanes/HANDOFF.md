---
title: STC-50 — handoff
artifact_type: handoff
bundle_id: STC-50
date: 2026-12-22
---

# STC-50 — handoff

**Tree:** `.worktrees/stc50-package`, branch `tranche-50`. **Method:** the lead dispatches; agents do the cards
(`workflow-instruction.md`). Nothing has started.

## Start

1. Read `decisions.md` (D-2 and D-3 first), then `epic-breakdown.md §1`, then `workflow-instruction.md`.
2. Ask the operator for go and for OPEN-1 to OPEN-4 (`risks-and-open-questions.md`); go does not wait for them.
3. Run `workflow-instruction.md §1`.

## State (read 2026-12-22)

| Item | Value | Live source |
|---|---|---|
| Cards | 149 subtasks `Open`; intake CODEX-202 `Done` | YouTrack `subtask of: CODEX-201` |
| Board | `Codex STC-50`, sprint `STC-50` holds 151 | `youtrack.md §2` |
| Todo | T-1 (CODEX-345) | `todo.md` |
| Time box, lanes in flight | 45 min, 8 (estimates, set after P0) | `progress.md` |

## Traps

- A lane writes only the D-5 paths. The old tools rewrite other books' files: restore, never commit them.
- `verify.sh --quick` is not quick when data changed; use `--only` with the §6 list.
- Every agent call sets `model`.
