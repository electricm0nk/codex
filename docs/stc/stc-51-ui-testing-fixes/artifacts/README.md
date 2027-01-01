---
title: STC-51 — artifacts index
artifact_type: artifacts-index
bundle_id: STC-51
date: 2026-12-27
---

# STC-51 — artifacts

| Folder | What | Made by |
|---|---|---|
| `cycle_0/` | The card plan (`card-plan.json`, the source; `card-plan.md`, made from it), the scout records (`scout/`) and `wait_check.py` (the walk that finds two open cards with one file and no wait, `decisions.md` D-41) | package build; `wait_check.py` 2026-12-28 |
| `claims.tsv` | One line per file a card took outside its Owns: file, card id, date (`decisions.md` D-40; `workflow-instruction.md` §2.2 step 5a) | 2026-12-28; the cards append |
| `epic_<n>/` (`epic_0` to `epic_8`) | One receipt per card: `<card id>_cycle_receipt.md`, schema in `workflow-instruction.md` §8 | the first card of each epic makes its folder |
| `E0/` | `totals-receipt.md` (E0.3), `tab-switch-receipt.md` (E0.4) | those cards |
| `E7/` | `tab-switch-after.md` (E7.6), `tab-switch-guard.md` (E7.7) | those cards |
| `E8/` | `screen-test-run.md` (E8.1): the one whole screen-test run | E8.1 |

The scout records were written before any run: a cause they did not prove is a guess, and the card that reads it
proves it first. The operator samples, their PCGen exports and their open-work lists never go into this folder
(D-13).

## Closure-readiness report

Written by E8.1 at its scan: each card, its state in YouTrack, its receipt path and its status. Until then:
`progress.md` "Status matrix".
