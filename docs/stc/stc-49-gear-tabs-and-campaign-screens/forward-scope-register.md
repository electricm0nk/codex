---
title: STC-49 — forward-scope register
artifact_type: forward-scope-register
bundle_id: STC-49
date: 2026-12-10
---

# STC-49 — forward-scope register

## Committed (into `scope-draft.md`)

| Item | From | Where |
|---|---|---|
| Mannequin figure, layout C | CODEX-39, CODEX-41 (operator, 2026-12-09) | E2.1 |
| Wear by drop, swap, ring, hands | CODEX-40 | E1.3, E2.3 |
| Three tabs: Loadout, Pack, Stash | CODEX-43 (2026-12-10) | E1.1, E3.2 |
| Loadout list, slotless wearables, sets | CODEX-44 | E1.2, E2.2 |
| Pack tab, worn-weight note, container table | CODEX-45, CODEX-46 | E3.1 |
| Pack and vault icons; the one-time move | CODEX-47 | E3.3, E3.4 |
| Collapse the stat block | CODEX-48 | E4.1 |
| Adventure Log pane, date option, Add / Edit / Delete | CODEX-49 | E5.2 to E5.4 |
| Menu at the top left | CODEX-50 | E4.2 |
| Campaign Manager screen | CODEX-51 | E5.1 |
| Open then Cancel defect | CODEX-52 | E4.3 |
| Rule-pack character lost or not found | CODEX-80 (2026-12-11) | E4.4 |
| Run beside STC-48 | CODEX-42 | E0.1; the write-scope rule |

## Structurally implied

| Item | Why | Where |
|---|---|---|
| A delete command for a recap | the operator asked for a Delete button; the app has no such command | E5.3 |
| A saved field for the date option | the operator ruled the option is per campaign | E5.2 |
| The UI smoke rows follow the screens | 51 of 259 rows mention the ids these screens use (`technical-design.md §5`) | E6.2 |
| STC-40's "top-right" menu ruling is replaced | CODEX-50 | `decisions.md` D-15; E4.2 changes the code comment |
| Architecture docs say the new gear tabs and the new `campaign.json` field | closure obligation | E7.4 |

## Candidates (operator decides; not in this package)

| Item | Note |
|---|---|
| More values on the collapsed stat line | operator: maybe later, after user feedback (CODEX-48) |
| The other 111 Paizo books | CODEX-14; the operator took it out of STC-49 on 2026-12-09 |
| A single backend swap command, in place of two calls | cleaner; touches a file STC-48 writes; revisit when STC-48 is merged |
| A stored "the one-time move ran" mark | only if the operator overturns lead choice 1 (`risks-and-open-questions.md §6`) |

## Excluded

| Item | Why |
|---|---|
| A figure per game system | operator, 2026-12-09: one figure for all |
| A "Carried, not packed" group on the Pack tab | operator, 2026-12-10: no such place |
| A change to the default Party Resources page | operator, 2026-12-10: "disregard" (the text sent was the current text) |
| A change to the import | `decisions.md` D-12 |

## What this package pushes on

Nothing yet. A card that finds work for a later package makes a `Feature` card with that package's intake tag
(`workflow-instruction.md §2.6`).

## Sibling registers

`../stc-41-gear-and-equipment-sets/` and `../stc-42-pcgen-import-and-campaign-folder/` (closed; built these screens).
STC-47 and STC-48 are open in their own trees.
