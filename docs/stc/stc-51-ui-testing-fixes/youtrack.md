---
title: STC-51 — YouTrack card map
artifact_type: board-map
bundle_id: STC-51
date: 2026-12-27
---

# STC-51 — YouTrack card map

YouTrack holds the status; this file holds the map. Server `https://trantor.youtrack.cloud`, project `CODEX`
(project id `0-2`). Made by REST on 2026-12-27 by the second package author; every step worked (two needed a workaround, §5). The card set is
`artifacts/cycle_0/card-plan.json`: 29 work cards and 3 closure cards at package build; 13 found cards (epic E9) were added on 2026-12-28 (§7), E9.14 the same day (D-35), E9.15 to E9.19 on 2026-12-29 (D-49, D-50), and E9.20 to E9.23 the same day after run 5 (D-54 to D-57; 55 cards now)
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
| E1.4 | CODEX-447 | E1.3, E0.3, E9.14 (D-48) | — |
| E2.1 | CODEX-448 | E0.3, E7.2, E9.2 | — |
| E2.2 | CODEX-449 | — | — |
| E2.3 | CODEX-450 | E2.1, E2.2, E3.2, E7.4, E9.1, E9.3 | — |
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
| E7.6 | CODEX-467 | E7.1, E7.2, E7.3, E7.4, E7.5, E2.3, E1.4, E9.1, E9.2, E9.3, E9.4, E9.5, E9.6, E9.10, E9.12, E9.14 (E9.7 removed, D-39), E1.3, E9.15, E9.16, E9.19 (D-52) | CODEX-150 |
| E7.7 | CODEX-468 | E7.1, E7.2, E7.3, E7.4, E7.5, E7.6, E9.2, E7.8, E9.25 (D-70), E7.9 (D-75), E9.26, E7.10, E7.11 (D-81), E9.27 (D-85) | — |
| E8.1 | CODEX-469 | E1.4, E2.3, E3.2, E3.3, E4.1, E5.4, E6.1, E6.2, E6.3, E7.7, E9.1 to E9.14, E1.3, E7.6, E9.15 to E9.19 (D-51), E9.20 to E9.24, E7.8, E9.25 (D-70), E7.9 (D-75), E9.26, E7.10, E7.11 (D-81), E9.27 (D-85) | CODEX-150 |
| E8.2 | CODEX-470 (also closes CODEX-501, D-49) | E8.1 | CODEX-135 |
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
`relates to` the card that found it (`workflow-instruction.md` §2.6).

Runs 1 and 2 filed CODEX-472 to CODEX-496; CODEX-497 was filed on 2026-12-28 from the note of E6.1's checker. The lead
planned them on 2026-12-28 as epic E9 (`decisions.md` D-32). Each planned card is `Open`, with its E9 id, its owned
files and its waits in its description, and one `depends on` link per wait. A card under "Also closes" was merged into
the planned card (one cause or one file); it stays `Open`, says so in a comment, `relates to` the planned card, and is
set `Done` with it.

| Card | YouTrack | Also closes | Depends on | Tier |
|---|---|---|---|---|
| E9.1 | CODEX-495 | — | — | opus |
| E9.2 | CODEX-474 | — | E7.2 | opus |
| E9.3 | CODEX-489 | CODEX-485, CODEX-486, CODEX-490 | E9.1 (D-34) | opus |
| E9.4 | CODEX-491 | CODEX-492 | E9.1, E9.7 (D-52) | opus |
| E9.5 | CODEX-475 | — | E9.14 (D-35) | opus |
| E9.6 | CODEX-488 | — | E1.2, E1.3, E9.5 | opus |
| E9.7 | CODEX-487 | — | E9.18 (D-52) | opus |
| E9.8 | CODEX-477 | CODEX-478, CODEX-479 | — | opus |
| E9.9 | CODEX-483 | — | — | opus |
| E9.10 | CODEX-494 | CODEX-484, CODEX-493 | E1.4 | opus |
| E9.11 | CODEX-472 | — | — | opus |
| E9.12 | CODEX-496 | — | — | sonnet |
| E9.13 | CODEX-497 | — | — | sonnet |
| E9.14 | CODEX-499 | — | E9.3 | opus |
| E9.15 | CODEX-498 | — | — | opus |
| E9.16 | CODEX-500 | — | E1.3, E9.15 | opus |
| E9.17 | CODEX-480 | — | E9.18 | opus |
| E9.18 | CODEX-481 | — | — | opus |
| E9.19 | CODEX-482 | — | E9.10, E9.17 | opus |
| E9.20 | CODEX-502 | — | — | opus |
| E9.21 | CODEX-503 | — | E9.20, E9.22 (D-55) | opus |
| E9.22 | CODEX-504 | CODEX-505 | — | opus |
| E9.23 | CODEX-506 | — | — | sonnet |
| E9.24 | CODEX-507 | — | — | opus |
| E9.25 | CODEX-509 | CODEX-510, CODEX-511 | E9.26 (D-81), E9.27 (D-85) | opus |
| E9.26 | CODEX-514 | CODEX-519 (D-82) | — | opus |
| E9.27 | CODEX-518 | — | E9.26 (D-85) | opus |
| E7.8 (epic E7) | CODEX-508 | — | — | opus |
| E7.9 (epic E7) | CODEX-512 | — | — | opus |
| E7.10 (epic E7) | CODEX-513 | — | E7.11 (D-81) | opus |
| E7.11 (epic E7) | CODEX-515 | — | — | sonnet |

Not planned:

| YouTrack | State | Why |
|---|---|---|
| CODEX-476 | Done | closed by E1.1 (f30d00a2c57): its 16 rows left the first sample's desktop differences (artifacts/epic_1/E1.1_cycle_receipt.md, 'Figures'); D-32 |
| CODEX-501 | Open | docs-only (the name guard's hits in earlier receipts and `progress.md`): in E8.2's text, set `Done` with CODEX-470 (D-49) |
| CODEX-473 | Open | the test guest drops the lease: not this repo's code; no card in run 3; a retrospective item (D-31) |
| CODEX-516 | Open | the luck pool has no points figure: not on an operator sample, not in the intake's items; not in run 11; the operator is asked to move it to the next package's intake (D-84) |
| CODEX-517 | Open | converted gates that ask for N of fewer than N terms (the count and its walk are on the card): not on an operator sample, not in the intake's items; not in run 11; the operator is asked to move it to the next package's intake (D-84) |

The new `depends on` links on plan cards (D-32): CODEX-448 on CODEX-474; CODEX-450 on CODEX-495 and CODEX-489;
CODEX-467 on CODEX-447 and on the cards of E9.1 to E9.7, E9.10 and E9.12; CODEX-468 on CODEX-474; CODEX-469 on all 13.

**Run 4 (lead rulings D-33 to D-41, 2026-12-28).** CODEX-499 is card E9.14, filed from E9.5's finding (D-35): `Task`,
subtask of CODEX-439, `Open`, on the board, `relates to` CODEX-475, `depends on` CODEX-489. New `depends on` links:
CODEX-489 on CODEX-495 (D-34); CODEX-475, CODEX-467 and CODEX-469 on CODEX-499. Removed: CODEX-467 on CODEX-487
(D-39; command `remove depends on CODEX-487`). Tag `needs-todd` is off CODEX-446, CODEX-497 and CODEX-489, each with
the lead's ruling as a comment; those three and CODEX-475 are `In Progress` (CODEX-495 already was). The descriptions
of CODEX-446, 467, 469, 475, 487, 489, 495 and 497 are rewritten to the rulings. Read back on 2026-12-28 by REST:
the states, tags and `depends on` links above; the board holds CODEX-499
(`GET /api/agiles/218-22?fields=sprints(issues(idReadable))`). The query
`tag: needs-todd subtask of: CODEX-439 #Unresolved` now returns CODEX-480, CODEX-481, CODEX-482 and CODEX-487.

**Run 5 (operator rulings D-42 to D-45 of 2026-12-28, lead rulings D-46 to D-52 of 2026-12-29).** Done on 2026-12-29
with the MCP tools only (no REST login in this step).

- **Planned from the "Not planned" table:** CODEX-480, CODEX-481 and CODEX-482 are cards E9.17, E9.18 and E9.19 (D-50),
  after the operator ruled on each on 2026-12-28. Their tag `needs-todd` was already off when this step read them.
- **New found cards:** CODEX-498 (found by E7.2) is card E9.15 and CODEX-500 (found by E1.3) is card E9.16 (D-49); both
  went from `Submitted` to `Open`, and CODEX-498 from type `Bug` to `Task`. CODEX-501 (found by E1.3) has no card: it is
  in E8.2's text, `Open`, `relates to` CODEX-470, and is set `Done` with it.
- **Card text.** For the five new cards the description is still the finding as filed; the card (criterion, owned
  files, test first, waits, tier) is a comment on each, the same text as `epic-breakdown.md` §3. The descriptions of
  CODEX-487 (E9.7) and CODEX-491 (E9.4) are rewritten to the rulings. The descriptions of CODEX-446, 447, 467, 469, 470
  and 499 are not rewritten: each has the ruling as a comment, and `epic-breakdown.md` §3 holds the full card.
- **Tags and states.** Tag `needs-todd` removed from CODEX-491 and CODEX-499, each with the lead's ruling as a comment.
  CODEX-446 stays `In Progress`; every other card of run 5 is `Open`, except CODEX-475 (E9.5), which is still
  `In Progress` from run 4 with no live agent: the lead's reconcile sets it back (`workflow-instruction.md` §2.4).
- **Comments:** 7-3055 (CODEX-446), 7-3056 (CODEX-499), 7-3057 (CODEX-447), 7-3058 (CODEX-492), 7-3059 (CODEX-487),
  7-3060 (CODEX-491), 7-3061 (CODEX-498), 7-3062 (CODEX-500), 7-3063 (CODEX-480), 7-3064 (CODEX-481), 7-3065
  (CODEX-482), 7-3066 (CODEX-501), 7-3067 (CODEX-467), 7-3068 (CODEX-469), 7-3069 (CODEX-470), 7-3070 (CODEX-471).
- **New `depends on` links** (`link_issues`): CODEX-447 on CODEX-499; CODEX-487 on CODEX-481; CODEX-491 on CODEX-487;
  CODEX-480 on CODEX-481; CODEX-482 on CODEX-494 and CODEX-480; CODEX-500 on CODEX-446 and CODEX-498; CODEX-467 on
  CODEX-446, CODEX-498, CODEX-500 and CODEX-482; CODEX-469 on CODEX-446, CODEX-467, CODEX-498, CODEX-500, CODEX-480,
  CODEX-481 and CODEX-482. New `relates to`: CODEX-501 to CODEX-470; CODEX-498 to CODEX-463. No link was removed.
- **Read back on 2026-12-29:** the link tool's own answer after the last link of each card gave 20 `depends on` for
  CODEX-467 and 31 for CODEX-469, equal to the plan
  (`python3 -c "import json;d=json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'));c={x['id']:x for e in d['epics'] for x in e['cards']};print(len(c['E7.6']['depends_on']), len(c['E8.1']['depends_on']))"`
  prints `20 31`). `search_issues` `tag: needs-todd subtask of: CODEX-439 #Unresolved` returns nothing.
- **Not read back: the board.** The MCP tools have no board call (§5), and the query `Board {Codex STC-51}: STC-51`
  did not list cards known to be on the board, so it is not a check. The run-4 log says the checkers added CODEX-498,
  CODEX-500 and CODEX-501 to the board; whether CODEX-480, CODEX-481 and CODEX-482 are on it was not confirmed. The
  lead's reconcile, step 3, checks it by REST.
- **E8.1's scan** (`subtask of: CODEX-439 State: -Done, -Verified`) may return, beside the closure cards, only
  CODEX-501 and CODEX-473 (D-51).

**Run 6 (lead rulings D-54 to D-59, 2026-12-29).** The lead's reconcile and planning step after run 5
(wf_ebe3a0b6-c54), done by REST and the MCP tools.

- **Reconcile.** The Epic has 67 subtasks, 52 `Done` and 15 not, read after CODEX-505 and CODEX-506 were filed
  (`curl -s -H "Authorization: Bearer $YT" "https://trantor.youtrack.cloud/api/issues?query=subtask%20of:%20CODEX-439%20State:%20Done&fields=idReadable&\$top=200" | python3 -c 'import json,sys;print(len(json.load(sys.stdin)))'`
  prints 52, and 15 with `State:%20-Done`; the key is in the shell variable only). Every card whose run-5 receipt is
  `complete` is `Done`: CODEX-446, 447, 475, 480, 481, 487, 488, 491, 492, 498, 499 and 500. CODEX-493 (merged into
  E9.10) was `In Progress` with no live agent; it is `Open` again (comment 7-3130, D-58).
- **Found cards placed.** CODEX-502, CODEX-503 and CODEX-504 went from `Submitted` to `Open` and are cards E9.20, E9.21
  and E9.22. Two findings the run saw and did not file were filed by the lead, `Task`, subtask of CODEX-439, `Open`:
  CODEX-505 (the printed sheet shows a GM award's saved id; held by E9.22, set `Done` with CODEX-504) and CODEX-506
  (the Skills panel's ranks; card E9.23). Both were added to the board
  (`POST /api/agiles/218-22/sprints/233-18/issues`).
- **Card text.** The description of each of CODEX-502 to CODEX-506 is now the card from `epic-breakdown.md` §3, with
  the finding as filed below a line. The descriptions the run-5 step left stale are rewritten from §3: CODEX-446,
  CODEX-447, CODEX-467, CODEX-469, CODEX-470, CODEX-499 and CODEX-482 (the last two keep the finding below a line).
- **Links.** New `depends on`: CODEX-503 on CODEX-502 and CODEX-504; CODEX-467 and CODEX-469 each on CODEX-502,
  CODEX-503, CODEX-504 and CODEX-506. New `relates to`: CODEX-503 and CODEX-504 to CODEX-500; CODEX-505 to CODEX-475
  and CODEX-504; CODEX-506 to CODEX-488. No link was removed.
- **Comments:** 7-3125 (CODEX-502), 7-3126 (CODEX-503), 7-3127 (CODEX-504), 7-3128 (CODEX-505), 7-3129 (CODEX-506),
  7-3130 (CODEX-493), 7-3131 (CODEX-467), 7-3132 (CODEX-469), 7-3133 (CODEX-482).
- **Read back by REST on 2026-12-29.** The board (`GET /api/agiles/218-22?fields=sprints(id,issues(idReadable))`)
  holds 68 issues in sprint `233-18`: the Epic and its 67 subtasks. CODEX-480, 481, 482, 498, 500, 501, 502, 503, 504,
  505 and 506 are all on it. Its columns are `Open`, `In Progress`, `Done` and `Verified`
  (`GET /api/agiles/218-22?fields=columnSettings(columns(fieldValues(name)))`), so a `Submitted` card shows in no
  column: none of the eleven is `Submitted` now (480, 481, 498, 500 `Done`; the other seven `Open`). `depends on`
  links read back: 24 on CODEX-467 and 35 on CODEX-469, equal to the plan
  (`python3 -c "import json;d=json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'));c={x['id']:x for e in d['epics'] for x in e['cards']};print(len(c['E7.6']['depends_on']), len(c['E8.1']['depends_on']))"`
  prints `24 35`), and 2 on CODEX-503.
- **Waiting for the operator:** `tag: needs-todd subtask of: CODEX-439 #Unresolved` returns CODEX-494 only (Q-17).

**Run 7 (operator rulings D-60 and D-61, lead rulings D-62 to D-66, all of 2026-12-29).** The lead's reconcile and
planning step after run 6 (wf_a7acbfc9-514), done by REST and the MCP tools.

- **Reconcile.** Read by State, the Epic's subtasks are `Done` 57 and `Open` 11, with none `In Progress`:
  `curl -s -H "Authorization: Bearer $YT" "https://trantor.youtrack.cloud/api/issues?query=subtask%20of:%20CODEX-439&fields=idReadable,customFields(name,value(name))&\$top=200" | python3 -c 'import json,sys,collections;print(collections.Counter(c["value"]["name"] for i in json.load(sys.stdin) for c in i["customFields"] if c["name"]=="State"))'`
  prints `Counter({'Done': 57, 'Open': 11})` (the key is in the shell variable only). The five cards of run 6 are
  `Done`: CODEX-502, CODEX-503, CODEX-504, CODEX-505 (with CODEX-504) and CODEX-506. The `Open` ones: CODEX-467 to
  CODEX-471, CODEX-473, CODEX-482, CODEX-493, CODEX-494, CODEX-501 and CODEX-507.
- **Found card placed.** CODEX-507 (found by E9.21) is card E9.24 (D-62). It went from `Submitted` to `Open`; it was
  already on the board and `relates to` CODEX-503.
- **Card text.** The descriptions of CODEX-494 (E9.10), CODEX-482 (E9.19), CODEX-507 (E9.24), CODEX-467 (E7.6) and
  CODEX-469 (E8.1) are rewritten from `epic-breakdown.md` §3; the first three keep the finding as filed below a line.
  The summary of CODEX-482 stays the finding as filed, though the card's title in the repo changed with D-61.
- **Tags.** The tag `needs-todd` was already off CODEX-494 when this step read it. No card carries it.
- **Links.** New `depends on`: CODEX-467 and CODEX-469 each on CODEX-507. No link was removed. The link tool's answer
  gave 25 `depends on` for CODEX-467 and 36 for CODEX-469, equal to the plan
  (`python3 -c "import json;d=json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'));c={x['id']:x for e in d['epics'] for x in e['cards']};print(len(c['E7.6']['depends_on']), len(c['E8.1']['depends_on']))"`
  prints `25 36`).
- **Comments:** 7-3169 (CODEX-494), 7-3170 (CODEX-482), 7-3171 (CODEX-507), 7-3172 (CODEX-467), 7-3173 (CODEX-469),
  7-3174 (CODEX-470), 7-3175 (CODEX-471).
- **Read back by REST on 2026-12-29, after the changes.** The board
  (`GET /api/agiles/218-22?fields=sprints(id,issues(idReadable,customFields(name,value(name))))`) holds 69 issues in
  sprint `233-18`: the Epic and every subtask of the query above, with none missing. By State the board reads `Done`
  57 and `Open` 12 (the `Open` cards above and the Epic). Both are columns of the board, so every card is in a column.
- **Seen and left:** the Epic CODEX-439 reads `Open`, though §6 says it goes to `In Progress` with the first card. Its
  state at closure is E8.3's.
- **Waiting for the operator:** nothing. `tag: needs-todd subtask of: CODEX-439 #Unresolved` returns no card.

**Run 8 (lead rulings D-67 to D-70, all of 2026-12-29).** The lead's reconcile and planning step after run 7
(wf_0c5b585d-d43), done by REST and the MCP tools.

- **Reconcile.** Read by State before the changes, the Epic's subtasks were `Done` 62, `Open` 6 and `Submitted` 1
  (CODEX-508), with none `In Progress` (the command of "Run 7" above; the key is in the shell variable only). The
  cards of run 7 are `Done`: CODEX-494 with CODEX-484 and CODEX-493, CODEX-482, CODEX-507 and CODEX-467. CODEX-468
  (E7.7) is `Open`: its receipt is partial.
- **Found cards placed.** CODEX-508 (found by E7.7) is card E7.8 (D-67); it went from `Submitted` to `Open`. The lead
  filed three cards for the desktop gate's lines that no card owned, `Task`, subtask of CODEX-439, `Open`, summary
  "Found in E9.10": CODEX-509 (the ability rows), CODEX-510 (the known spells' times rows) and CODEX-511 (the old list
  rows). The three are card E9.25 (D-68): CODEX-509 holds the card, and CODEX-510 and CODEX-511 are set `Done` with
  it. All three were added to the board (`POST /api/agiles/218-22/sprints/233-18/issues`).
- **Card text.** The descriptions of CODEX-508 and CODEX-509 are the card from `epic-breakdown.md` §3, with the
  finding as filed below a line. The descriptions of CODEX-468, CODEX-469 and CODEX-470 are not rewritten: each has
  the ruling as a comment, and `epic-breakdown.md` §3 holds the full card.
- **Links.** New `depends on`: CODEX-468 and CODEX-469 each on CODEX-508 and CODEX-509. New `relates to`: CODEX-509,
  CODEX-510 and CODEX-511 to CODEX-494; CODEX-510 and CODEX-511 to CODEX-509. No link was removed. Read back
  (`GET /api/issues/<id>/links?fields=direction,linkType(name),issues(idReadable)`, counting `Depend` links of
  direction `INWARD`): 9 on CODEX-468 and 38 on CODEX-469, equal to the plan
  (`python3 -c "import json;d=json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'));c={x['id']:x for e in d['epics'] for x in e['cards']};print(len(c['E7.7']['depends_on']), len(c['E8.1']['depends_on']))"`
  prints `9 38`).
- **Comments:** 7-3195 (CODEX-508), 7-3196 (CODEX-509), 7-3197 (CODEX-510), 7-3198 (CODEX-511), 7-3199 (CODEX-468),
  7-3200 (CODEX-469), 7-3201 (CODEX-470).
- **Read back by REST on 2026-12-29, after the changes.** By State the Epic's subtasks read `Done` 62 and `Open` 10
  (72 in all), with none `In Progress` or `Submitted`; the `Open` ones are CODEX-468 to CODEX-471, CODEX-473,
  CODEX-501 and CODEX-508 to CODEX-511. The board
  (`GET /api/agiles/218-22?fields=sprints(id,issues(idReadable,customFields(name,value(name))))`) holds 73 issues in
  sprint `233-18`: the Epic and the 72, with none missing; by State `Done` 62 and `Open` 11.
- **Waiting for the operator:** nothing. `tag: needs-todd subtask of: CODEX-439 #Unresolved` returns no card.

**Run 9 (lead rulings D-71 to D-75, all of 2026-12-30).** The lead's reconcile and planning step after run 8
(wf_b0df64ea-d80), done by REST and the MCP tools.

- **Reconcile.** Read by State before the changes, the Epic's subtasks were `Done` 63 and `Open` 9 (72 in all), with
  none `In Progress` (the command of "Run 7" above; the key is in the shell variable only). CODEX-508 (E7.8) is
  `Done`. CODEX-509 (E9.25) is `Open` with the tag `needs-todd`: its receipt is blocked-escalated.
- **Found card filed and placed.** The lead filed CODEX-512, `Task`, subtask of CODEX-439, summary "Found in E7.7":
  the first Gear visit of a load, which the guard does not judge. It is card E7.9 (D-73). It was set `Open` and added
  to the board (`POST /api/agiles/218-22/sprints/233-18/issues`).
- **Card text.** The description of CODEX-512 is the card from `epic-breakdown.md` §3, with the finding as filed
  below a line. The description of CODEX-509 is the card from `epic-breakdown.md` §3 again (the text of D-71, D-72
  and D-75), with its finding as filed kept below the line. The descriptions of CODEX-468, CODEX-469 and CODEX-470
  are not rewritten: each has the ruling as a comment, and `epic-breakdown.md` §3 holds the full card.
- **Tags.** `needs-todd` stays on CODEX-509, for Q-19 only (D-72). Q-18 is closed by D-71.
- **Links.** New `depends on`: CODEX-468 and CODEX-469 each on CODEX-512. New `relates to`: CODEX-512 to CODEX-468.
  No link was removed. Read back (`GET /api/issues/<id>/links?fields=direction,linkType(name),issues(idReadable)`,
  counting `Depend` links of direction `INWARD`): 10 on CODEX-468 and 39 on CODEX-469, equal to the plan
  (`python3 -c "import json;d=json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'));c={x['id']:x for e in d['epics'] for x in e['cards']};print(len(c['E7.7']['depends_on']), len(c['E8.1']['depends_on']))"`
  prints `10 39`).
- **Comments:** 7-3213 (CODEX-509), 7-3214 (CODEX-512), 7-3215 (CODEX-468), 7-3216 (CODEX-469), 7-3217 (CODEX-470),
  7-3218 (CODEX-508, the ruling D-74).
- **Read back by REST on 2026-12-30, after the changes.** By State the Epic's subtasks read `Done` 63 and `Open` 10
  (73 in all), with none `In Progress` or `Submitted`; the `Open` ones are CODEX-468 to CODEX-471, CODEX-473,
  CODEX-501 and CODEX-509 to CODEX-512. The board
  (`GET /api/agiles/218-22?fields=sprints(id,issues(idReadable,customFields(name,value(name))))`) holds 74 issues in
  sprint `233-18`: the Epic and the 73, with none missing; by State `Done` 63 and `Open` 11.
- **Waiting for the operator:** CODEX-509, for Q-19. `tag: needs-todd subtask of: CODEX-439 #Unresolved` returns
  CODEX-509 only.

**Run 10 (operator ruling D-76 and lead rulings D-77 to D-81, all of 2026-12-30).** The lead's reconcile and planning
step after run 9 (wf_5b97ee44-105), done by REST and the MCP tools.

- **Reconcile.** Read by State before the changes, the Epic's subtasks were `Done` 64, `Open` 9 and `Submitted` 1
  (74 in all), with none `In Progress` (the command of "Run 7" above; the key is in the shell variable only).
  CODEX-512 (E7.9) is `Done`. CODEX-509 (E9.25) was `Open` with the tag `needs-todd`. CODEX-513 was `Submitted`.
- **Found cards filed and placed.** The lead filed CODEX-514 (summary "Found in E9.25": the combined grit, panache
  and luck pool line; card E9.26, D-77) and CODEX-515 (summary "Found in E7.9": the move's dropped error and the
  missing Close button; card E7.11, D-79). Each is a `Task`, subtask of CODEX-439, set `Open` and added to the board
  (`POST /api/agiles/218-22/sprints/233-18/issues`). CODEX-513, filed by E7.9's card agent, is card E7.10 (D-78): it
  was set `Open`; it was on the board already.
- **Card text.** The descriptions of CODEX-513, CODEX-514 and CODEX-515 are their cards from `epic-breakdown.md` §3,
  with the finding as filed below a line. The description of CODEX-509 is its card again (the text of D-76, D-77 and
  D-81), with its finding as filed kept below the line. The descriptions of CODEX-468, CODEX-469 and CODEX-470 are
  not rewritten: each has the ruling as a comment, and `epic-breakdown.md` §3 holds the full card.
- **Tags.** `needs-todd` is off CODEX-509: Q-19 is closed by the operator (D-76).
- **Links.** New `depends on`: CODEX-509 on CODEX-514; CODEX-513 on CODEX-515; CODEX-468 and CODEX-469 each on
  CODEX-513, CODEX-514 and CODEX-515. New `relates to`: CODEX-514 to CODEX-509; CODEX-513 and CODEX-515 to CODEX-512.
  No link was removed. Read back (`GET /api/issues/<id>/links?fields=direction,linkType(name),issues(idReadable)`,
  counting `Depend` links of direction `INWARD`): 13 on CODEX-468, 42 on CODEX-469, 1 on CODEX-509 and 1 on
  CODEX-513, equal to the plan
  (`python3 -c "import json;d=json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'));c={x['id']:x for e in d['epics'] for x in e['cards']};print(len(c['E7.7']['depends_on']), len(c['E8.1']['depends_on']), len(c['E9.25']['depends_on']), len(c['E7.10']['depends_on']))"`
  prints `13 42 1 1`).
- **Comments:** 7-3228 (CODEX-509), 7-3229 (CODEX-514), 7-3230 (CODEX-513), 7-3231 (CODEX-515), 7-3232 (CODEX-512,
  the ruling D-80), 7-3233 (CODEX-468), 7-3234 (CODEX-469), 7-3235 (CODEX-470).
- **Read back by REST on 2026-12-30, after the changes.** By State the Epic's subtasks read `Done` 64 and `Open` 12
  (76 in all), with none `In Progress` or `Submitted`; the `Open` ones are CODEX-468 to CODEX-471, CODEX-473,
  CODEX-501, CODEX-509 to CODEX-511 and CODEX-513 to CODEX-515. The board
  (`GET /api/agiles/218-22?fields=sprints(id,issues(idReadable,customFields(name,value(name))))`) holds 77 issues in
  sprint `233-18`: the Epic and the 76, with none missing; by State `Done` 64 and `Open` 13.
- **Waiting for the operator:** nothing. `tag: needs-todd subtask of: CODEX-439 #Unresolved` returns no card.

**Run 11 (lead rulings D-82 to D-85, all of 2026-12-30).** The lead's reconcile and planning step after run 10
(wf_b63cd81d-028), done by REST and the MCP tools.

- **Reconcile.** Read by State before the changes, the Epic's subtasks were `Done` 66, `Open` 10 and `Submitted` 4
  (80 in all), with none `In Progress` (the command of "Run 7" above, with `tags(name)` added to its fields; the key
  is in the shell variable only). CODEX-513 (E7.10) and CODEX-515 (E7.11) are `Done`. CODEX-514 (E9.26) was `Open`
  with the tag `needs-todd`. CODEX-516 to CODEX-519, filed by E9.26's card agent, were `Submitted`; all four were on
  the board already (E9.26's checker added them).
- **States.** CODEX-516, CODEX-517, CODEX-518 and CODEX-519 were set `Open`, the board column.
- **Found cards placed.** CODEX-518 is card E9.27 (D-83). CODEX-519 is merged into E9.26 (D-82): it stays `Open`,
  says so in a comment, `relates to` CODEX-514, and is set `Done` with it. CODEX-516 and CODEX-517 are not planned
  (D-84): each stays `Open`, under the Epic, with no tag and a comment that says the operator is asked to move it to
  the next package's intake.
- **Card text.** The descriptions of CODEX-514 and CODEX-509 are their cards again from `epic-breakdown.md` §3 (the
  text of D-82 and D-85), each with its finding as filed kept below the line. The description of CODEX-518 is card
  E9.27, with the finding as filed below a line. The descriptions of CODEX-468, CODEX-469 and CODEX-470 are not
  rewritten: each has the ruling as a comment, and `epic-breakdown.md` §3 holds the full card.
- **Tags.** `needs-todd` is off CODEX-514: Q-20 is closed by the lead (D-82).
- **Links.** New `depends on`: CODEX-518 on CODEX-514; CODEX-509, CODEX-468 and CODEX-469 each on CODEX-518. No link
  was removed. Read back (`GET /api/issues/<id>/links?fields=direction,linkType(name),issues(idReadable)`, counting
  `Depend` links of direction `INWARD`): 14 on CODEX-468, 43 on CODEX-469, 2 on CODEX-509 and 1 on CODEX-518, equal
  to the plan
  (`python3 -c "import json;d=json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'));c={x['id']:x for e in d['epics'] for x in e['cards']};print(len(c['E7.7']['depends_on']), len(c['E8.1']['depends_on']), len(c['E9.25']['depends_on']), len(c['E9.27']['depends_on']))"`
  prints `14 43 2 1`).
- **Comments:** 7-3253 (CODEX-514), 7-3254 (CODEX-519), 7-3255 (CODEX-518), 7-3256 (CODEX-516), 7-3257 (CODEX-517),
  7-3258 (CODEX-509), 7-3259 (CODEX-468), 7-3260 (CODEX-469), 7-3261 (CODEX-470).
- **Read back by REST on 2026-12-30, after the changes.** By State the Epic's subtasks read `Done` 66 and `Open` 14
  (80 in all), with none `In Progress` or `Submitted`; the `Open` ones are CODEX-468 to CODEX-471, CODEX-473,
  CODEX-501, CODEX-509 to CODEX-511, CODEX-514 and CODEX-516 to CODEX-519. The board
  (`GET /api/agiles/218-22?fields=sprints(id,issues(idReadable,customFields(name,value(name))))`) holds 81 issues in
  sprint `233-18`: the Epic and the 80, with none missing; by State `Done` 66 and `Open` 15.
- **Waiting for the operator:** no card carries the tag. `tag: needs-todd subtask of: CODEX-439 #Unresolved` returns
  no card. One request is with the operator, outside the tag: to move CODEX-516 and CODEX-517 to the next package's
  intake (D-84).
