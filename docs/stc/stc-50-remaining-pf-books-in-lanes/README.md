---
title: STC-50 — the remaining PF books, one lane per book
artifact_type: release-package
bundle_id: STC-50
branch: tranche-50
status: planned
date: 2026-12-22
---

# STC-50 — the remaining PF books, one lane per book

Every untouched book folder of the pinned PCGen data becomes a book the app reads like the books held today, one agent
per book, joined in serial batches. Start at `HANDOFF.md`.

## Snapshot

| Item | Value |
|---|---|
| Branch | `tranche-50` (from `docs/stc50-intake` at `3adefc496c`, which starts from `develop`) |
| Lanes | 129 = 88 player and setting + 41 adventure path parts (`content-unit-inventory.md §1`) |
| Batches | 13, about 10 books each |
| Epic / board | CODEX-201 / `Codex STC-50` (agile `218-16`) |
| Cards | 149 subtasks: P0, B1–B5, J1–J13, Z1, 129 book lanes |
| Status | built 2026-12-22; nothing started; waits for the operator's go |

## Files

| File | What |
|---|---|
| `HANDOFF.md` | start here |
| `scope-draft.md` | goal, three tracks |
| `decisions.md` | rulings verbatim, D-2 todo rule, Definition of Done (D-3), the OPEN items |
| `forward-scope-register.md` | committed, implied, candidates, excluded |
| `technical-design.md` | why the old path cannot go wide; who makes what |
| `technical-requirements.md` | prerequisites, requirements |
| `epic-breakdown.md` | parallel/serial map, cards, lane criterion L1–L6 |
| `risks-and-open-questions.md` | risks, OPEN questions |
| `acceptance-and-verification.md` | criteria and commands |
| `content-unit-inventory.md` | the book table |
| `workflow-instruction.md` | go steps, dispatch prefix, lane and join commands |
| `youtrack.md` | card map, the book-card loop |
| `todo.md` | planned todo entries (D-2) |
| `progress.md` | lead's log |
| `artifacts/`, `references/` | receipts; sources |

`release-notes.md` is written at closure (Z1).

## Closure obligation

D-3 holds, the board shows only `Done` and `Verified`, `todo.md` matches the `STC-50-todo` cards, the retrospective is
written and cited in `references/README.md`.
