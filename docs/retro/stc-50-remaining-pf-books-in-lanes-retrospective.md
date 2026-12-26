---
title: STC-50 retrospective
artifact_type: retrospective
bundle_id: STC-50
date: 2026-12-25
status: written at closure Z1 (CODEX-222), after the last merge (#463)
---

# STC-50 retrospective

Package: `docs/stc/stc-50-remaining-pf-books-in-lanes/`. Start of work 2026-12-23 04:05, last merge 2026-12-25 18:27
America/New_York (`progress.md` cycle log; `gh pr view 463 --json mergedAt` prints `2026-12-25T23:27:50Z`). That is
about 62 hours (an estimate from the two times). Every figure carries its command or its source line; a figure with
neither is marked an estimate.

## 1. Raw tally

Command: `python3 scripts/retro.py summary --since 2026-12-22 --json`.

| Figure | Value | Where it is in the output |
|---|---|---|
| Events | 32 (agent 28, derived 4) | `events.total`, `events.by_origin` |
| By type | correction 16, incident 10, verification 4, note 2 | `events.by_type` |
| Incidents, minutes lost | 10, 41 minutes | `incidents.total`, `incidents.time_lost_minutes` |
| Recurring incident key | `old-tool-rewrites-shared-files` 4 | `incidents.recurring` |
| Verification runs | 4, 0 failed | `verification` |

31 of the 32 events are from `stc50` actors (`python3 scripts/retro.py query --since 2026-12-22 --limit 3000`, third
column). The log is thin: most agents of runs 3 to 8 wrote their findings into receipts and todo entries, not events.
So the events undercount the package; the receipts under `artifacts/` and `todo.md` are the fuller record.

Outcome: 128 books in `develop` (`git ls-tree -d --name-only 987183fa0b:data/corpus | wc -l` prints 179, the same at
`4d8403e04d^1` prints 51), in 3 pull requests: #461 (11 books), #462 (24), #463 (93). One book out
(`blood_of_the_ancients`, T-44). `todo.md` holds 68 rows, 7 done
(`awk -F'|' '/^\| T-[0-9]+ /{n++; if($3~/DONE/) d++} END{print n, d}' docs/stc/stc-50-remaining-pf-books-in-lanes/todo.md`).

## 2. What the lanes cost and what they gave

- **Cost.** One lane run on the B1 tool: about 18 s and 105 MB (`artifacts/track-b/B1.md`, `/usr/bin/time` on
  `distant_worlds`). The wave of 127 lanes ran in about 33 minutes with 12 in flight; 123 Done at once, 4 after one
  resolver fix in the lane tool (`progress.md`, lines of 2026-12-23 05:00 and 05:12). Lane branches:
  `git branch -r | awk '/origin\/stc50\/book\//{n++} END{print n}'` printed 127 on 2026-12-23. The token cost of the
  lanes was not measured.
- **What they gave.** Per book: the Python kinds (template, power, domain, language, skill, deity, ability, race trait),
  member typing, the `_settled/` bundles, `LICENSE.json` and `book.json` (`workflow-instruction.md` section 4.1). The
  `book.json` manifests then drove 39 generated lists in 21 files
  (`git grep -c 'BEGIN GENERATED book_registry' -- '*.rs' | awk -F: '{s+=$2} END{print s}'` prints 39;
  `git grep -l ... | wc -l` prints 21) and the count pins (`scripts/book_counts.py`).
- **What they did not give.** Every heavy kind (equipment, feat, spell, class feature, monster, companion, class) was
  left to the join, by design (B1). So the lanes were cheap, and the cost of the package sat in the joins and their
  checks: the big join of 93 books ran from 2026-12-23 20:10 to 2026-12-25 10:40 before its pull request opened, through
  8 fix rounds (`grep -n '^## Land, fix round' docs/stc/stc-50-remaining-pf-books-in-lanes/artifacts/joins/big-join.md`: rounds 1 to 8, round 5 in two sections).

## 3. Why 3 pull requests and not 13, and what a check cost

- The plan was one pull request per batch (D-4). After the first two rounds of #461 were red, the lead asked; the operator put
  batches 2 to 4 in one (D-16, 2026-12-23 16:50) and batches 5 to 13 in one (D-18, 2026-12-24 18:15).
- **A check cost about 3 to 5 hours.** The last round's longest job: #461 3h26m (desktop slow tier part 2), #462
  3h50m (desktop slow tier part 2), #463 2h46m (root workspace) (`gh pr checks <n>`, the third column). The #462 root
  job took 200 minutes on one run and 307 on another (agent figures, `wf_41ae2748-296`, big-join receipt section
  "Land, fix round 8"). The jobs run in parallel; the queue wait is not in these figures.
- **A round shows one red target per job.** A job stops at its first red step, so one check named at most one red
  target per job; each further red cost another round. Rounds: #461 4, #462 3, #463 2 (`progress.md`, Batches
  table). Thirteen pull requests at 2 to 4 rounds each would have been 26 to 52 checks (an estimate); three took 9.
- What helped: running the job's steps locally with `--no-fail-fast` before a fix push (#463 fix round 1: desktop, 7
  targets, 0 failed; then round 2 green, 7 of 7: `gh pr view 463 --json statusCheckRollup`).

## 4. The hidden panic

The big join registered 8 companion books and 35 monster books with no wire code: 43 books
(`grep -n 'with no wire code' docs/stc/stc-50-remaining-pf-books-in-lanes/artifacts/joins/big-join.md`). `book_wire_code`
panicked, so the companion and monster screens panicked for every player, and every monster catalog test that builds
the catalog panicked at the same line (big-join receipt, "Land, fix round 5", "Fixed (not a pin; a real defect)").
Behind the panic, 2 monster catalog tests were red (round 5, "Red on this commit") and 5 more fast tests were red
(round 6; `grep -n 'r6 found five more' docs/stc/stc-50-remaining-pf-books-in-lanes/artifacts/joins/big-join.md`). Lesson: a panic in a shared table hides
every assertion behind it; a green count before the panic is fixed says nothing about those tests. The fix that
stays: the wire codes are generated by `scripts/book_registry.py` (T-50, done), so a new book cannot be registered
without one.

## 5. The join recipe missed three steps

Each was found by a red test after the fact, not by the recipe (`workflow-instruction.md` section 5):

1. **Settle prices.** The land never ran `settle_equipment_prices`; the joined books' unpriced records kept their raw
   `COST` (a rapier stated at `COST:-13280`, priced only through its eqmods). Run late: 78 records priced, 4 weighed (big-join receipt, "RED 2: prices"). T-38.
2. **Restamp the wiring class.** The lane's Python ingests stamp `static`/`display` by a heuristic the trap audit
   does not share; 1626 records changed class when `restamp_wiring_class` ran over 104 books (big-join receipt,
   round 2, `git show --stat cba3a789ee | tail -1`). T-39.
3. **Recount the licence.** 12 books' `LICENSE.json` redaction counts went stale (`grep -n 'records_redacted. were stale' docs/stc/stc-50-remaining-pf-books-in-lanes/artifacts/joins/big-join.md`) because the whole-tree generators
   wrote records after the lane recount (round 7). T-60.

All three are now in `docs/architecture/corpus-ingest.md`, "How to onboard a book", in their place in the order.

## 6. How the YouTrack process worked and did not

Required section (operator, 2026-12-09). Events: 2 notes with tag `youtrack`
(`python3 scripts/retro.py query --since 2026-12-22 --type note --tag youtrack --limit 500`).

- **Worked.** The board, sprint and 149 subtasks (YouTrack query `subtask of: CODEX-201`) were made by REST in one pass; 1 of about 900 calls timed out
  (`curl: (28)`), found by reading back the link counts (`youtrack.md` section 3). Todo cards: 68, one per row, tag
  `STC-50-todo` (YouTrack query `tag: STC-50-todo`). The lead's decisions without the operator carry `todd-review`
  (6 cards of this package, `HANDOFF.md`).
- **Did not.** Cards drifted from the work: the join cards of batches 5 to 13 (CODEX-213 to CODEX-221) and the 2 pilot book cards stayed
  `Open` until closure although their work had merged; the todo rows marked done (T-46, T-48 to T-52) had their cards
  still `Submitted` until closure. A new todo card lands in `Submitted`, not `Open` (60 of 68 still `Submitted` at closure, query
  `tag: STC-50-todo State: Submitted`). The board follows the work only when a step sets the card.

## 7. Sweep at closure

Local and remote `stc50/*` branches were deleted only when their head is an ancestor of `origin/develop` or their
changed files equal `develop` by content. The lane branches `stc50/book/*` fail both tests (each holds its lane commit,
and `develop` later rewrote the same files at the joins), and the prepare branches `stc50/batch-2-prep` to
`stc50/batch-4-prep` and `stc50/B1` fail too; they stay for the operator's word. The list is in the closing pull
request.

## 8. Named changes for the next package

| Change | Kind | Why |
|---|---|---|
| Put the three missing steps into the join recipe, or a `phase` script that runs the whole order | mechanism | section 5; T-38, T-39, T-60 |
| One pull request for all books of a package from the start, with its fix rounds budgeted | plan | section 3; D-16, D-18 |
| Before a fix push, run each failed job's steps locally with `--no-fail-fast` | habit with a command | section 3 |
| A test that fails on any book id with no row in a generated map, before any catalog is built | mechanism | section 4 |
| A step in the run script that sets a card Done when its pull request merges, and a todo card `Open` at once | mechanism | section 6 |
| Lanes make the heavy kinds too, or the plan budgets the join as the main cost | plan | section 2 |
| Split the root slow tier into parts (T-66) and teach the door to lease (T-1) | work item | section 3 |
| Agents log events, not only receipts | habit | section 1 |

This retrospective does not cover: the data quality of each book (the receipts and the checks do), the token cost of
the runs (not measured), and the build after #463 (run 51864243788).
