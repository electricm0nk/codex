---
canonical: true
bundle_id: STC-46
slug: rule-packs
canonical_branch: tranche-46
target_version: 0.46.0
date: 2026-12-05
status: planning — not launched
---

# STC-46 Progress

## Summary

| Epic | Cards | Complete | Status |
|---|---|---|---|
| C package and chores | 2 | 0 | not started |
| E0 instruments | 5 | 0 | not started |
| E1 the pack rules | 8 | 0 | not started |
| E2 the checker | 7 | 0 | not started |
| E3 the formula-sheet engine | 6 | 0 | not started |
| E4 Pack A meets the rules | 4 | 0 | not started |
| E5 the app gets packs | 7 | 0 | not started |
| E6 a character from a pack | 6 | 0 | not started |
| E7 closure | 5 | 0 | not started |

Re-derive: `awk -F'|' '$2 ~ /^ (C|E)[0-9]/ {gsub(/ /,"",$2); split($2,a,"."); g=(a[1] ~ /^C/)?"C":a[1]; n[g]++; if ($5 ~ /^ complete *$/) c[g]++} END {for (e in n) print e, n[e], c[e]+0}' kanban.md | sort`.

## Run handle

(The lead writes the Workflow run id and `artifacts/cycle_0/workflow.js` here the moment each run starts. A run
with parallel lanes is never resumed; a new run starts with `START=<card>`.)

| Run | Started | Script | Cards | Workflow run id |
|---|---|---|---|---|

## Dispatch log

(One row per dispatched card: card, time, the RED command, its exit code and failing line.)

## Operator replies

- 2026-12-05: *"Use the stc skill to build the package bit do not start it."* Package authored; not launched.

## Operator questions

The pre-launch questions are `risks-and-open-questions.md §2` (Q-1 to Q-6). Q-1 and Q-2 block launch.

## Cycle log

| Card | Date | Status | SHA | Receipt |
|---|---|---|---|---|

## Open blockers

(none)
