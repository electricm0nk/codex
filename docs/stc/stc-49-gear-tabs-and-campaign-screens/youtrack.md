---
title: STC-49 — YouTrack card map
artifact_type: board-map
bundle_id: STC-49
date: 2026-12-10
---

# STC-49 — YouTrack card map

This file replaces `kanban.md` for this package. **YouTrack holds the status; this file holds only the map.** If this
file and YouTrack disagree on a card's state, YouTrack is right. Server `https://trantor.youtrack.cloud`, project
`CODEX`, board `Codex STC-49` (agile `218-5`, sprint `233-4`). The board is shared with user `todd`, read and update
(read back on 2026-12-10 with the board read of §6).

## 1. The kinds of card

| Kind | Type | Marker | On the board? | Made by |
|---|---|---|---|---|
| Intake card | `Feature` (two `Bug`: CODEX-52, CODEX-80) | tag `STC-49-intake` | yes; closed when its work cards are made | the operator, with the lead |
| Work card | `Task` | subtask of `CODEX-53`; on the sprint | yes | the lead at package build, or any agent that finds work mid-run |
| Epic card | `Epic` | `CODEX-53` | yes | the lead |

The operator moves an intake card to another package by changing its tag. Work cards do not match intake cards one to
one: a work card links `relates to` every intake card it serves. **Whether the work is finished is read from the work
cards, not from the intake card** (E7.1 checks both).

## 2. Intake cards (tag `STC-49-intake`) — 15

| Intake | What | Served by |
|---|---|---|
| CODEX-39 | Mannequin view of worn equipment | E2.1 = CODEX-58 |
| CODEX-40 | Drag gear onto the mannequin to wear it | E1.3 = CODEX-57, E2.3 = CODEX-60 |
| CODEX-41 | Mannequin art and layout direction | E2.1 = CODEX-58 |
| CODEX-42 | Must run beside STC-48: frontend files | E0.1 = CODEX-54, and the write-scope rule of every card |
| CODEX-43 | Three tabs: Loadout, Pack, Stash | E1.1 = CODEX-55, E3.2 = CODEX-62, E3.4 = CODEX-64 |
| CODEX-44 | Loadout list: wearables by slot, slotless wearables, sets | E1.2 = CODEX-56, E2.2 = CODEX-59 |
| CODEX-45 | Pack tab and the worn-weight note | E3.1 = CODEX-61 |
| CODEX-46 | Container list: weight and type columns, sort inside each container | E1.2 = CODEX-56, E3.1 = CODEX-61 |
| CODEX-47 | Pack and vault drop targets; where a swapped-out item goes; loose items | E1.2 = CODEX-56, E1.3 = CODEX-57, E2.3 = CODEX-60, E3.3 = CODEX-63, E3.4 = CODEX-64 |
| CODEX-48 | Collapse the stat block into one line | E4.1 = CODEX-67 |
| CODEX-49 | Adventure Log: view pane, date column option, Add / Edit / Delete | E5.2 = CODEX-69, E5.3 = CODEX-70, E5.4 = CODEX-71 |
| CODEX-50 | Menu always at the top left | E4.2 = CODEX-65 |
| CODEX-51 | Campaign Manager screen: static display, Open campaign button | E5.1 = CODEX-68 |
| CODEX-52 | Defect: Open then Cancel loses the open character | E4.3 = CODEX-66 |
| CODEX-80 | Defect: a rule-pack character is lost on Close, or cannot be found (added 2026-12-11) | E4.4 = CODEX-81 |

15 rows. Check: the YouTrack search `tag: STC-49-intake` returns these 15 and no other. E0.1 runs that search again
and compares it with this table; a new tagged card needs a work card.

## 3. Work cards — 27

| Card | YouTrack | Tier | Depends on | Serves intake |
|---|---|---|---|---|
| E0.1 Launch preflight | CODEX-54 | sonnet | operator go | CODEX-42 |
| E1.1 Three tabs and the place rule | CODEX-55 | opus | E0.1 | CODEX-43 |
| E1.2 Item kind and slotless wearable | CODEX-56 | opus | E1.1 | CODEX-44, 46, 47 |
| E1.3 Move rules | CODEX-57 | opus | E1.2 | CODEX-40, 47 |
| E2.1 Figure and slot table | CODEX-58 | opus | E1.3 | CODEX-39, 41 |
| E2.2 Loadout list and sets | CODEX-59 | opus | E2.1 | CODEX-44 |
| E2.3 Wear and take off | CODEX-60 | opus | E2.2 | CODEX-40, 47 |
| E3.1 Pack tab | CODEX-61 | opus | E2.3 | CODEX-45, 46 |
| E3.2 Stash tab | CODEX-62 | sonnet | E3.1 | CODEX-43 |
| E3.3 Pack and vault icons | CODEX-63 | opus | E3.2 | CODEX-47 |
| E3.4 One-time move | CODEX-64 | opus | E3.3 | CODEX-43, 47 |
| E4.2 Menu top left | CODEX-65 | sonnet | E0.1 | CODEX-50 |
| E4.3 Open then Cancel | CODEX-66 | sonnet | E4.2 | CODEX-52 |
| E4.1 Collapse the stat block | CODEX-67 | opus | E4.3, E1.1 | CODEX-48 |
| E4.4 Rule-pack characters: find and keep | CODEX-81 | opus | E4.1 | CODEX-80 |
| E5.1 Campaign Manager screen | CODEX-68 | sonnet | E0.1 | CODEX-51 |
| E5.2 Date column option | CODEX-69 | sonnet | E5.1 | CODEX-49 |
| E5.3 Delete a recap, backend | CODEX-70 | opus | E5.2 | CODEX-49 |
| E5.4 Adventure Log screen | CODEX-71 | opus | E5.3 | CODEX-49 |
| E6.1 Independent check | CODEX-72 | opus | E3.4, E4.4, E5.4 | all |
| E6.2 Smoke rows and the full check | CODEX-73 | sonnet | E6.1 and the cards it raised | all |
| E7.1 Closure scan | CODEX-74 | sonnet | E6.2 | all |
| E7.2 Retrospective | CODEX-75 | opus | E7.1 | — |
| E7.3 Sweep | CODEX-76 | haiku | E7.2 | — |
| E7.4 Version, docs, release notes | CODEX-77 | sonnet | E7.3 | — |
| E7.5 PR, merge, alpha | CODEX-78 | haiku | E7.4 | — |
| E7.6 Graphify, last | CODEX-79 | haiku | E7.5 | — |

Check that the table and the board agree (E0.1, and the lead at every wave end): the YouTrack search
`subtask of: CODEX-53` returns these 27 cards plus any card made mid-run (§5); compare its ID list with the YouTrack
column above. A card on the board but not in the table is a mid-run card and must have its own comment saying where
it came from.

## 4. States

`Open` (not started) → `In Progress` (an agent started it) → `Done` (the receipt says `complete` and the work is on
`tranche-49`). `Verified` belongs to the operator. A card never goes back by itself: if a `Done` card turns out wrong,
**reopen it** (`Reopened`), comment why, and log a `rework` retro event. A card waiting on the operator is `Open` with
the tag `needs-todd`.

Who moves a card: **the agent that runs it** (`workflow-instruction.md §2.6`, steps 1 and 3). The lead checks every
card against its receipt after every wave and fixes any that is wrong (`workflow-instruction.md §2.7`).

## 5. Making a card mid-run

`workflow-instruction.md §2.6` step 6 has the full rule. In short: type `Task`, parent `CODEX-53`, summary starts
`Found in E<n>.<m>:`, add it to the board (§6), link it `relates to` the card it came from, and say so in a comment on
that card.

## 6. Reading the board, and adding a card to it

The YouTrack tools in the agent's tool list have no board call. Use the web API, with the key the YouTrack tools
already use. Never print the key.

```bash
yt(){ curl -sS -m 30 -H "$(jq -r '"Authorization: "+.mcpServers.youtrack.headers.Authorization' ~/.claude.json)" -H 'Content-Type: application/json' "$@"; }
B=https://trantor.youtrack.cloud/api
# read: who can see the board, and what is on it
yt -g "$B/agiles/218-5?fields=name,readSharingSettings(permittedUsers(login)),updateSharingSettings(permittedUsers(login))"
yt -g "$B/agiles/218-5/sprints/233-4/issues?fields=idReadable&\$top=200"
# add one card
id=$(yt -g "$B/issues/CODEX-NN?fields=id" | jq -r .id)
yt "$B/agiles/218-5/sprints/233-4/issues?fields=idReadable" -d "{\"id\":\"$id\",\"\$type\":\"Issue\"}"
```

On the board after CODEX-80 was added (2026-12-11): 43 cards = CODEX-53, the 27 work cards and the 15 intake cards (the
second `yt` line above, counted with `jq length`; denominator: every card on sprint `233-4`). A new tag, if one is
made, must be shared with user `todd`, or the operator cannot see it.

## 7. Mid-run cards

| Card | Found by | What | State at the lanes' end (2026-12-14) |
|---|---|---|---|
| CODEX-102 | E4.4 | Main menu off the pack build screen leaves without the Close question | `Open`; runs before E6.1 |
| CODEX-103 | E4.4 | name-term guard hits in the E4.2 and E4.3 receipts | `Open`; runs before E6.1 |
| CODEX-106 | E2.1 | the Gear tab page still scrolls; needs a `CharacterSheet.tsx` layout change | `Open`; runs before E6.1 |

State at the end of the second run (2026-12-14, run `wf_25b2edc1-8ef`); search `subtask of: CODEX-53` = 38 cards:

| Card | Found by | What | State |
|---|---|---|---|
| CODEX-102, 103, 106 | (above) | (above) | `Done` |
| CODEX-107 | E6.1 | Enter / double-click on a worn item, and Move to "Carried", leave an item carried in no container | `Done` |
| CODEX-108 | E6.1 | the figure's dot numbers are too small on a short board | `Done` |
| CODEX-109 | E6.1 | the in-app checks that E6.1 could not run | `Done` |
| CODEX-116 | CODEX-109 | in the running app the Loadout figure is cut off; the Gear tab box scrolls (3 smoke rows) | third run |
| CODEX-122 | E6.2 | items bought from the Market show as "outside demo corpus", no weight, not containers; red on `develop` too (22 smoke rows) | third run |
| CODEX-126 | E6.2 | Close, then Cancel on the Load list, opens the closed sheet again (1 smoke row) | third run |
| CODEX-128 | E6.2 | "(over capacity)" shows with the capacity override on (1 smoke row) | third run |
| CODEX-129 | E6.2 | an item made with the Market's Create does not show on the Gear tab (1 smoke row) | third run |

State at the end of the third run (2026-12-14, run `wf_b49e9ea5-8a8`); search `subtask of: CODEX-53` = 43 cards, 32 `Done`:

| Card | Found by | What | State |
|---|---|---|---|
| CODEX-116, 122, 126, 128, 129 | (above) | (above) | `Done` |
| CODEX-131 | CODEX-122 | three gear smoke rows stayed red after CODEX-122: the waits were too short | `Done` (closed by CODEX-122) |
| CODEX-138 | E6.2 | the Couatl monster race is not offered at character creation with the whole corpus (1 smoke row) | fourth run |
| CODEX-139 | E6.2 | with the whole corpus, the first class list, the first feat picker and a sheet reload are slow | fourth run |
| CODEX-140 | E6.2 | a cleric's deity does not grant the favored weapon's proficiency with the whole corpus (1 smoke row) | fourth run |
| CODEX-141 | E6.2 | a Psion's Spells tab prints `Level 1` and `highest power level 0` with the whole corpus (1 smoke row) | fourth run |

State at the end of the fourth run (2026-12-15, run `wf_6efd2be5-d6d`); search `subtask of: CODEX-53` = 46 cards, 38 `Done`:

| Card | Found by | What | State |
|---|---|---|---|
| CODEX-138, 139, 140, 141 | (above) | (above) | `Done` |
| CODEX-142 | CODEX-141 | the printed spell page of a manifester prints per-level known lines (found by reading) | `Done` |
| CODEX-148 | E6.2 | Enter on a worn Longsword moves nothing unless the market rows ran first | `Done` (the row waited too short a time; `todd-review`) |
| CODEX-149 | E7.1 | CODEX-101 and CODEX-135 carried `STC-49-intake` but are features for a later package; moved to tag `next-package-intake` (`todd-review`) | `Done` |
| CODEX-150 | CODEX-148 | a gear write is slow on a fresh app (each write loads the sheet three times); a Feature with tag `next-package-intake`, no parent, not on the package board | `Submitted`; not a card of this package |
