---
title: STC-52 — YouTrack plan
artifact_type: board-map
bundle_id: STC-52
date: 2027-01-02
---

# STC-52 — YouTrack plan

**The cards were made on 2027-01-02 UTC (2027-01-01 local).** Epic: **CODEX-526**. Work cards: CODEX-527 to
CODEX-552, in the column "YouTrack" of section 2. **The board is not made yet** (the MCP tools cannot make one;
sections 5 and 9). Sections 1 and 3 are the plan as written at package build; sections 4 and 9 record what was done.
Card status lives only in YouTrack (`https://trantor.youtrack.cloud`, project `CODEX`); the repo keeps the proof.

## 1. What the cards step makes (the plan)

| What | Value |
|---|---|
| Epic | type `Epic`, summary `STC-52: Pathfinder fixes and system parts`, state `Open`; `In Progress` with the first card; `Done` at closure |
| Work cards | one `Task` per card of `epic-breakdown.md`, section 4; summary `STC-52 <card id>: <title>`; each a subtask of the Epic; state `Open` |
| Board | `Codex STC-52`, columns `Open`, `In Progress`, `Done`, `Verified`, swimlanes off; it holds the Epic and the work cards. See the trap in section 5: a board of this name already exists |
| `depends on` links | one per wait of section 2 |
| `relates to` links | one per entry of the last column of section 2 |
| Tag `STC-53-intake` | new; shared with user `todd` (read and tag) |
| Questions O-1 to O-15 | one comment per question on each of its cards, and the tag `needs-todd` on the card (section 3.3) |

Counts the cards step must see, each from the card plan: 26 work cards in 7 epics (`python3 -c "import json;d=json.load(open('docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/card-plan.json'));print(len(d['epics']), d['card_count']['all'])"` prints `7 26`); 46
`depends on` links and 12 `relates to` links to intake cards
(`python3 -c "import json,re;d=json.load(open('docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/card-plan.json'));cs=[c for e in d['epics'] for c in e['cards']];print(sum(len(c['depends_on']) for c in cs), sum(1 for c in cs for s in c['serves'] if re.match(r'CODEX-[0-9]+$',s)))"`
prints `46 12`).

The text of each card is its block of `epic-breakdown.md`, section 4, whole: "Serves", "Waits for", "Done when",
"Owned files", "Tests", "Must not touch", "Notes". The card also names `workflow-instruction.md` as the procedure.
No card text holds the name of the druid sample's character, a key, or a brand name of another publisher.

## 2. Work cards

"Waits for" becomes `depends on` links. "Relates to" becomes `relates to` links. The column "YouTrack" is filled by
the cards step; the same ids then go into `epic-breakdown.md` and the snapshot of `README.md`.

| Card | Title | YouTrack | Waits for | Serves | Relates to |
|---|---|---|---|---|---|
| E1.1 | Race roster: a creature held back by rule is not a fault line (P1) | CODEX-527 | none | P1 | none |
| E1.2 | Create Character opens the new character's sheet (P2, Pathfinder) | CODEX-528 | E1.1 | P2 | none |
| E2.1 | The class record states "knows its whole list", and the app serves it | CODEX-529 | none | P3, P4, P5, ruling 13 | none |
| E2.2 | Creation: a clear message for a caster that prepares from its whole list (P3) | CODEX-530 | E1.2, E2.1 | P3, ruling 13 | none |
| E2.3 | Spells tab: every known spell of a whole-list caster, with its description (P5) | CODEX-531 | E1.2, E2.1 | P5, ruling 13 | none |
| E2.4 | Print: each known spell on its own line with its boxes (P4) | CODEX-532 | E2.1 | P4, ruling 13 | none |
| E3.1 | Converter: a count over fewer items than it asks for becomes a rule a player can meet, or a limit that works (CODEX-517) | CODEX-533 | E2.1 | CODEX-517 | CODEX-517 |
| E3.2 | A sleuth's luck points print, and count in the combined pool (CODEX-516) | CODEX-534 | E3.1 | CODEX-516 | CODEX-516 |
| E3.3 | Every chooser feat names a real target and can be taken at creation (intake row 5.10) | CODEX-535 | E1.2 | intake row 5.10 | none |
| E3.4 | A weapon feat that follows another feat lists the weapons that feat holds (intake row 5.10) | CODEX-536 | E3.3 | intake row 5.10 | none |
| E3.5 | A gnome's chosen Knowledge skill gets its +2, and the import reads the line (intake row 5.8) | CODEX-537 | none | intake row 5.8 | none |
| E4.1 | A launched app belongs to one agent, and the launch limit does not count the build (CODEX-521, cold build, CODEX-389) | CODEX-538 | none | CODEX-521, cold-build launch limit, CODEX-389 | CODEX-521, CODEX-389 |
| E4.2 | The ruled-rows tool and the ledgers agree, and a test keeps them so (CODEX-525) | CODEX-539 | none | CODEX-525 | CODEX-525 |
| E4.3 | The PR check runs every Python script test, and the Starfinder tree's freshness (CODEX-178, intake rows 5.13 and 5.15) | CODEX-540 | E4.2, E3.1 | CODEX-178, intake row 5.13, intake row 5.15 | CODEX-178 |
| E5.1 | The owner map: every tracked file has a part | CODEX-541 | none | ruling 1, ruling 4 | none |
| E5.2 | The write-scope check stops a session that writes outside its part | CODEX-542 | E5.1 | ruling 1, ruling 4 | none |
| E5.3 | The split plan, and the parts page a fresh session starts from | CODEX-543 | E5.1 | ruling 1, ruling 4, intake row 5.15, intake row 5.9 | none |
| E5.4 | A fresh cloud session starts from the parts page and passes the scope check, once | CODEX-544 | E4.1, E5.2, E5.3 | ruling 4 | none |
| E6.1 | Count what the pack language cannot say, on three samples, in both directions | CODEX-545 | none | ruling 7 | none |
| E6.2 | The decision page for the one rule-data language | CODEX-546 | E6.1 | ruling 7 | none |
| E6.3 | One design for pack sameness levels 2 and 3 and the engine split | CODEX-547 | E6.2, E5.3 | ruling 6, intake rows 5.1 to 5.4, intake row 5.9, STC-46 items L-1 to L-4 | none |
| E6.4 | The run record: a player part a program can read, checked in both gates (ruling 10) | CODEX-548 | none | ruling 10 | none |
| E6.5 | The template and skill changes, prepared as a diff for the operator | CODEX-549 | E6.4, E5.2 | ruling 10, intake row 5.15, intake item 8 | none |
| E7.1 | Closure: screen-test rows for every changed screen, run once | CODEX-550 | E1.1, E1.2, E2.2, E2.3, E2.4, E3.1, E3.2, E3.3, E3.4, E3.5, E4.1 | P1, P2, P3, P5, intake row 5.10 | none |
| E7.2 | Closure: the docs, the release notes and the version say what the code now does | CODEX-551 | E4.2, E4.3, E5.1, E5.2, E5.3, E5.4, E6.1, E6.2, E6.3, E6.4, E6.5, E7.1 | ruling 10, intake item 8 | none |
| E7.3 | Closure: board, branch sweep, pull request into develop, build watch | CODEX-552 | E7.2 | CODEX-516, CODEX-517, CODEX-521, CODEX-525, CODEX-178, CODEX-436 | CODEX-516, CODEX-517, CODEX-521, CODEX-525, CODEX-178, CODEX-436 |

## 3. Cards that exist already

### 3.1 The intake cards (tag `STC-52-intake`)

Read at package build with the search `project: CODEX tag: STC-52-intake`: it returned 6 cards (a YouTrack search,
not a shell command; read on 2027-01-02). The cards step reads the tag again first: the operator moves a card
between packages by changing the tag.

| Card | Type and state at package build | Served by | What the cards step does |
|---|---|---|---|
| CODEX-516 | Task, Open, still a subtask of the STC-51 Epic CODEX-439 | E3.2, E7.3 | `relates to` E3.2 and E7.3; comment that names them. It stays open until E7.3 names the alpha that holds the fix (`epic-breakdown.md`, E7.3); whether it leaves the STC-51 Epic is the lead's call, see section 5 |
| CODEX-517 | Task, Open, still a subtask of the STC-51 Epic CODEX-439 | E3.1, E7.3 | the same, with E3.1 |
| CODEX-521 | Task, `Submitted` (no board column shows that state) | E4.1, E7.3 | set `Open`; `relates to` E4.1 and E7.3; comment |
| CODEX-525 | Feature, Open | E4.2, E7.3 | `relates to` E4.2 and E7.3; comment |
| CODEX-473 | Task, Open | no card | nothing is made for it: it is a line of the retrospective (the operator's brief; `decisions.md` D-4). The cards step comments that on the card |
| CODEX-368 | Feature, Done | none | nothing |

The chassis rule is that an intake card is closed when its work cards are made. This package's plan keeps the four
served cards open until E7.3 comments the alpha on them (`epic-breakdown.md`, E7.3, "Serves"). The cards step
follows the plan and says so in its comment. That is a difference to the chassis, written here so that it is seen.

### 3.2 Other cards the plan names

| Card | Where it stands | Served by | What the cards step does |
|---|---|---|---|
| CODEX-178 | an older card for the script tests in the PR check | E4.3, E7.3 | `relates to` E4.3 and E7.3 |
| CODEX-389 | tag `STC-50-todo` | E4.1 | `relates to` E4.1 |
| CODEX-436 | tag `STC-50-todo` | E7.3 (closed with a measured figure, `decisions.md` D-26) | `relates to` E7.3 |
| CODEX-193 | Feature, `Submitted`, tag `next-package-intake`; intake row 5.11 | no card: it is in `later_package` | set `Open`; comment "not in STC-52; STC-53 intake list"; add the tag `STC-53-intake`; the old tag stays until the operator agrees |
| CODEX-101 | Feature, `Submitted`, tag `next-package-intake`; intake row 5.12 | no card: it is in `later_package` | the same |
| the other open `STC-50-todo` cards | 56, by `decisions.md` D-4 (58 less CODEX-389 and CODEX-436; a YouTrack count, not read again at this step) | none | nothing in this package; they are the STC-53 intake's first read |

The search `project: CODEX tag: next-package-intake` returned 4 cards on 2027-01-02: CODEX-150 and CODEX-135 are
`Done`; CODEX-193 and CODEX-101 are the two open ones.

### 3.3 The questions with a pick

Each question of `decisions.md`, "Open for the operator", is one comment on each of its cards: the context in 3
sentences, the options (3 at most), the pick. The card gets the tag `needs-todd`. The card is dispatched all the
same and works on the pick (`workflow-instruction.md`, section 2.5). The question text is copied from
`decisions.md`, not from this table.

| Question | Cards | Pick |
|---|---|---|
| O-1 | E2.3 | All text open, in folding sections per level |
| O-2 | E2.4 | Every spell, in the default section |
| O-3 | E2.4 | The spells per day of that level; one for level 0 |
| O-4 | E2.4 | It goes for casters who prepare, stays for casters with spells known |
| O-5 | E2.3, E2.4 | Next package |
| O-6 | E3.1, E3.2 | Extra Stamina follows the text; the sleuth feats stay as PCGen has them |
| O-7 | E3.5 | Follow the book |
| O-8 | E5.3 | Code parts by their own pull request, data parts through the join |
| O-9 | E5.3 | Yes |
| O-10 | E5.3 | Yes, one owner line |
| O-11 | E6.2, E6.3 | The operator, from the decision page |
| O-12 | E6.4 | STC-51 only |
| O-13 | E6.5 | Yes, after the operator has read it |
| O-14 | E7.3 | No, by default; the operator may change it |
| O-15 | E4.3 | Yes: a tool card that has not started moves with the planning; one that runs finishes |

## 4. Read-back (the cards step, and the lead at every resume)

1. `search_issues`, query `subtask of: <the Epic>`, with State and Type: 26 cards, all `Task`, all `Open` at go.
2. The board by REST (section 5): it holds the Epic and the 26 cards, every card's state is one of the board's
   columns, swimlanes are off.
3. Links: each card's `depends on` list equals its "Waits for" cell; the total is 46. The `relates to` total is 12.
4. `find_tags` for `STC-53-intake`: it exists and is shared with `todd`.
5. `python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/plan_check.py breakdown-check`
   still prints `ok` after the ids are written into `epic-breakdown.md`.

Results, 2027-01-02 UTC (all are YouTrack MCP reads, not shell commands):

1. `project: CODEX subtask of: CODEX-526`, two pages (offset 0 and 20): 20 + 6 = 26 cards, all `Task`, all `Open`.
   The card plan holds 26 (`python3 -c "import json;d=json.load(open('docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/card-plan.json'));print(sum(len(e['cards']) for e in d['epics']))"`).
2. Board: **not run.** No board was made.
3. Links: 46 `depends on` and 12 `relates to` link calls, none refused (counted from the calls; the same figures as
   the plan's command in section 1). Read back with `get_issue` on two cards only: CODEX-528 (`depends on` 1) and
   CODEX-552 (`relates to` 6, `depends on` 1). The other cards' links were not read back one by one.
4. Tag `STC-53-intake`: **not run** (section 9).
5. `plan_check.py breakdown-check`: prints `ok` after the ids were written.

## 5. Workarounds and traps

- **A board named `Codex STC-52` exists already.** It belongs to an earlier, closed package about the public
  website: its Epic is CODEX-367, and the search `has: {Board Codex STC-52}` returned 17 cards, all `Done`, on
  2027-01-02. The STC-51 handoff names it as agile `218-19`. It is not this package's board. The cards step reads
  the agile list by REST first. Pick: rename the old board to `Codex STC-52 website (closed)`, then make the new
  board under the name `Codex STC-52`, so that a search by board name has one answer. The rename touches another
  package's board, so the lead decides it before the cards step runs; the other way is a new board under another
  name, and then every file of this package that names the board changes with it.
- **The MCP tools cannot make a board.** Use REST: `POST /api/agiles` with the project and the State field (STC-51
  needed the State field id `173-2`; check it, do not trust it). A new board comes with a sprint named "First
  sprint": rename or use it. A card is put on the board with `POST /api/agiles/<board id>/sprints/<sprint id>/issues`
  and the card's database id, not its readable id.
- **Links are easiest through `POST /api/commands`:** `subtask of <Epic>`, `depends on <card>`, `relates to
  <card>`. On a `Depend` link the inward side reads "depends on" and the outward side "is required for": read one
  link back before making the others.
- **YouTrack's default state is `Submitted`.** No board column shows it. Set every new card `Open`, and read it
  back.
- **The key** comes from Vault (mount `hermes`, path `youtrack/cloud`) into a shell variable only. It is never
  printed, never written in a file, a receipt or a card.
- **CODEX-516 and CODEX-517 are subtasks of the closed STC-51 Epic.** A card can have one parent. They are intake
  cards here, not work cards, so the plan leaves the parent as it is and links them with `relates to`. If the
  operator wants the STC-51 Epic clean, the cards step moves them; it is the lead's call.
- Every step that works, fails or needs a workaround is a retro note:
  `RETRO_ACTOR=stc52-lead python3 scripts/retro.py note --tag youtrack ...`.

## 6. States

| State | Set by | When |
|---|---|---|
| `Open` | the cards step; the lead at a reset | at creation; when a card goes back (no live agent, or a ruling needed) |
| `In Progress` | the card agent | at its start (`workflow-instruction.md`, section 2.2, step 1) |
| `Done` | the card agent | the receipt says `complete` and the work is on `origin/tranche-52` |
| `Verified` | the operator | after his own read; no agent sets it |

A card that a checkpoint or the planning cut-off moves to STC-53 leaves the Epic and the board in the same step,
gets the tag `STC-53-intake`, and loses its `depends on` links to the cards that stay (`workflow-instruction.md`,
section 10). E4.3 stays `In Progress` with a `partial` receipt until E7.3 proves its last item; no agent is
dispatched for it in between. At closure the board shows only `Done` and `Verified`.

## 7. Found cards

Cards made during the run (`workflow-instruction.md`, section 2.6). One row each: the id, what, the card that found
it, under the Epic or tagged `STC-53-intake`.

| Card | What | Found by | Where |
|---|---|---|---|
| CODEX-567 | the spell surface census looks for the print's old sort, so its test is red | E4.3 | under the Epic; owner E4.3 |

## 8. Does not cover

- Nothing in YouTrack was written at this step. The states and types of section 3 are reads of 2027-01-02.
- The states of CODEX-178, CODEX-389 and CODEX-436 were not read at this step; the 58 and the 56 are the first
  author's counts.
- The board call and the link commands are the STC-51 record's; they were not tried for this package.
- The old board was read by a search, not by the REST agile list; its id is the STC-51 handoff's.

## 9. What the cards step did, and what is left (2027-01-02 UTC)

Done: search first (no card of this package existed; the older `STC-52 E*` cards CODEX-367 and following belong to
the website package); the Epic; 26 work cards; the links; CODEX-521 set `Open`, then closed with the others;
CODEX-516, CODEX-517, CODEX-521 and CODEX-525 closed (`Done`) with a comment that names their work cards. The tag
search was read again before: the same 6 cards. CODEX-473, CODEX-178, CODEX-389 and CODEX-436 were not changed
except for the links.

Differences to the plan above:

- **The four served intake cards are closed now**, as the chassis rule says, not kept open until E7.3 (section 3.1).
  E7.3 still comments the alpha on them.
- **Card descriptions hold the done-when in short form** and point at the block of `epic-breakdown.md`, which rules.

Left for the lead:

1. The board. Decide the name first (section 5). In YouTrack: Agile Boards, New board, project `CODEX`, columns by
   `State` with `Open`, `In Progress`, `Done`, `Verified`, swimlanes off; add CODEX-526 to CODEX-552 (27 cards) to its
   sprint (search `subtask of: CODEX-526` plus CODEX-526). Then run read-back line 2.
2. The tag `STC-53-intake`, shared with `todd`; then CODEX-193 and CODEX-101 (set `Open`, comment, tag).
3. The comments for O-1 to O-15 and the tag `needs-todd` (section 3.3).
4. The comment on CODEX-473 (section 3.1).
