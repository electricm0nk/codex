---
title: STC-51 — progress
artifact_type: progress
bundle_id: STC-51
date: 2026-12-27
---

# STC-51 — progress

**Status: built 2026-12-27; no card started; waits for the operator's go.** Only the lead writes this file during the
run (E8.2 and E8.3 write it at closure). Card state lives in YouTrack (`youtrack.md`); this file is the lead's log.

## Cycle log

- 2026-12-27 package built on `tranche-51`: core docs (first author), YouTrack cards CODEX-439 to CODEX-471 and board
  `Codex STC-51`, `youtrack.md`, `workflow-instruction.md`, this file, the indexes, `README.md`, `HANDOFF.md`
  (second author). No card started.

## TODO

Every card of the plan, 32 of 32
(`python3 -c "import json;print(json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'))['card_count']['all'])"`). Ready at go, because they
wait for nothing: E0.1, E0.4, E2.2, E3.3, E4.1, E5.1, E6.1, E6.3.

## DONE

None.

## Discovered

None.

## Status matrix

| Card | YouTrack | Tier | State | Receipt | Commit |
|---|---|---|---|---|---|
| E0.1 | CODEX-440 | opus | `Open` | not started | — |
| E0.2 | CODEX-441 | opus | `Open` | not started | — |
| E0.3 | CODEX-442 | opus | `Open` | not started | — |
| E0.4 | CODEX-443 | opus | `Open` | not started | — |
| E1.1 | CODEX-444 | opus | `Open` | not started | — |
| E1.2 | CODEX-445 | opus | `Open` | not started | — |
| E1.3 | CODEX-446 | opus | `Open` | not started | — |
| E1.4 | CODEX-447 | opus | `Open` | not started | — |
| E2.1 | CODEX-448 | sonnet | `Open` | not started | — |
| E2.2 | CODEX-449 | opus | `Open` | not started | — |
| E2.3 | CODEX-450 | opus | `Open` | not started | — |
| E3.1 | CODEX-451 | opus | `Open` | not started | — |
| E3.2 | CODEX-452 | sonnet | `Open` | not started | — |
| E3.3 | CODEX-453 | sonnet | `Open` | not started | — |
| E4.1 | CODEX-454 | sonnet | `Open` | not started | — |
| E5.1 | CODEX-455 | sonnet | `Open` | not started | — |
| E5.2 | CODEX-456 | opus | `Open` | not started | — |
| E5.3 | CODEX-457 | sonnet | `Open` | not started | — |
| E5.4 | CODEX-458 | sonnet | `Open` | not started | — |
| E6.1 | CODEX-459 | sonnet | `Open` | not started | — |
| E6.2 | CODEX-460 | opus | `Open` | not started | — |
| E6.3 | CODEX-461 | opus | `Open` | not started | — |
| E7.1 | CODEX-462 | sonnet | `Open` | not started | — |
| E7.2 | CODEX-463 | sonnet | `Open` | not started | — |
| E7.3 | CODEX-464 | sonnet | `Open` | not started | — |
| E7.4 | CODEX-465 | opus | `Open` | not started | — |
| E7.5 | CODEX-466 | opus | `Open` | not started | — |
| E7.6 | CODEX-467 | opus | `Open` | not started | — |
| E7.7 | CODEX-468 | sonnet | `Open` | not started | — |
| E8.1 | CODEX-469 | opus | `Open` | not started | — |
| E8.2 | CODEX-470 | sonnet | `Open` | not started | — |
| E8.3 | CODEX-471 | sonnet | `Open` | not started | — |

## Open blockers

None that stop the go. Rulings asked of the operator, posted on their cards with tag `needs-todd` on 2026-12-27
(`risks-and-open-questions.md` §3). A card named here is not dispatched before its answer, nor is a card that waits on it
(D-11; the list is in `HANDOFF.md` "Open questions"); the cards that do not wait on it go on.

| # | Question, short | Lead's pick | Card |
|---|---|---|---|
| Q-1 | Languages only in the Bio section: a default print then has none | languages print only when the Bio box is ticked | E5.4 (CODEX-458) |
| Q-2 | A weapon on the mule on page 2? | by name only, marked not carried | E5.3 (CODEX-457) |
| Q-3 | Where page 2's weapons print without the Abilities and Feats section | at the top of whichever page comes second | E5.3 (CODEX-457) |
| Q-4 | One one-hand rule for the estoc, bastard sword, katana and dwarven waraxe | yes, one rule | E2.2 (CODEX-449) |
| Q-5 | No finesse on an estoc held without the exotic feat | yes, by the record | E2.2 (CODEX-449) |
| Q-6 | Old rows marked `codex-rule`, `oracle-departs`, `desktop-computes` | all count as open work until ruled | E0.1 (CODEX-440), E0.3 (CODEX-442) |
| Q-7 | Rule-pack characters under every rule set? | yes, as today | E3.1 (CODEX-451) |

Q-8 (the version to `0.51.0`, D-9) is closed: E8.2 owns the version surfaces in `card-plan.json`.

## Operator replies

The operator's go and answers go here, with their dates. A comment on a card counts too; the lead copies it here.
