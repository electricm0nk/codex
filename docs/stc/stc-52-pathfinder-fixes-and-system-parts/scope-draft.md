---
title: STC-52 — scope draft
artifact_type: scope-draft
bundle_id: STC-52
date: 2027-01-01
---

# STC-52 — scope draft

## Intent

The single source of scope is `docs/stc/stc-52-intake.md`: its rulings 1 to 13, its problem rows P1 to P5, its item
rows and its cards table. The operator's words, from that file:

- The end: *"we finish STC-52 no later than early Sunday morning on Jan 3rd. At that point we will start STC-53 which
  I expect to be a longer run."*
- First: *"fix any lingering display, or usability issues that impact pathfinder 1st ed."*
- Second: *"really build planning information and or automation before we tackle the rest of the books. ... I want to
  get to a place where each game system can be worked on independently."*
- If time runs short (ruling 12): *"if it's starting to look like we can't get it done by Sunday, we keep the STC-51
  bugs and kick all the planning to the next sprint"*

So the package has two goals, in a fixed order.

1. **The first goal: what a Pathfinder first edition player sees.** The five problems of the operator's own test of
   the alpha (P1 to P5), the two cards the operator moved here (CODEX-516, CODEX-517), and the intake rows 5.8 and
   5.10.
2. **The second goal: planning and tools, so that each game system, and parts inside Pathfinder, can be worked on by
   sessions that run alone.** The owner map and the write-scope check (ruling 1), the plan for pack sameness levels 2
   and 3 and the engine split (ruling 6; built in STC-53), the count for the one rule-data language (ruling 7), the
   run record (ruling 10), CODEX-521, CODEX-525, CODEX-178, the launch limit of a cold build, and intake row 5.15.

"Pack sameness" is the operator's aim that a rule-pack character acts like every other character (STC-51 ruling 1).
"Part" is a named set of files that one session may write alone. "Whole-list caster" is a class that prepares its
spells from its whole class list, such as the druid.

The card set is `artifacts/cycle_0/card-plan.json`. The cards are listed in `epic-breakdown.md`. The choices are in
`decisions.md`. What goes to STC-53 is in `forward-scope-register.md`. The facts the cards start from are the seven
scout records `artifacts/cycle_0/scout-*.md`; their scripts are in `artifacts/cycle_0/scout-tools/`.

## Epics

The count per epic comes from
`python3 -c "import json;d=json.load(open('docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/card-plan.json'));[print(e['id'],len(e['cards'])) for e in d['epics']]"`.

| Epic | What | Cards | Goal | Intake parts |
|---|---|---|---|---|
| E1 | The new-character form: no withheld lines, and Create opens the sheet | 2 | first | P1, P2 |
| E2 | A whole-list caster: the fact, the message at creation, the Spells tab, the print | 4 | first | P3, P4, P5, ruling 13 |
| E3 | Pathfinder cards that waited: gates, the luck pool, chooser feats, the gnome's skill | 5 | first | CODEX-517, CODEX-516, rows 5.10 and 5.8 |
| E4 | Tools a session needs to run alone | 3 | second, tools | CODEX-521, the cold build, CODEX-525, CODEX-178, rows 5.13 and 5.15 |
| E5 | The owner map, the write-scope check and the split plan | 4 | second, planning | rulings 1 and 4, row 5.15 |
| E6 | The one rule-data language, the pack design and the run record | 5 | second, planning | rulings 6, 7 and 10, rows 5.1 to 5.4 and 5.9, item 8 |
| E7 | Closure | 3 | closure | |

26 cards in all: 11 of the first goal, 12 of the second, 3 closure cards
(`python3 -c "import json;print(json.load(open('docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/card-plan.json'))['card_count'])"`
prints the count by group: `fix-P` and `fix-other` are the first goal, `tools` and `planning` the second).

## Definition of Done

1. Every card of `epic-breakdown.md` is `Done` on the board `Codex STC-52`, with its receipt in `artifacts/`. The one
   exception is written down before the run starts: a card of the second goal that a checkpoint moves to STC-53
   under ruling 12 (item 9 below).
2. **P1.** A player who makes a new character sees no line about a creature that is held back by rule. A real fault
   of the race data still shows.
3. **P2.** The Create Character button opens the sheet of the new Pathfinder character. A refused create stays on
   the form. A second click cannot save a second copy.
4. **P3.** At creation, a class that prepares from its whole list says so plainly as soon as the class is chosen:
   it can prepare any spell on its list, and there is nothing to choose now.
5. **P5.** The Spells tab of such a character lists every known spell with its description. Nothing is marked for
   the day in the app.
6. **P4.** On the printed sheet each known spell is a line of its own with its own boxes.
7. **The waiting cards.** CODEX-517: no converted gate asks for more items than it lists. CODEX-516: a sleuth's luck
   points print and count in the combined pool. Row 5.10: every chooser feat names a real target and can be taken at
   creation. Row 5.8: a gnome's chosen Knowledge skill gets its +2.
8. **Tools.** Two screen-test agents never share an app, and the launch limit does not count the build (CODEX-521).
   The ruled-rows tool and the ledgers agree (CODEX-525). The PR check runs the Python script tests (CODEX-178).
9. **Planning.** The owner map and the write-scope check exist and stop a session that writes outside its part. The
   split plan, the parts page, the count for the one language, the pack design and the run record exist.
   **Ruling 12 applies to this item:** at a failed checkpoint of `epic-breakdown.md`, and at the planning cut-off
   (when E7.1 is complete), the lead moves every card of E5 and E6 that is not Done to STC-53 as one block. A moved
   card leaves the Epic and the board in the same step and gets the tag `STC-53-intake`. Items 2 to 7 never move
   this way. **For item 8 (the tool cards, E4) the lead widens the ruling:** a tool card that is not yet In Progress
   moves with the planning; one that runs finishes. Ruling 12 names the planning only, so this is question O-15
   (`decisions.md` D-3), and the lead works on the pick until the operator answers.
10. **Closure.** One local screen-test run on the final code is green for the changed rows (E7.1). The docs say what
    the code now does (E7.2). The pull request `tranche-52 -> develop` is merged with `scripts/merge_pr.sh` after its
    check is green. The build after the merge (`publish-tester-release.yml`) is green. Each intake card names the
    alpha that holds its fix (E7.3).

A card of items 2 to 7 that is not Done when the time is up is a blocker. The lead asks the operator (tag
`needs-todd`); it is not moved without that answer (`AGENTS.md`, "Blocker Discipline").

## Non-goals

- No new game system is wired into the app (ruling 1).
- No private-deal book, and none of the three books with a permission sentence (rulings 2 and 3).
- The Windows installer stays unsigned. No paid service (ruling 5).
- No screen code for pack sameness levels 2 and 3 or the engine split (ruling 6: the design only).
- No picker for the day in the app (ruling 13).
- CODEX-473 gets no card: it is a retrospective item (the operator's brief for the intake).
- No graph refresh, by default; the operator may change it (`decisions.md` D-37).
- No agent searches the screens for more problems (ruling 11). A bug found by reading goes on the STC-53 list.
- No release check before the pull request, and no local run of what the PR check runs (`AGENTS.md` rule 10).
- No change to the skills and templates outside the repo without the operator's yes. A card prepares the diff.

## Dispatch model

- The lead session runs the package. It dispatches each card to one agent and never edits shipping code itself.
- One card is one agent with its own git worktree (branch `stc52/<key>`, cut from the newest
  `origin/tranche-52`; `<key>` is the card id in lower case with `-` for `.`, as `workflow-instruction.md`,
  section 2.2, forms it) and its own build folder under `$HOME/cargo-target/`. At most 3 cargo runs at one time on the
  host. Every agent call sets its model by name; the tier per card is in `epic-breakdown.md`.
- Order: the parallel and serial map in `epic-breakdown.md`. The cards of the first goal go first. The cards of the
  second goal run beside them on files that do not collide.
- Test first in every code card. Each card starts its test step with
  `python3 scripts/affected_tests.py --base origin/tranche-52` and runs what it prints through
  `scripts/run_tests.sh`.
- A card lands on `tranche-52` by a merge, never by a rebase or a force push.
- The full run rules are in `workflow-instruction.md` and `technical-requirements.md`; `decisions.md` D-36 lists them.

## Time

At package build the host clock read Saturday 2027-01-02 03:46 UTC (`date -u`), which is Friday evening in the
operator's zone. The end is taken as Sunday 2027-01-03 about 11:00 UTC; that is the lead's reading of "early Sunday
morning", an estimate. That leaves about 30 hours of wall time, an estimate. The card sizes are estimates too: no
card of this package has been run. The checkpoints of `epic-breakdown.md` exist because of that.

**The longest chain, added up.** Sizes: small is about 2 hours, medium about 4 (estimates). The start is about
05:00 UTC on Saturday, after the cards step (an estimate).

| Step | Cards, in order | Hours | Ends about (UTC) |
|---|---|---|---|
| The form chain (the longest wait chain of the fixes) | E1.1, E1.2, E2.2, E3.3, E3.4 | 2 + 4 + 2 + 4 + 2 = 14 | Saturday 19:00 |
| The screen run | E7.1 | 4 | Saturday 23:00 |
| Docs, notes, version | E7.2 | 2 | Sunday 01:00: the pull request opens |
| Board, sweep, retrospective | E7.3, its own work | 2 | Sunday 03:00 |
| Three runs of the PR check (green; red on E4.3's scratch commit; green after the revert) | E7.3 | 3 x 0.81 = about 2.4 | Sunday 05:30 |
| The build after the merge | E7.3 | about 1.3 | Sunday 06:45 |

The sum is about 25.7 hours. It ends about Sunday 06:45 UTC, which leaves about 4 hours to 11:00 UTC. The sum uses
the estimates and counts no slot wait, no rework and no red check. The other chain, the converter lane (E2.1, E3.1,
E3.2: 4 + 4 + 4 = 12 hours), is shorter than the form chain. The two measured figures: the last green PR check of
`tranche-51` took 0.81 hours (`gh run list -w pr-tests.yml -L 6 --json headBranch,conclusion,createdAt,updatedAt`:
02:03:37 to 02:52:03 on 2026-12-31), and the build after that merge took 1.26 hours
(`gh run list -w publish-tester-release.yml -L 4 --json headBranch,conclusion,createdAt,updatedAt`: the `develop`
run from 02:53:00 to 04:08:31). One sample each; the scratch commit's red run can be shorter.

**The checkpoints against this sum.** C2 (23:00) has about 4 hours of slack after the form chain. A C2 that passes
exactly at 23:00 is followed by E7.1 and E7.2, about 6 hours, so the pull request then opens about 05:00; C3 is
therefore at 06:00, not 04:00. From a pull request that opens at 06:00, E7.3 still needs about 3.7 hours of check
runs and build plus its own work, which ends close to 11:00: at C3 there is no slack left.

## Does not cover

- No build, no test and no app run was made at package build. Every "done when" is a plan, not a result.
- The scouts read code and data; they opened no screen and made no print. Their "Does not cover" parts stand, in
  each `artifacts/cycle_0/scout-*.md`.
- The YouTrack cards of this package are not made by this file; `youtrack.md` holds that step.
- How long a card takes was not measured. The chain sum in "Time" rests on the size estimates.
