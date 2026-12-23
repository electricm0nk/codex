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

## State at the pause (2026-12-22, evening; replaces the "Nothing has started" line above)

The operator said go, then said wait after about 25 minutes. Run 1 was stopped. Nothing runs.

| Card | State | Where |
|---|---|---|
| P0 pilot (CODEX-203) | Done | `8e7eb99e3b`; receipt `artifacts/lanes/p0-pilot.md`. Two books in about 14 minutes wall on today's tools (42 and 518 records). |
| B4 PR workflows (CODEX-207) | Done | `7a97ababf7` |
| B1 lane tool (CODEX-204) | half done, paused, card shows In Progress | branch `stc50/B1`, WIP commit `74491fd9d6` (31 files, not tested, not landed); tree `.worktrees/stc50-B1`; build folder `$HOME/cargo-target/stc50-B1` (a warm build was started at the pause; log `$HOME/stc48-closing/stc50-warm-build.log`) |
| B5 quick-stage list (CODEX-208) | paused, card shows In Progress | tree `.worktrees/stc50-B5`, nothing to keep |
| B2, B3, every book lane, J1–J13, Z1 | not started | |

Time box: the pilot says one book is about 7 minutes of tool time; the lead's reading is 20 minutes per lane, not 45
(not yet written into D-9: the next lead sets it from the P0 receipt). The run script of run 1 is outside the repo:
`~/.claude/projects/-home-ubuntu-workspace-repos-codex--worktrees-tranche-48/71fc846a-19cd-487e-b2df-174f591a5961/workflows/scripts/stc-50-run-1.js`
(its prompts for P0, B1, B4, B5, B2, B3 can be reused; B1 must start from its WIP commit, not from zero).

## The session that built this package

- Name for messages between sessions: **`STC-48`** (find it with ListAgents; send plain questions; it answers from its
  context and from the files, and says when it is not sure). It ran STC-48 from intake to merge and took the STC-50
  intake. It is more than a week old and was compacted several times: **trust the files over its memory.**
- Session link: `https://claude.ai/code/session_01REZ5D22W4ywQAzUqaJJaWJ`. Full transcript on the host:
  `~/.claude/projects/-home-ubuntu-workspace-repos-codex--worktrees-tranche-48/71fc846a-19cd-487e-b2df-174f591a5961.jsonl`.
- Its tree was `.worktrees/tranche-48` (branch merged; safe to remove once this session ends).

## What that session learned (read before the first dispatch)

Full text: `docs/retro/paizo-books-first-ten-retrospective.md` sections 3, 5 and 6. The short list:

1. **A card that says "decide what to run" gets the wide run.** Give every agent a fixed list of commands. One agent ran
   `verify.sh --local` for 7 hours; the lead's own `verify.sh --quick` ran 9 hours because data had changed.
2. **The wide check finds what the narrow tests left.** Ten books left 58 failed tests for the first full pull request
   check. Join in batches and expect one fix round per batch; budget it.
3. **One push per fix round.** Agents push to their own branches; the lead merges and pushes once. Each push to a pull
   request branch restarts a 3 to 4 hour check. Cancel superseded runs.
4. **The root job used to stop at the first failed binary** (three pushes, one failure each). B4 fixed that; before a
   push, when in doubt, run the root workspace once locally with `--no-fail-fast` and a stated reason.
5. **Receipts fail checkers on paper.** A pasted test command that names existing modules trips the name guard; a
   header row left from attempt 1 contradicts attempt 2. Keep receipts short (D-11) and write the final state once.
6. **A running workflow agent takes no message.** Put answers where its prompt tells it to read (the card, `progress.md`).
   A stopped workflow leaves its test processes running: find and stop them by pid, they are yours.
7. **Away rule:** never overturn a ruling the operator already made; a decision made without the operator goes at the
   top of the card with tag `todd-review`; a question only the operator can answer gets `needs-todd`.
8. **Decisions must be visible on the card**, not only in a file.
9. **Idle helper agents show as "running tasks".** Stop them when their report is read.
10. **Test machines:** the broker owns them; `lab_lease.py run --no-local --wait 300 --image codex --kind cargo-test -- <cmd>`
    works (64 tests, 55 s); the door `scripts/run_tests.sh` cannot lease; the host guest list is empty on purpose.
11. **Tokens:** opus for design and fixes, sonnet for mechanical work; a checker per card doubled the cost in STC-48 and
    mostly found paper faults. This package samples instead (D-11).
