---
canonical: true
bundle_id: STC-45
slug: abilities-feedback
canonical_branch: tranche-45
target_version: 0.45.0
date: 2026-12-03
status: planning — no card dispatched
---

# STC-45 Progress

## Summary

| Epic | Cards | Complete | Status |
|---|---|---|---|
| C package and chores | 2 | 0 | not started |
| E0 instruments and censuses | 12 | 0 | not started |
| E1 test set and comparison | 8 | 0 | not started |
| E2 counts, adds and picks | 11 | 0 | not started |
| E3 gear and weapons | 9 | 0 | not started |
| E4 the import | 14 | 0 | not started |
| E5 one editor | 7 | 0 | not started |
| E6 Starfinder and Cyberpunk RED | 10 | 0 | not started |
| E7 closure | 5 | 0 | not started |
| E8 spells | 7 | 0 | not started |

Re-derive: `awk -F'|' '$2 ~ /^ (C|E)[0-9]/ {gsub(/ /,"",$2); split($2,a,"."); g=(a[1] ~ /^C/)?"C":a[1]; n[g]++; if ($5 ~ /^ complete *$/) c[g]++} END {for (e in n) print e, n[e], c[e]+0}' kanban.md | sort`.

## Run handle

(The lead writes the Workflow run id and `artifacts/cycle_0/workflow.js` here the moment each run starts. A run
with parallel lanes is never resumed; a new run starts with `START=<card>`.)

## Dispatch log

(One row per dispatched card: card, time, the RED command, its exit code and failing line.)

## Operator replies

(One line per reply, dated, quoted. A `decisions.md §12` overrule is written here and in `decisions.md`.)

- 2026-12-03 — scope: "approved."
- 2026-12-03 — models: "ok, let's go with 2." (`decisions.md §11c`)
- 2026-12-03 — pace: "Let's try to go as wide and quickly as possible." Weekly quota resets on the morning of
  2026-12-09; a one-time reset may be used before 2026-12-10. See `decisions.md §11b`.

## Operator questions

(A card that needs a ruling writes its question here: what blocks, what was tried, the exact ruling needed.)

## Cycle log

| Card | Date | Status | SHA | Receipt |
|---|---|---|---|---|

## Discovered

(Cards found during the run, each with the card that found it.)

## Open blockers

(none)
