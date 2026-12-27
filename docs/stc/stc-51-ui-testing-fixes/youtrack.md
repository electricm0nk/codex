---
title: STC-51 — YouTrack card map
artifact_type: board-map
bundle_id: STC-51
date: 2026-12-27
---

# STC-51 — YouTrack card map

YouTrack holds the status; this file holds the map. Server `https://trantor.youtrack.cloud`, project `CODEX`
(project id `0-2`). Made by REST on 2026-12-27 by the second package author; every step worked (two needed a workaround, §5). The card set is
`artifacts/cycle_0/card-plan.json`: 29 work cards and 3 closure cards
(`python3 -c "import json;print(json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'))['card_count'])"`).

## 1. What was made

| Thing | Id | Notes |
|---|---|---|
| Epic "STC-51: fixes and improvements from UI testing" | CODEX-439 | type `Epic`, state `Open` |
| Work cards, one per card of the plan | CODEX-440 to CODEX-471 | type `Task`, state `Open`, subtask of CODEX-439; summary `<card id> <title>`; description = criterion, owned files, test first, depends on |
| Board `Codex STC-51` | agile `218-22`, sprint `233-18` "STC-51" | columns Open, In Progress, Done, Verified (field State); swimlanes off; shared with `todd`, read and update |
| Rulings Q-1 to Q-7 (`risks-and-open-questions.md` §3) | 8 comments on CODEX-440, CODEX-442, CODEX-449 (2), CODEX-451, CODEX-457 (2), CODEX-458 | each with its options and the lead's pick; those 6 cards tagged `needs-todd` (tag shared with `todd` before this package). Q-8 was the lead's, was not on a card, and is closed (E8.2 moves the version). Answered 2026-12-27 (`decisions.md` D-16): each answer is a comment on its card, the tag is off all six, and the descriptions of CODEX-440, 442, 449, 450, 451, 457 (and its summary), 458 are rewritten to the answers by `update_issue` |
| Tag `STC-51-intake` | tag `10-23` | made at package build (intake "Not done at intake"); shared with `todd`, read and tag. No card carries it today: the operator filed no intake card |

No intake card exists for STC-51: the intake is the file `docs/stc/stc-51-intake.md`. The waiting cards below take the
place of intake cards.

## 2. Work cards

"Depends on" is a YouTrack `depends on` link, one per wait of the plan. "Serves" is a `relates to` link to a waiting
card.

| Card | YouTrack | Depends on | Serves |
|---|---|---|---|
| E0.1 | CODEX-440 | — | — |
| E0.2 | CODEX-441 | E0.1 | — |
| E0.3 | CODEX-442 | E0.1, E0.2 | — |
| E0.4 | CODEX-443 | — | CODEX-150, CODEX-411, CODEX-412 |
| E1.1 | CODEX-444 | E0.3 | — |
| E1.2 | CODEX-445 | E1.1 | — |
| E1.3 | CODEX-446 | E1.2, E0.3 | — |
| E1.4 | CODEX-447 | E1.3, E0.3 | — |
| E2.1 | CODEX-448 | E0.3, E7.2 | — |
| E2.2 | CODEX-449 | — | — |
| E2.3 | CODEX-450 | E2.1, E2.2, E3.2, E7.4 | — |
| E3.1 | CODEX-451 | E0.4 | — |
| E3.2 | CODEX-452 | E3.1 | — |
| E3.3 | CODEX-453 | — | — |
| E4.1 | CODEX-454 | — | — |
| E5.1 | CODEX-455 | — | — |
| E5.2 | CODEX-456 | E5.1 | — |
| E5.3 | CODEX-457 | E5.2 | — |
| E5.4 | CODEX-458 | E5.3 | — |
| E6.1 | CODEX-459 | — | CODEX-424 |
| E6.2 | CODEX-460 | E0.2 | CODEX-143 |
| E6.3 | CODEX-461 | — | CODEX-135 |
| E7.1 | CODEX-462 | E0.4 | — |
| E7.2 | CODEX-463 | E0.4, E4.1 | CODEX-150 |
| E7.3 | CODEX-464 | E0.4 | — |
| E7.4 | CODEX-465 | E0.4, E7.1 | CODEX-150 |
| E7.5 | CODEX-466 | E0.4, E2.2, E6.2 | CODEX-411, CODEX-412 |
| E7.6 | CODEX-467 | E7.1, E7.2, E7.3, E7.4, E7.5, E2.3 | CODEX-150 |
| E7.7 | CODEX-468 | E7.1, E7.2, E7.3, E7.4, E7.5, E7.6 | — |
| E8.1 | CODEX-469 | E1.4, E2.3, E3.2, E3.3, E4.1, E5.4, E6.1, E6.2, E6.3, E7.7 | CODEX-150 |
| E8.2 | CODEX-470 | E8.1 | CODEX-135 |
| E8.3 | CODEX-471 | E8.2 | CODEX-424, CODEX-143, CODEX-135, CODEX-150, CODEX-411, CODEX-412 |

## 3. Waiting cards the package takes in (answer 5)

Each is linked `relates to` the work cards that serve it, and to CODEX-439. Each was then set to `Done` with a
comment that names those work cards. Their status is read from the work cards from now on.

| Waiting card | Work cards |
|---|---|
| CODEX-424 (labels show bare codes) | CODEX-459 (E6.1), CODEX-471 (E8.3) |
| CODEX-143 (gauntlet weight) | CODEX-460 (E6.2), CODEX-471 (E8.3) |
| CODEX-135 (pack sheet marks) | CODEX-461 (E6.3), CODEX-470 (E8.2), CODEX-471 (E8.3) |
| CODEX-150 (gear move speed) | CODEX-443 (E0.4), CODEX-463 (E7.2), CODEX-465 (E7.4), CODEX-467 (E7.6), CODEX-469 (E8.1), CODEX-471 (E8.3) |
| CODEX-411 (held set once per compute) | CODEX-443 (E0.4), CODEX-466 (E7.5), CODEX-471 (E8.3) |
| CODEX-412 (fact-granted rules for every character) | CODEX-443 (E0.4), CODEX-466 (E7.5), CODEX-471 (E8.3) |

Before the close, CODEX-135 was `Open` and the other five were `Submitted`.

## 4. Read-back (2026-12-27)

| Check | Result |
|---|---|
| Board cards: `GET /api/agiles/218-22?fields=sprints(issues(idReadable))`, count | 33 (32 work cards and the Epic) |
| States of the board cards, counted | 33 `Open`; every state is a board column |
| Types of the board cards, counted | 1 `Epic`, 32 `Task` |
| Swimlanes: `GET /api/agiles/218-22?fields=swimlaneSettings` | `null` (off) |
| `subtask of: CODEX-439`, count | 32, equal to `card_count.all` of the plan |
| `depends on` pairs (inward `Depend` links of each subtask) against the plan's `depends_on` | 54 of 54 pairs equal |
| `relates to` pairs from work cards to waiting cards against the plan's items | 19 of 19 pairs equal |
| States of the six waiting cards | 6 `Done` |

The pair counts come from the plan with
`python3 -c "import json;d=json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'));cs=[c for e in d['epics'] for c in e['cards']];print(sum(len(c['depends_on']) for c in cs), sum(1 for c in cs for i in c['items'] if i.startswith('CODEX-')))"`
(prints `54 19`).

Read it again with the MCP tools: `search_issues` query `subtask of: CODEX-439` (State in the result), and
`Board {Codex STC-51}: STC-51` for the board. The closure check of `acceptance-and-verification.md` (Board row) is the
query `project: CODEX subtask of: CODEX-439 State: -Done, -Verified`: it must return nothing.

## 5. Workarounds and traps

- **Board by REST, not MCP.** The MCP tools have no board call. `POST /api/agiles` with the column field given by
  name fails ("unable to locate an CustomField-type entity"). It works with the field id of `State`, read from the
  STC-50 board (`GET /api/agiles/218-16?fields=columnSettings(field(id))` gives `173-2`).
- **Sprint name.** A new board starts with a sprint called "First sprint"; it was renamed `STC-51` with
  `POST /api/agiles/218-22/sprints/233-18 {"name":"STC-51"}`.
- **Adding a card to the board.** `POST /api/agiles/218-22/sprints/233-18/issues` with `{"id":<database id>,"$type":"Issue"}`
  (the database id from `GET /api/issues/<CODEX-n>?fields=id`).
- **Link direction.** On a `Depend` link, `INWARD` reads "depends on" and `OUTWARD` reads "is required for". A
  read-back that counts `OUTWARD` shows a false mismatch.
- **Links by command.** `POST /api/commands` with `depends on <id>`, `relates to <id>`, `subtask of <id>`,
  `Type Task State Open`; an empty answer `{}` means it worked.
- **The key.** Read from Vault (mount `hermes`, path `youtrack/cloud`, field `token`) with the AppRole login at use
  time; held in a shell variable only, never printed or written.

## 6. States

`Open` -> `In Progress` (the card agent, at start) -> `Done` (the card agent, when its check passes and its work is
pushed). `Verified` is the operator's; no agent sets it. CODEX-439 goes to `In Progress` with the first card and to
`Done` at closure (E8.3). A card that waits for a ruling goes back to `Open` with tag `needs-todd`
(`workflow-instruction.md` §2.5). At closure the board shows only `Done` and `Verified`.

## 7. Found cards

A card a run finds goes here, in a table that starts at the first one: `Task`, subtask of CODEX-439, on the board,
`relates to` the card that found it (`workflow-instruction.md` §2.6). None yet.
