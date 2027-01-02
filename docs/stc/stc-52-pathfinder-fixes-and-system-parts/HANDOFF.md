---
title: STC-52 — handoff
artifact_type: handoff
bundle_id: STC-52
read_first: true
date: 2027-01-02
---

# STC-52 — handoff

> **OPERATING METHOD.** You are the lead. You dispatch every card through a `Workflow` run: one agent per card, in
> its own worktree, with the model set by name on the call. You never edit shipping code. You write only this
> package's planning docs. Card status lives in YouTrack. A dispatched agent gets one turn. Dispatch first, report
> second.

## Owner

The lead session that built this package (2027-01-02 UTC). A fresh session that takes over is the lead from its
first line.

## Status

**Built, not started.** The 14 files of the package are written, less `release-notes.md`, which closure writes. The
YouTrack Epic, cards and board are **not made**. No card was dispatched. The clock is short: the first checkpoint is
Saturday 2027-01-02 11:00 UTC.

## Purpose

Fix what a Pathfinder first edition player sees (P1 to P5, CODEX-516, CODEX-517, intake rows 5.8 and 5.10), and
build the planning and tools for sessions that run alone. The operator's end is early Sunday 2027-01-03. If that is
at risk the fixes stay and all planning moves to STC-53 as one block (ruling 12).

## Start here

1. Read `AGENTS.md`, then this file, then `workflow-instruction.md` whole. Then `epic-breakdown.md`, sections 1 to
   3. Read a card's block, its decisions and its scout record only when you dispatch it.
2. Work in the `tranche-52` worktree. Run the preflight (`workflow-instruction.md`, section 1) and paste its output
   into `progress.md`, "Preflight".
3. `date -u`. Find the next checkpoint (`workflow-instruction.md`, section 10). If one has passed with an empty row
   in `progress.md`, "Checkpoints", run it before anything else.
4. If the column "YouTrack" of `youtrack.md`, section 2, still says "to be filled": run the cards step. Decide the
   old board first (`youtrack.md`, section 5). Then make the Epic, the 26 cards, the board, the links, the tag
   `STC-53-intake` and the question comments; run the read-back of section 4; write the ids into `youtrack.md`,
   `epic-breakdown.md` and `README.md`.
5. Dispatch the start list side by side: E1.1, E2.1, E3.5, E4.1, E4.2, E5.1, E6.1, E6.4. Each prompt starts with
   the dispatch prefix of `workflow-instruction.md`, section 2.2, word for word, then the card's block. Tell E1.1
   that `character_hub.rs` is its file now. Tell E3.5 that the file is not its own yet. No two cards of the start
   list are on each other's "Never at the same time as" line. If lanes are short, the first goal goes first.
6. After every result: the reconcile of `workflow-instruction.md`, section 2.4. Then dispatch again in the same
   turn.

## State

Each row was checked on 2027-01-02 UTC, between 04:17 and the package commit, with the command in the last column,
run in the `tranche-52` worktree. Check a row again before you rely on it.

| What | Where it stands | Checked by |
|---|---|---|
| Host clock | Saturday 2027-01-02, 04:17 UTC at the check; the operator's zone is 5 hours behind | `date -u`; `date +%z` printed `-0500` |
| Branch | `tranche-52` holds `origin/develop`; local and remote agree after the package commit | `git fetch origin && git status -sb`; `git merge-base --is-ancestor origin/develop origin/tranche-52; echo $?` printed `0` |
| Package commits | three author steps on top of the intake; the newest is this file's commit | `git log --oneline origin/develop..origin/tranche-52 -- docs/stc/stc-52-pathfinder-fixes-and-system-parts/` |
| Card branches | none | `git ls-remote --heads origin 'stc52/*' \| wc -l` printed `0` |
| Worktrees | no card worktree. `stc52-intake` is the intake's tree (branch `docs/stc52-intake`), not a card's; leave it | `git worktree list` |
| Pull request | none | `gh pr list --head tranche-52 --state all --json number,state` printed `[]` |
| Newest builds | stable `v0.51.212`, beta `v0.51.211`, alpha `v0.51.210`. The first row is not an alpha | `gh release list --limit 3` |
| Current release file | still names STC-51; E7.2 moves it | `cat docs/stc/current-release.json` |
| Card plan | consistent with the repo and with `epic-breakdown.md` | `plan_check.py check` and `breakdown-check` (full command in `artifacts/README.md`) both printed `ok` |
| Cards | 26 in 7 epics | `python3 -c "import json;d=json.load(open('docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/card-plan.json'));print(len(d['epics']), d['card_count']['all'])"` printed `7 26` |
| YouTrack Epic, cards, board | not made | `youtrack.md`, section 2: the column says "to be filled" |
| Old board `Codex STC-52` | exists; it is the closed website package's (Epic CODEX-367); 17 cards, all `Done` | YouTrack search `has: {Board Codex STC-52}` |
| Intake tag `STC-52-intake` | 6 cards: CODEX-516, CODEX-517, CODEX-525 and CODEX-473 `Open`; CODEX-521 `Submitted`; CODEX-368 `Done` | YouTrack search `project: CODEX tag: STC-52-intake` |
| Tag `STC-53-intake` | does not exist | YouTrack `find_tags` for `STC-5` listed four tags, none of them this one |
| Questions O-1 to O-15 | none answered; each has a pick | `decisions.md`, "Open for the operator"; `progress.md`, "Questions with a pick" |
| The operator's go | the request to build the package and then start a workflow | `progress.md`, "Operator replies" |
| Disk | 657 G free | `df -h --output=avail $HOME \| tail -1` |
| The druid sample | a `.pcg` file is in the samples folder outside the repo; its content was not read at this step | `ls -t "$HOME"/workspace/outbox/codex/samples/*.pcg \| head -1` |
| Tools | the door, the picker, the inventory tool, the merge tool, the retro tool, the name guard and the screen runner exist; Xvfb, xdotool and node are installed | `workflow-instruction.md`, section 1, lines 7 and 8 |
| Cargo limit | 3 | `grep -n 'MAX_CARGO=' scripts/run_tests.sh` |
| Test guests | the door's own guest list is empty; the guests are reached through the broker's wrapper, which exists. Whether a guest is free was not checked | `awk -F= '/^RUN_TESTS_GUESTS/{print ($2=="\"\"")?"empty":"set"}' ~/.config/codex/test-guests.env` printed `empty`; `ls ~/.local/bin/stc50-lease` |
| PCGen pin | not checked at this step; the second author's check exited 0 | `bash scripts/fetch-pcgen-oracle.sh --check; echo $?` |

## Operator rules (all binding; the source is the intake and `decisions.md`)

- The first goal never moves. The planning (E5, E6) moves only as one block: at a failed checkpoint, or at the
  planning cut-off when E7.1 is complete (ruling 12; `decisions.md` D-3). A tool card (E4) that has not started
  moves with it. That last part is the lead's widening of the ruling, not the operator's words: question O-15.
- No new game system is wired in. No private-deal book. The installer stays unsigned. No paid service.
- No day picker for spells: the app lists every known spell with its text; the print has boxes per spell
  (ruling 13).
- The druid sample stays outside the repo. Its character's name is never written. It is "the druid sample".
- No brand name of another publisher in anything written. The third built-in system is never spelled.
- Skills and templates outside the repo change only after the operator's yes (E6.5 prepares a diff).
- CODEX-473 is a retrospective item, not a card.
- Graph refresh at closure: no, by default; the operator may change it.
- The lead merges `tranche-52 -> develop` and watches the build. The operator gates `test` and `main`.
- No long local run that the PR check runs (`AGENTS.md` rule 10). The one long local run is E7.1's screen run.
- Every figure carries its command. Every `agent()` call names its model.

## Traps we already fell into

- **The old board.** `Codex STC-52` was used by the website package. Do not add cards to it by name before you have
  decided what to do with it (`youtrack.md`, section 5).
- **The first row of `gh release list` is a stable build now**, not an alpha. E7.3 takes the alpha made by this
  package's merge (`risks-and-open-questions.md`, Q-B).
- **The door does not reach a guest on this host.** Its guest list is empty since the broker took the guests. An
  earlier draft of `technical-requirements.md` said the door picks a guest by itself; that was fixed in the third
  author step. The fast lane is the broker's wrapper, and only for cargo runs that read no sample.
- **A leased machine has no samples.** A test that reads the druid sample can pass there as skipped. Such a run
  goes on the host.
- **`character_hub.rs` has one holder at a time.** No wait and no collision line stands between E3.5 and E1.1: E3.5
  starts beside E1.1 on its own files and takes the hub file only if its probe needs it, and only after E1.1 has
  landed. The lead gives the turn.
- **The closure chain waits for every card.** E7.1 waits for every fix card and E4.1. E7.2 waits for E7.1 and for
  every card of E4, E5 and E6 still in the plan. When E7.1 is complete, run the planning cut-off before E7.2. E4.3
  and (in one named case) E3.5 are `partial` by plan: do not dispatch them again for that remainder.
- **A new worktree has no `node_modules`.** A front-end test that fails before `npm ci` is not a red test (prefix
  step 7).
- **E2.1 sits in front of five cards** (E2.2, E2.3, E2.4, E3.1, E3.2) and needs a whole-tree data write. C0 exists
  for that: at 11:00 UTC, if it is not complete, switch it to the derived rule.
- **The converter lane is serial:** E2.1, then E3.1, then E3.2. Each writes the whole rule tree.
- **`spec.json` has one writer, E7.1.** E1.2 breaks the screen rows that click Create by design.
- **The tracked-file count moves with every commit** (`risks-and-open-questions.md`, Q-C). E5.1 proves its total
  with its own command, not with the figure in `decisions.md`.
- **The receipt's status line is read by a program.** `- **Status:** complete`, exactly, at
  `artifacts/epic_<n>/<card id>_cycle_receipt.md`. Another form makes a checkpoint count too low.
- **A scout's cause is a reading of code,** at commit `6e652fbbff3`. A card repeats the steps before it fixes.

## Open questions

- **For the operator:** O-1 to O-15 (`decisions.md`). None blocks a card. The lead puts them on the cards with the
  tag `needs-todd` at the cards step.
- **For the lead, before the cards step:** the old board (rename it, or another name for the new one);
  whether CODEX-516 and CODEX-517 leave the STC-51 Epic (`youtrack.md`, section 5).
- **For the lead, open from the other authors:** Q-A (what "early Sunday" is in UTC), Q-B and Q-C
  (`risks-and-open-questions.md`).
- **Not known:** whether 8 agents at one time hold on this host; whether a guest is free; how long any card takes.
  The checkpoint times rest on estimates.

## Does not cover

This file points to the other files and does not copy them. It was written before any card ran. Nothing in it is a
result of a build, a test or an app run.
