---
title: STC-51 — fixes and improvements from UI testing
artifact_type: release-index
bundle_id: STC-51
slug: stc-51-ui-testing-fixes
canonical_branch: tranche-51
board: Codex STC-51
target_version: 0.51.<build>
status: planning
date: 2026-12-27
---

# STC-51 — fixes and improvements from UI testing

> **OPERATING METHOD.** The lead in this session dispatches every card through a `Workflow` run, one agent per card
> in its own worktree, with the model set on every call. The lead never edits shipping code. The cards live in
> YouTrack. The procedure is `workflow-instruction.md`; the *what* is `scope-draft.md`.

The operator's goal (intake, 2026-12-27): *"The focus will be assorted improvements and bug fixes as found through ui
testing."* Start at `HANDOFF.md`.

## 1. Snapshot

| Item | Value |
|---|---|
| Package | STC-51, `docs/stc/stc-51-ui-testing-fixes/` |
| Scope | `docs/stc/stc-51-intake.md`: 16 items (`awk '/^\| [0-9]+ \|/' docs/stc/stc-51-intake.md \| wc -l`), 2 rulings, 4 answers |
| Branch | `tranche-51`, cut from `origin/develop`; pushed |
| Epic / board | CODEX-439 / `Codex STC-51` (agile `218-22`, sprint `233-18`) |
| Cards | 29 work cards and 3 closure cards in 9 epics, CODEX-440 to CODEX-471 (`python3 -c "import json;d=json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'));print(len(d['epics']), d['card_count'])"`; `youtrack.md` §2) |
| Waiting cards taken in | CODEX-424, CODEX-143, CODEX-135, CODEX-150, CODEX-411, CODEX-412, closed `Done` into the work cards (`youtrack.md` §3) |
| Rulings asked | Q-1 to Q-7 answered by the operator 2026-12-27 (`decisions.md` D-16); no card carries `needs-todd` (YouTrack `tag: needs-todd subtask of: CODEX-439 #Unresolved` returns nothing); Q-8 closed: E8.2 moves the version (`risks-and-open-questions.md` §3) |
| Version | `0.51.<build>` (D-9); the newest alpha at build is `alpha v0.50.207` (`gh release list --limit 1`) |
| Dispatch | `Workflow` runs from this session (D-11), at most 3 cards at once (`workflow-instruction.md` §2.1) |
| Status | built 2026-12-27; the operator's go 2026-12-27 (D-17); no card started; run 1 covers E0 to E7 (D-21) |

## 2. Files

| File | What |
|---|---|
| `HANDOFF.md` | start here |
| `scope-draft.md` | goal, epics, non-goals |
| `decisions.md` | rulings as the operator gave them, D-1 to D-21 (D-16 the answers of 2026-12-27, D-17 the go), Codex rule CR-1 |
| `forward-scope-register.md` | committed, implied, candidates, excluded |
| `technical-design.md` | the totals check, the attack lines, the Load list, the speed work |
| `technical-requirements.md` | prerequisites, test lanes, requirements R-1 to R-13 |
| `epic-breakdown.md` | parallel and serial map with card ids, shared files and their order, the cards |
| `risks-and-open-questions.md` | risks, rulings Q-1 to Q-7 (Q-8 closed), file partitions |
| `acceptance-and-verification.md` | per-card acceptance and the package gates |
| `content-unit-inventory.md` | what the package counts, and the baselines |
| `workflow-instruction.md` | preflight, dispatch prefix, per-card procedure, receipt, closure |
| `youtrack.md` | card map, read-back, workarounds |
| `progress.md` | the lead's log, status matrix, open blockers |
| `artifacts/` | card plan, scout records, receipts (`artifacts/README.md`) |
| `references/` | doctrine, skills, sibling packages (`references/README.md`) |

`release-notes.md` and the retrospective are written at closure (E8.2).

## 3. Closure obligation

Closure is the three E8 cards, in order (`workflow-instruction.md` §11). The package is closed when: every card of
CODEX-439 is `Done` and the board shows only `Done` and `Verified`; each operator sample's open-work list holds no
`fixable` row and the committed difference count stays 0; the tab-switch rows pass their 1000 ms limit; the one
whole screen-test run is green; the retrospective is written and cited in `references/README.md`; the branches are
swept; the pull request `tranche-51 -> develop` is merged by the lead with `scripts/merge_pr.sh`; the build after the
merge is green; and each served card names the alpha that holds its fix. No graph refresh (D-8).
