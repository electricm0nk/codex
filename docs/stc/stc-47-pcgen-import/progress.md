---
canonical: true
bundle_id: STC-47
slug: pcgen-import
canonical_branch: tranche-47
target_version: 0.47.0
date: 2026-12-06
status: launched
---

# STC-47 Progress

## Summary

| Epic | Cards | Complete | Status |
|---|---|---|---|
| C package and chores | 2 | 0 | not started |
| E0 instruments | 6 | 0 | not started |
| E4 the import | 36 | 0 | not started |
| E5 monster classes | 5 | 0 | not started |
| E6 Starfinder picks | 4 | 0 | not started |
| E7 closure | 5 | 0 | not started |
| Total | 58 | 0 | not started |

Card counts come from `kanban.md`. Run this in the package folder: `awk -F'|' '$2 ~ /^ (C|E)[0-9]/ {gsub(/ /,"",$2); split($2,a,"."); g=(a[1] ~ /^C/)?"C":a[1]; n[g]++; if ($5 ~ /^ complete *$/) c[g]++} END {for (e in n) print e, n[e], c[e]+0}' kanban.md | sort`. It prints C 2, E0 6, E4 36, E5 5, E6 4, E7 5 (58 cards, 0 complete). `spine.json` in this folder holds the same 58 (`python3 -c "import json;print(json.load(open('spine.json'))['conventions']['card_count'])"`, run in the package folder).

## Run handle

OPERATOR GO: 2026-12-06
STC-46 SHARED LIST: 20e3962f846d3b31c4927692fcd1a77dc9eb43cc

The STC-46 lead added both entries and the pointer rule on 2026-12-06 (`origin/tranche-46`, `../stc-46-rule-packs/epic-breakdown.md` §0, paragraph "Added 2026-12-06"); the lead verified it with `git merge-base --is-ancestor 20e3962f84 origin/tranche-46` (exit 0).

(The lead writes the Workflow run id and `artifacts/cycle_0/workflow.js` here the moment each run starts. A run
with parallel lanes is never resumed; a new run starts with `START=<card>`.)

| Run | Started | Script | Cards | Workflow run id |
|---|---|---|---|---|
| A1 | 2026-12-06 | `artifacts/cycle_0/workflow.js` | C1, E0.1, E0.2, E0.4, E0.3, E0.P, E0.MC (7) | `wf_31bfee4f-aa0` |
| A2 | 2026-12-07 | `artifacts/cycle_0/workflow.js` | the same 7; resend with the lead's notes (D-26 to D-30) | `wf_89e347b7-457` |
| A3 | 2026-12-07 | `artifacts/cycle_0/workflow.js` | E0.1, E0.4, E0.3, E0.P, E0.MC (5); resend with the lead's notes (D-31) | `wf_6db2d69e-93a` (stopped in 7 s: the board reader returned 0 rows; the board file holds 58), then `wf_7ad8a5b5-89e` (stopped the same way: C1's close had written a commit id in the Plan column of its board row; fixed in `6b9a7775f9`) |
| A4 | 2026-12-07 | `artifacts/cycle_0/workflow.js` | E0.1, E0.4, E0.3, E0.P, E0.MC (5) | `wf_8bf50070-c41` |
| A5 | 2026-12-07 | `artifacts/cycle_0/workflow.js` | E0.P, E0.MC (2) | `wf_5e9eb535-27b` |

## Dispatch log

(One row per dispatched card: card, time, the RED command, its exit code and failing line.)

## Cycle log

| Card | Date | Status | SHA | Receipt |
|---|---|---|---|---|
| (authoring) | 2026-12-06 | package authored; not launched | — | — |
| run A1 | 2026-12-07 | 0 of 7 complete: C1, E0.1, E0.2, E0.4 partial (a fix declined a point: D-26 to D-30); E0.3, E0.P, E0.MC declined (dependency) | — | work on `origin/stc47/c1`, `e0.1`, `e0.2`, `e0.4` |
| run A2 | 2026-12-07 | 2 of 7 complete: C1, E0.2. All 4 built cards passed both refuters (0 points). E0.1 and E0.4 stopped in the close step (D-31); E0.4's code and fold are on `tranche-47` (`f23a6aac18`, count 10993) | — | `wf_89e347b7-457` |
| C0 | 2026-12-06 | complete | c9ce064893 | `artifacts/cycle_0/C0_cycle_receipt.md` |
| E0.1 | 2026-12-07 | complete | 416a2db08f | `artifacts/epic_0/E0.1_cycle_receipt.md` |
| E0.4 | 2026-12-07 | complete | f23a6aac18 | `artifacts/epic_0/E0.4_cycle_receipt.md` |
| C1 | 2026-12-07 | complete | 4cc84056f2 | `artifacts/cycle_0/C1_cycle_receipt.md` |
| E0.2 | 2026-12-07 | complete | 5918e3bdf2 | `artifacts/epic_0/E0.2_cycle_receipt.md` |

- 2026-12-07 - Run A5, card E0.P close (stc47-e0.p-close): complete at decde40d03; receipt `artifacts/epic_0/E0.P_cycle_receipt.md` (close section); refuters criterion and damage both `points: []`; board read exit 0.

## TODO

All 58 cards (source: `kanban.md`). Launch waits for the operator's go in `## Operator replies`.

- **Run A** (8 cards; C0, C1, E0): C0, C1, E0.1, E0.2, E0.4, E0.3, E0.P, E0.MC
- **Run B** (25 cards; E4.1 - E4.12, E5, E6, E4.13a, E4.13n2, E4.13n3, E4.13n4): E4.1, E4.2, E4.3, E4.4, E4.5, E4.9, E4.13n3, E4.6, E4.7, E4.8, E4.10, E4.11, E4.12, E5.1, E5.2, E5.3, E5.4, E5.MC, E6.5, E6.4b, E6.4a, E6.MC, E4.13a, E4.13n2, E4.13n4
- **Run C** (20 cards; the rest of E4.13, E4.MC): E4.13b, E4.13c, E4.13n1, E4.13d, E4.13e, E4.13k, E4.13f, E4.13o, E4.13j, E4.13h, E4.13p, E4.13q, E4.13i, E4.13g, E4.13l1, E4.13l2, E4.13m, E4.13n5, E4.13, E4.MC
- **Run D** (5 cards; E7): E7.1, E7.2, E7.3, E7.4, E7.5

## DONE

(none)

## DISCOVERED

(none)

## Status matrix

| Card | Tier | Lane | Run | Status |
|---|---|---|---|---|
| C0 | lead | main | A | complete |
| C1 | sonnet | main | A | complete |
| E0.1 | sonnet | inst-a | A | complete |
| E0.2 | sonnet | inst-b | A | not started |
| E0.4 | opus | cmp | A | complete |
| E0.3 | opus | cmp | A | not started |
| E0.P | opus | main | A | not started |
| E0.MC | fable | main | A | not started |
| E4.1 | opus | spells | B | not started |
| E4.2 | opus | mix | B | not started |
| E4.3 | opus | hubimport | B | not started |
| E4.4 | opus | hubimport | B | not started |
| E4.5 | opus | hubimport | B | not started |
| E4.9 | opus | ingest | B | not started |
| E4.13n3 | opus | ingest | B | not started |
| E4.6 | opus | ingest | B | not started |
| E4.7 | opus | names | B | not started |
| E4.8 | opus | ingest | B | not started |
| E4.10 | opus | books | B | not started |
| E4.11 | opus | books | B | not started |
| E4.12 | opus | hubimport | B | not started |
| E5.1 | opus | monster | B | not started |
| E5.2 | opus | monster | B | not started |
| E5.3 | opus | monster | B | not started |
| E5.4 | opus | monster | B | not started |
| E5.MC | fable | monster | B | not started |
| E6.5 | opus | sf-sheet | B | not started |
| E6.4b | sonnet | sf-sheet | B | not started |
| E6.4a | opus | sf-drone | B | not started |
| E6.MC | fable | sf-sheet | B | not started |
| E4.13a | opus | cmp | B | not started |
| E4.13n2 | opus | skills | B | not started |
| E4.13n4 | opus | traits | B | not started |
| E4.13b | opus | skills | C | not started |
| E4.13c | opus | engine | C | not started |
| E4.13n1 | opus | engine | C | not started |
| E4.13d | opus | engine | C | not started |
| E4.13e | opus | cmp | C | not started |
| E4.13k | opus | engine | C | not started |
| E4.13f | opus | engine | C | not started |
| E4.13o | opus | engine | C | not started |
| E4.13j | opus | engine | C | not started |
| E4.13h | opus | spells | C | not started |
| E4.13p | opus | spells | C | not started |
| E4.13q | opus | spells | C | not started |
| E4.13i | opus | builds | C | not started |
| E4.13g | opus | builds | C | not started |
| E4.13l1 | opus | cmp | C | not started |
| E4.13l2 | opus | ingest | C | not started |
| E4.13m | opus | ingest | C | not started |
| E4.13n5 | sonnet | cmp | C | not started |
| E4.13 | fable | main | C | not started |
| E4.MC | fable | main | C | not started |
| E7.1 | fable | main | D | not started |
| E7.2 | sonnet | main | D | not started |
| E7.3 | opus | main | D | not started |
| E7.4 | sonnet | main | D | not started |
| E7.5 | fable | main | D | not started |

## Open blockers

(none)

## Operator questions

The five pre-launch questions, `decisions.md §7` (Q-1 to Q-5), are **all answered** (2026-12-06; see
`## Operator replies`). None is open. Launch still waits for the operator's go.

## Operator replies

- 2026-12-06 - "review the scope document. use the stc builder still to build a workflow instruction set that uses ultracode. we want to fan out as widely as possible. use appropriate scaled subagents like opus and sonnet and haiku where appropriate."
  Lead's reading: an instruction to author the package. Not a launch order. Launch waits for the operator's go.
- 2026-12-06 - answers to `decisions.md §7` Q-1 to Q-5, picked from a list (each quote is the option picked):
  - **Q-1** (the third-party name on E4.12's starter character): "Keep the name". Overrules the lead default D-4.
    The exception of 2026-12-03 stands for that one name on that one starter character; the brand-name rule of
    2026-12-05 is otherwise unchanged (`decisions.md §7.1`, D-24).
  - **Q-2** (the Dragon racial class, the Gold Dragon race and its age kit, E5.4): "Yes, add it". Confirms D-2.
  - **Q-3** (the drone companion file): "Onto its mechanic". With no mechanic, the drone is listed under "Import
    Errors". Confirms D-7.
  - **Q-4** (the Dodge part in the printed Armor Class box, 8 parts, E4.13c): "Yes, print it". Confirms the default.
  - **Q-5a** (a chosen spell's own caster level and DC, E4.13h): "Engine row per spell". Confirms the default.
  - **Q-5b** (multiclass base saves, E4.13k): "PCGen's way". Confirms the default.
  - **Q-5c** (a fighter's speed in heavy armour, 2 rows, E4.13d): "Codex's way, 30 ft". The 2 rows become `ruled`
    rows naming `decisions.md §2.11`. DoD row 1's list, D-11, G-1's regex and `spine.json`'s `gate_command` take
    `Q-5c` in the same, still uncommitted, edit of this package.
  - **Q-5d** (the Cloak of the Manta Ray's natural armour, E4.13j): "PCGen's way". Confirms the default.
  Lead's reading: rulings on the five questions. Not a launch order. Launch still waits for the operator's go.
- 2026-12-06 - "Go"
  Lead's reading: the launch order of `scope-draft.md §7`, given after the package was pushed (`c820d640df`) and the
  five questions were answered. It accepts the lead defaults of `decisions.md §3` as written; the operator named
  none to change. C0 starts. The second precondition (the STC-46 shared list, `decisions.md §8.4`) is still open.
- 2026-12-06 - "Ultracode this entire session.  Don't ask me again please"
  Lead's reading: a standing order for this session. Every later run (B, C, D and any resend) is launched as a
  Workflow without a new question. It closes `workflow-instruction.md §1` item 3 for the whole session. If the run
  moves to a new session, that session reads this line and does not ask again unless the harness refuses the tool.
