---
canonical: true
bundle_id: STC-44
slug: test-and-package-hygiene
canonical_branch: tranche-44
target_version: 0.44.0
date: 2026-11-30
status: planning — no card dispatched
---

# STC-44 Progress

## Summary

| Epic | Cards | Complete | Status |
|---|---|---|---|
| C package and chores | 3 | 0 | not started |
| E0 measure, guards first | 5 | 0 | not started (E0.G is the operator's) |
| E1 faster test and release process | 9 | 0 | not started |
| E2 operator samples | 1 | 0 | not started |
| E3 evaluate, prune, rename, inventory | 8 | 0 | not started (E3.G is the operator's) |
| E4 code does not name packages | 6 | 0 | not started (Run B) |
| E5 closure | 3 | 0 | not started (Run B) |

Re-derive: `awk -F'|' '$2 ~ /^ (C|E)[0-9]/ {gsub(/ /,"",$2); split($2,a,"."); g=(a[1] ~ /^C/)?"C":a[1]; n[g]++; if ($5 ~ /^ complete *$/) c[g]++} END {for (e in n) print e, n[e], c[e]+0}' kanban.md | sort`.

## Run handle

(The lead writes the Workflow run id and `artifacts/cycle_0/workflow.js` here the moment each run starts. A run
with parallel lanes is never resumed; a new run starts with `START=<card>`. The script is regenerated from
`kanban.md` before every run.)

## Dispatch log

(One RED per dispatched card: the acceptance command on the pre-change tree, its exit code and failing line.)

## Operator replies

Replies are quoted with their date. A gate reply starts with the card id.

- 2026-11-30, scope: *"Claude runs local."*
- 2026-11-30, scope: *"let's defer the conversation about vms and focus on the software updates this time around."*
- 2026-11-30, scope: *"some of them might be obsolete. We need to do more than just rename them, we need to
  evaluate their utility as well."*
- 2026-11-30, D-2 (who approves a delete): *"1: a. i approve."*
- 2026-11-30, D-1 (where the pointer lives): *"i believe the ultimate goal is to have the current-release.json
  file landing in the docs/stc folder though instead of release. I understand though that this is the last epic
  in the list."*

## Cycle log

| Date | Card | Status | SHA | Note |
|---|---|---|---|---|
| 2026-11-30 | (authoring) | — | — | Package authored in a planning session. Baselines measured on `e301d33e69`. No card dispatched. |

## Epic reports

(Each MC writes its block here.)

## Open blockers

(none)

An entry here is a request for an operator ruling. It pauses the card and its dependants. It is never a closure
path.
