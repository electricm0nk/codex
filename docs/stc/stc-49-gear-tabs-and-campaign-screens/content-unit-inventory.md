---
title: STC-49 — content unit inventory
artifact_type: content-unit-inventory
bundle_id: STC-49
date: 2026-12-10
---

# STC-49 — content unit inventory

**Unit:** one operator ruling that the app must show. This package ingests no data; what it counts is rulings met.

**Baseline:** 0 of the rulings below are met on `tranche-49` at `2d30b76c08`; that commit is `origin/develop`, which
has none of this work.

**The list is `decisions.md` D-3 to D-21** (19 entries: `awk '/^\*\*D-[0-9]+\./{split($1,a,"[-.]"); if(a[2]>=3&&a[2]<=21)n++} END{print n}' docs/stc/stc-49-gear-tabs-and-campaign-screens/decisions.md`).
An entry holds more than one ruling; E6.1 splits each entry into single checkable lines and states its own count with
how it counted. **The number of single rulings is not derived here.**

| Decisions | Screen | Cards | Done means |
|---|---|---|---|
| D-3 | Loadout figure | E2.1 | every line of the entry holds in E6.1's table |
| D-4 | the three tabs | E1.1, E3.2 | same |
| D-5 to D-8 | wear, swap, ring, hands | E1.3, E2.3 | same |
| D-9 | pack and vault icons | E1.3, E3.3 | same |
| D-10 to D-12 | the one-time move | E3.4 | same |
| D-13 | the lists and the Pack note | E1.2, E2.2, E3.1 | same |
| D-14 | the collapsed stat line | E4.1 | same |
| D-15 | the menu | E4.2 | same |
| D-16 | Open then Cancel | E4.3 | same |
| D-29 | rule-pack characters: Load list, Close question | E4.4 | same |
| D-17 | Campaign Manager screen | E5.1 | same |
| D-18 to D-21 | Adventure Log | E5.2, E5.3, E5.4 | same |

"Met" is read from `artifacts/epic_6/independent-check.md`: a line is met only when it says "holds" with its evidence.
A line that says "cannot tell" is not met.
