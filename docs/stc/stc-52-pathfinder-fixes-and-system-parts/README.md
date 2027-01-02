---
title: STC-52 — Pathfinder fixes and system parts
artifact_type: release-index
bundle_id: STC-52
slug: stc-52-pathfinder-fixes-and-system-parts
canonical_branch: tranche-52
board: Codex STC-52
target_version: 0.52.<build>
status: closure
date: 2027-01-02
---

# STC-52 — Pathfinder fixes and system parts

> **OPERATING METHOD.** The lead session dispatches every card through a `Workflow` run, one agent per card in its
> own worktree, with the model set on every call. The lead never edits shipping code. The cards live in YouTrack.
> The procedure is `workflow-instruction.md`; the *what* is `scope-draft.md`.

Two goals, in the operator's order (`docs/stc/stc-52-intake.md`). First: fix what a Pathfinder first edition player
sees (the problems P1 to P5 from the operator's own test, CODEX-516, CODEX-517, intake rows 5.8 and 5.10). Second:
the planning and the tools that let each game system, and parts inside Pathfinder, be worked on by sessions that run
alone. If Sunday is at risk, the fixes stay and all planning moves to STC-53 as one block (ruling 12).

Start at `HANDOFF.md`.

## 1. Snapshot

| Item | Value |
|---|---|
| Package | STC-52, `docs/stc/stc-52-pathfinder-fixes-and-system-parts/` |
| Scope | `docs/stc/stc-52-intake.md`: rulings 1 to 13, problems P1 to P5, the items and the cards table |
| Branch | `tranche-52`, cut from `origin/develop`; pushed (`git merge-base --is-ancestor origin/develop origin/tranche-52; echo $?` printed `0` on 2027-01-02) |
| Epic / board | Epic CODEX-526; board not made yet (`youtrack.md`, section 9). Planned board name `Codex STC-52`; an older board of that name exists (`youtrack.md`, section 5) |
| Cards | 26 cards in 7 epics (`python3 -c "import json;d=json.load(open('docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/card-plan.json'));print(len(d['epics']), d['card_count']['all'])"` prints `7 26`); YouTrack CODEX-527 to CODEX-552 |
| By group | 6 for P1 to P5, 5 other fixes, 3 tools, 9 planning, 3 closure (`python3 -c "import json;print(json.load(open('docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/card-plan.json'))['card_count']['by_group'])"`) |
| Intake cards served | CODEX-516, CODEX-517, CODEX-521, CODEX-525; also CODEX-178, CODEX-389, CODEX-436 (`youtrack.md`, section 3). CODEX-473 gets no card |
| Questions for the operator | O-1 to O-15, each with a pick; none answered yet; a card works on the pick (`decisions.md`, "Open for the operator") |
| The end | early Sunday 2027-01-03 (the operator); read as about 11:00 UTC, an estimate (`scope-draft.md`, "Time") |
| Checkpoints (UTC) | C0 Saturday 2027-01-02 11:00, C1 17:00, C2 23:00, C3 Sunday 2027-01-03 06:00; the planning cut-off when E7.1 is complete (`workflow-instruction.md`, section 10) |
| Version | `0.52.<build>` (`decisions.md` D-38); E7.2 moves the version surfaces. Newest builds at package build: stable `v0.51.212`, beta `v0.51.211`, alpha `v0.51.210` (`gh release list --limit 3`) |
| Dispatch | `Workflow` runs from the lead session; at most 8 card agents, at most 3 cargo runs at one time (`workflow-instruction.md`, section 2.1) |
| Graph refresh at closure | no, by default; the operator may change it (`decisions.md` D-37) |
| Status | closure, 2027-01-02 UTC: E1, E2, E5 and E7.1 done; E3.5 and E4.3 partial, E6.5 blocked on O-13; E7.2 partial (the version change is held); E7.3 open. Per card: `progress.md`, "Status matrix" |

## 2. Files

| File | What |
|---|---|
| `HANDOFF.md` | start here |
| `scope-draft.md` | intent, epics, Definition of Done, non-goals, time |
| `decisions.md` | D-1 to D-47 and "Open for the operator", O-1 to O-15 |
| `forward-scope-register.md` | committed, implied, candidates for STC-53, excluded |
| `technical-design.md` | the create form, the whole-list fact, the Spells view, the print, the converter lane, the tools, the owner map, the language count, the run record |
| `technical-requirements.md` | prerequisites with their check commands, test lanes, R-1 to R-28, out of scope |
| `epic-breakdown.md` | the parallel/serial map, the checkpoints, the files with more than one owner, every card |
| `risks-and-open-questions.md` | what the run heals and what it cannot, the questions, the file-collision table |
| `acceptance-and-verification.md` | one row per card with its deciding test and commands; the checkpoint tests |
| `content-unit-inventory.md` | every baseline figure with its command, and its target at closure |
| `workflow-instruction.md` | the procedure: preflight, the dispatch prefix, audits, the receipt, the checkpoints, closure |
| `youtrack.md` | the plan for the Epic, the cards, the board and the links |
| `progress.md` | the live log, the checkpoints, the status matrix, open blockers, operator replies |
| `artifacts/README.md` | where receipts and the plan files live |
| `references/README.md` | doctrine, skills, sibling packages, architecture pages |
| `release-notes.md` | the notes of the package, written by E7.2, with the player part |

## 3. Closure obligation

The package is closed only when all of this holds (`workflow-instruction.md`, section 12; `scope-draft.md`,
"Definition of Done"):

1. Every card of the first goal is `Done` in YouTrack with a `complete` receipt. A card of the second goal is
   `Done`, or a checkpoint or the planning cut-off moved it to STC-53 with the tag `STC-53-intake`, off the Epic and the board. The board
   shows only `Done` and `Verified`. "Open blockers" in `progress.md` is empty.
2. `release-notes.md` exists and passes `python3 scripts/tranche/validate-tranche-notes.py` (E7.2 gives the exact
   call). It names each fix in the words a player would use, and each question that was worked on a pick.
3. **The strict player part (ruling 10).** If E6.4 is `Done`, the notes hold the section `## What changed for a
   player` with one block `json player-changes`: one entry per change a player sees, each with the keys `system`,
   `since` and `text`, and the checker of E6.4 passes on it in both gates. If a checkpoint moved E6.4, the notes say
   so in one line, and the rule starts in STC-53.
4. `later_package` of `card-plan.json` holds everything that moved, and `forward-scope-register.md` agrees.
5. The retrospective `docs/retro/stc-52-pathfinder-fixes-and-system-parts-retrospective.md` exists, has its section
   on how the YouTrack steps worked, and is cited from `references/README.md` in the same commit.
6. The pull request `tranche-52 -> develop` is merged by the lead with `scripts/merge_pr.sh`, its check green, and
   the build after the merge (`publish-tester-release.yml`) is green. Each served intake card names the alpha that
   holds its fix.
7. The sweep is done: no `stc52/*` branch, worktree or build folder is left without a named reason.
8. `HANDOFF.md` and `progress.md` say "closed", and this file's `status` is `closed`.

No release check, no slow tier and no full set run locally for closure: the PR check and the build are the gate
(`AGENTS.md` rule 10). The lead never opens or merges `develop -> test` or `test -> main`.
