---
title: STC-50 — handoff (final state)
artifact_type: handoff
bundle_id: STC-50
date: 2026-12-25
status: closed
---

# STC-50 — handoff (final state)

The package is closed (closure Z1, CODEX-222, 2026-12-25). Nothing runs for it. This file replaces the launch and pause
notes; the history is in `progress.md` and the reasons in `decisions.md` (D-1 to D-18).

## What is in `develop`

| Pull request | Batches | Books | Merge commit | Build |
|---|---|---|---|---|
| #461 | 1 (and the 2 pilot books) | 11 | `4d8403e04d` | `alpha-v0.50.201-4d8403e0` |
| #462 | 2 to 4 (ruling D-16) | 24 | `4bdd36822f` | `alpha-v0.50.202-4bdd3682` |
| #463 | 5 to 13 (ruling D-18) | 93 | `987183fa0b` | `alpha-v0.50.203-987183fa`, run 51864243788 green (`gh run view 51864243788`) |

128 books in all: the corpus has 179 book folders, 51 before the package
(`git ls-tree -d --name-only <commit>:data/corpus | wc -l` at `987183fa0b` and at `4d8403e04d^1`). The receipts are
`artifacts/joins/` (`J1.md`, `J2.md` to `J4.md`, `land-2-4.md`, `big-join.md`). The tools that stay: the lane tool
`scripts/book_lane.py`, the generated registration lists `scripts/book_registry.py`, the count pins
`scripts/book_counts.py`; how to use them is `docs/architecture/corpus-ingest.md`, "How to onboard a book".

One book stays out: `blood_of_the_ancients` (zero records from its lane; todo row T-44).

## What is in `todo.md`

68 rows, T-1 to T-68, each with its YouTrack card (tag `STC-50-todo`, `relates to CODEX-201`); 7 are marked done
(T-46, T-48 to T-52, T-61). Count: `awk -F'|' '/^\| T-[0-9]+ /{n++; if($3~/DONE/) d++} END{print n, d}' todo.md`.
The next package takes the open rows as its intake.

## Decisions that wait for the operator's read (tag `todd-review`)

Query `tag: todd-review project: CODEX`, cards of this package only:

| Card | What the lead decided |
|---|---|
| CODEX-204 | B1 lane tool: a 2-hour time box; if not Done, no lane by another way |
| CODEX-213 | Big join: the Horns of Naraga keeps a neutral id and is looked up by label; six monster book titles with a product-identity term show the book code; the cross-book `.MOD` wording stays |
| CODEX-385 | T-20: a plain Rogue answers a caster level on the class-facts wire; does the sheet print it |
| CODEX-426 | T-56: the six monster book titles that show a book code |
| CODEX-427 | T-57: the label-in-book step of `converted_prose::rule_id_for` |
| CODEX-437 | T-67: another book's DESC `.MOD` row applies for every character |

## Left over

- Branches that failed the sweep test (not an ancestor of `origin/develop`, and their changed files differ from
  `develop` by content) stay: the list is in the closing pull request's body; the retrospective, section 7, says why.
- Worktrees `.worktrees/stc50-fix-join-tools` and `.worktrees/stc50-intake` hold uncommitted files and stay.
- Retrospective: `docs/retro/stc-50-remaining-pf-books-in-lanes-retrospective.md`.
