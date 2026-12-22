---
title: STC-48 — YouTrack card map
artifact_type: board-map
bundle_id: STC-48
date: 2026-12-09
---

# STC-48 — YouTrack card map

This file replaces `kanban.md` for this package. **YouTrack holds the status; this file holds only the map.** If this file and
YouTrack disagree on a card's state, YouTrack is right. Server `https://trantor.youtrack.cloud`, project `CODEX`, board
`Codex STC-48` (agile `218-4`, sprint `233-3`).

## 1. The two kinds of card

| Kind | Type | Marker | On the board? | Made by |
|---|---|---|---|---|
| Intake card | `Feature` | tag `STC-NN-intake` | may be (operator, 2026-12-09); closed when its work cards are made | the operator, with the lead; refined by comments |
| Work card | `Task` | subtask of `CODEX-1`; on the sprint | yes | the agent that builds the package (this file), or any agent that finds work mid-run |
| Epic card | `Epic` | `CODEX-1` | yes | the lead |

The operator moves an intake card to another package by changing its tag. **Read the tag at package build time**, not an
earlier list. Work cards do not match intake cards one to one: a work card links `relates to` every intake card it serves.
**An intake card is closed (`Done`) when its work cards are made**, with a comment that names them. It stays on the board as a closed card. Whether the work is finished is read from the work cards, not from the intake card (E5.1 checks both).

## 2. Intake cards (tag `STC-48-intake`) — 15

| Intake | What | Served by |
|---|---|---|
| CODEX-3 | Adventurer's Armory | E1.1 = CODEX-18 |
| CODEX-7 | Technology Guide | E1.2 = CODEX-19 |
| CODEX-9 | Monster Hunter's Handbook | E1.3 = CODEX-20 |
| CODEX-6 | Animal Archive | E1.4 = CODEX-21 |
| CODEX-4 | Martial Arts Handbook | E1.5 = CODEX-22 |
| CODEX-5 | Advanced Class Origins | E1.6 = CODEX-23 |
| CODEX-10 | Occult Origins | E1.7 = CODEX-24 |
| CODEX-11 | Haunted Heroes Handbook | E1.8 = CODEX-25 |
| CODEX-8 | Heroes of Golarion | E1.9 = CODEX-26 |
| CODEX-2 | Blood of the Beast | E1.10 = CODEX-27 |
| CODEX-12 | Retire the old release-notes label | E4.1 = CODEX-31 |
| CODEX-13 | Retire the other old values kept for installed apps | E4.2 = CODEX-32 |
| CODEX-15 | License sort of every other publisher and system | E3.1 = CODEX-30 |
| CODEX-82 | Pack A: the publisher's sheet PDF is the template for the printed sheet (late, 2026-12-11) | E6.1–E6.5 = CODEX-83…87; E6.6–E6.8 = CODEX-132…134 (follow-up, 2026-12-14) |
| CODEX-89 | The import rows, names and review findings STC-47 left (`docs/stc/stc-48-intake.md` item 4; made by E0.3, 2026-12-14) | E7.1–E7.11 = CODEX-90…100 |

15 rows: 10 books + CODEX-12 + CODEX-13 + CODEX-15 + CODEX-82 + CODEX-89. Check: the YouTrack search `tag: STC-48-intake` returns these 15 and no
other; `tag: STC-49-intake` returns CODEX-14 (the other 111 books), CODEX-135 (marks drawn at page positions where a pack's sheet form has no field; filed by the E6.6 design step, 2026-12-14, no parent, not on the board) and CODEX-101 (monster, kit and racial-hit-dice classes past the first three; `docs/stc/stc-48-intake.md` item 5, filed by E0.3, no parent, not on the board) among the other packages' cards. E0.1 re-reads both searches and compares them with this
table. A card the operator moved is a card this table must follow, and a new tagged card needs a work card (§1).

## 3. Work cards — 44

| Card | YouTrack | Tier | Depends on | Serves intake |
|---|---|---|---|---|
| E0.1 Launch preflight | CODEX-16 | sonnet | operator go, STC-47 merged | — |
| E0.2 Count the 10 books again | CODEX-17 | sonnet | E0.1 | the 10 books |
| E0.3 Intake: cards for the work STC-47 left | CODEX-88 | sonnet | E0.1 | CODEX-89 |
| E1.1 Adventurer's Armory | CODEX-18 | opus | E0.2 | CODEX-3 |
| E1.2 Technology Guide | CODEX-19 | opus | E1.1 | CODEX-7 |
| E1.3 Monster Hunter's Handbook | CODEX-20 | opus | E1.2 | CODEX-9 |
| E1.4 Animal Archive | CODEX-21 | opus | E1.3 | CODEX-6 |
| E1.5 Martial Arts Handbook | CODEX-22 | opus | E1.4 | CODEX-4 |
| E1.6 Advanced Class Origins | CODEX-23 | opus | E1.5 | CODEX-5 |
| E1.7 Occult Origins | CODEX-24 | opus | E1.6 | CODEX-10 |
| E1.8 Haunted Heroes Handbook | CODEX-25 | opus | E1.7 | CODEX-11 |
| E1.9 Heroes of Golarion | CODEX-26 | opus | E1.8 | CODEX-8 |
| E1.10 Blood of the Beast | CODEX-27 | opus | E1.9 | CODEX-2 |
| E2.1 Independent check of the 10 books | CODEX-28 | opus | E1.10 | — |
| E2.2 Full check and count floors | CODEX-29 | sonnet | E2.1, E6.5, E6.6–E6.8, E7.1–E7.11 | — |
| E3.1 License sort | CODEX-30 | opus | E0.1 | CODEX-15 |
| E4.1 Retire the release-notes label | CODEX-31 | opus | E2.2 | CODEX-12 |
| E4.2 Retire the other legacy values | CODEX-32 | opus | E4.1 | CODEX-13 |
| E5.1 Closure scan | CODEX-33 | sonnet | E2.2, E3.1, E4.2, E6.6–E6.8, E7.1–E7.11, E8.1 | all |
| E5.2 Retrospective | CODEX-34 | opus | E5.1 | — |
| E5.3 Sweep | CODEX-35 | haiku | E5.2 | — |
| E5.4 Architecture docs and release notes | CODEX-36 | sonnet | E5.3 | — |
| E5.5 Pull request, merge, alpha | CODEX-37 | haiku | E5.4 | — |
| E5.6 Graphify, last | CODEX-38 | haiku | E5.5 | — |
| E6.1 Read the sheet form; three rulings | CODEX-83 | opus | E0.1 | CODEX-82 |
| E6.2 Pack rules 1.1: sheet form and field map | CODEX-84 | opus | E6.1 | CODEX-82 |
| E6.3 Checker refuses an unsafe form | CODEX-85 | opus | E6.2 | CODEX-82 |
| E6.4 Print fills the form | CODEX-86 | opus | E6.3 | CODEX-82 |
| E6.5 Example pack form; docs | CODEX-87 | sonnet | E6.4 | CODEX-82 |
| E6.6 Rules 1.1 extended: one widget, check-box groups; checker | CODEX-132 | opus | E6.5 | CODEX-82 |
| E6.7 Print fills one widget, check boxes, groups | CODEX-133 | opus | E6.6 | CODEX-82 |
| E6.8 Example pack: one check box, one group; docs | CODEX-134 | sonnet | E6.7 | CODEX-82 |
| E8.1 Linux AppImage starts on a Wayland host; menu entry keeps a launch setting (late, operator, 2026-12-16) | CODEX-171 | opus | — | — (operator, direct) |
| E7.1 R1 weapon and armour numbers (39 rows) | CODEX-90 | opus | E7.11 | CODEX-89 |
| E7.2 R2 converter grants, gear weights, load (140 rows) | CODEX-91 | opus | E7.11, E1.10 | CODEX-89 |
| E7.3 R3 the importer: drone, feat and spell choices (84 rows) | CODEX-92 | opus | E7.11 | CODEX-89 |
| E7.4 R4 the comparison's readers (35 rows) | CODEX-93 | sonnet | E7.11 | CODEX-89 |
| E7.5 R5 casting numbers (16 rows) | CODEX-94 | opus | E7.11 | CODEX-89 |
| E7.6 R6 the hub's speed and skill rows (14 rows) | CODEX-95 | opus | E7.11 | CODEX-89 |
| E7.7 R7 the creature race on the sheet (108 rows) | CODEX-96 | opus | E7.1, E7.2 | CODEX-89 |
| E7.8 R8 same name in two books (61 names, T-3, variant feats) | CODEX-97 | opus | E7.11 | CODEX-89 |
| E7.9 R9 review-4 findings R4-5, R4-10, R4-11, R4-12 | CODEX-98 | opus | E7.11, E7.5, E7.6 | CODEX-89 |
| E7.10 R10 the STC-47 tail's gaps | CODEX-99 | opus | E7.11, E7.6, E7.9 | CODEX-89 |
| E7.11 R11 the tail review's T-1, T-2, T-4, T-5, T-6 | CODEX-100 | opus | E6.5 | CODEX-89 |

Check that the table and the board agree (E0.1, and the lead at every wave end): the YouTrack search `subtask of: CODEX-1`
returns these 43 cards plus any card made mid-run (`§5`); compare its ID list with the YouTrack column above. A card on the
board but not in the table is a mid-run card and must have its own comment saying where it came from.

## 4. States

`Open` (not started) → `In Progress` (an agent started it) → `Done` (the receipt says `complete`). `Verified` belongs to the
operator. A card never goes back by itself: if a `Done` card turns out wrong, **reopen it** (`Reopened`), comment why, and
log a `rework` retro event.

## 5. Making a card mid-run

`workflow-instruction.md §2.6` has the full rule. In short: type `Task`, parent `CODEX-1`, summary starts `Found in E<n>.<m>:`,
add it to the sprint, link it `relates to` the card it came from, and say so in a comment on that card.

## 6. Adding a card to the board

The YouTrack tools in the agent's tool list have no board call. Use the web API, with the key the YouTrack tools already use:

```bash
yt(){ curl -sS -m 30 -H "$(jq -r '"Authorization: "+.mcpServers.youtrack.headers.Authorization' ~/.claude.json)" -H 'Content-Type: application/json' "$@"; }
B=https://trantor.youtrack.cloud/api
id=$(yt -g "$B/issues/CODEX-NN?fields=id" | jq -r .id)
yt -g "$B/agiles/218-4/sprints/233-3/issues?fields=idReadable" -d "{\"id\":\"$id\",\"\$type\":\"Issue\"}"
```

The board `Codex STC-48` is shared with `todd` (read and update). Intake cards are on the board too (59 cards: CODEX-1, 43 work, 15 intake; check `Board {Codex STC-48}: STC-48`): when the operator moves an intake card to another package by tag, the lead moves it to that package's board at the next reconcile.

Check it landed: `search_issues` with query `Board {Codex STC-48}: STC-48`. Never print the key. (A tag that adds a card to the
board was tried on 2026-12-09 and does **not** work; do not rely on one.)
