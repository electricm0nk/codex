---
title: STC-49 — Gear Tabs, Mannequin and Campaign Screens — Release Package
status: closed 2026-12-15 — merged into develop as 21e42205a7 (pull request 453); alpha-v0.49.193
bundle_id: STC-49
slug: gear-tabs-and-campaign-screens
scope: docs/stc/stc-49-gear-tabs-and-campaign-screens
artifact_type: release-index
canonical_branch: tranche-49
board: YouTrack project CODEX, board "Codex STC-49", epic CODEX-53 (./youtrack.md)
target_version: 0.49.0
canonical_source: docs/stc/stc-49-gear-tabs-and-campaign-screens (this folder)
date: 2026-12-10
---

# STC-49 — Gear Tabs, Mannequin and Campaign Screens — Release Package

> ## OPERATING METHOD — REQUIRED FOR THIS BUNDLE
>
> **This bundle runs as a `Workflow`-tool script, invoked from a live local session**, after the operator's go.
> **The cards live in YouTrack.** Every dispatched agent moves its own card to `In Progress` when it starts and to
> `Done` when its receipt says `complete`; it makes a new card when it finds work; it asks the operator with the tag
> `needs-todd`. `workflow-instruction.md §2.6` is the rule; `youtrack.md` is the card map.
> [`scope-draft.md`](./scope-draft.md) is the *what*; [`workflow-instruction.md`](./workflow-instruction.md) is the *how*.
>
> **Not launched.** The operator asked for the package and its cards (2026-12-10). Launch needs the operator's go in
> `progress.md ## Operator replies`.

This folder is the canonical surface for STC-49, built to the STC standard (the global `stc-bundle-authoring` chassis and
`stc-codex-overlay`). As in STC-48, the board is YouTrack, not a `kanban.md` (`decisions.md` D-1).

## 0. Preamble

STC-49 is screen work on the desktop app. It has three parts:

1. **Gear.** The one gear screen becomes three tabs: Loadout (a mannequin figure and what is worn), Pack (carried
   containers) and Stash (everything else).
2. **Character sheet and navigation.** The stat block collapses to one line. The menu is always at the top left. One
   defect: Cancel on the Load Character screen loses the open character.
3. **Campaign screens.** The Campaign Manager screen gets a static title display and an Open campaign button. The
   Adventure Log gets a view pane, a smaller date column that a campaign option hides, and Add / Edit / Delete.

All of it comes from 14 intake cards the operator made on 2026-12-09 and 2026-12-10, and one defect card of
2026-12-11 (CODEX-80: a rule-pack character is lost or cannot be found) (`youtrack.md §2`).

**Names.** This repo is public. No third-party game is named in work this package makes, except PF and SF. New tests
and files are named by what they do, not by the package.

## 1. Bundle snapshot

Figures are as of `tranche-49` at `2d30b76c08` (= `origin/develop`, 2026-12-10). Every command runs from the repo root.

| Field | Value |
|---|---|
| Bundle ID | `STC-49` |
| Slug | `gear-tabs-and-campaign-screens` |
| Canonical branch | `tranche-49` (local only; pushed at launch, `workflow-instruction.md §1`) |
| Board | YouTrack `CODEX`, board `Codex STC-49` (agile `218-5`, sprint `233-4`), epic `CODEX-53`; shared with user `todd`, read and update |
| Epics / cards | 8 (E0–E7) / 27 (`awk '/^### E[0-9]+\.[0-9]+/{n++} END{print n}' docs/stc/stc-49-gear-tabs-and-campaign-screens/epic-breakdown.md`) |
| Intake cards | 15 tagged `STC-49-intake`: CODEX-39…52 and CODEX-80 (`youtrack.md §2`; YouTrack search `tag: STC-49-intake`, denominator: all CODEX cards with that tag) |
| Definition of Done | 13 rows, `scope-draft.md §4` (`awk '/^## 4/{f=1;next} /^## 5/{f=0} f && /^[0-9]+\. /{n++} END{print n}' docs/stc/stc-49-gear-tabs-and-campaign-screens/scope-draft.md`) |
| Target version | `0.49.0`; the publish stamps `0.49.<run>` |
| Dispatch mechanism | `Workflow` script from a live local session, three lanes at once, `workflow-instruction.md §2` |
| Cadence | N/A |
| Launch gate | the operator's go |
| Closure gate | `tranche-49 → develop` PR, merged by the lead when green; retrospective; sweep; release notes; architecture docs; graphify last — `workflow-instruction.md §11` |

## 2. Files in this folder

| File | Job | Owner |
|---|---|---|
| `scope-draft.md` | The *what*: intent, epics, Definition of Done, launch gate | operator |
| `workflow-instruction.md` | The *how*: preflight, dispatch, the YouTrack rule, cycle procedure, closure | operator |
| `youtrack.md` | Card map: work card ↔ intake card; states; how to put a card on the board | operator |
| `decisions.md` | Decision record D-1…: the operator's rulings and the lead's choices | operator |
| `forward-scope-register.md` | What the intake pushes here; what this package pushes on | operator |
| `technical-design.md` | The screens as they are, and the design of each change | operator |
| `technical-requirements.md` | Prerequisites, test lanes, normative requirements, out of scope | operator |
| `epic-breakdown.md` | Parallel/serial map, then every card's criterion | operator |
| `risks-and-open-questions.md` | Self-healable vs not; open flags; the file partition with other packages | operator |
| `acceptance-and-verification.md` | Gate commands per Definition of Done row and per card | operator |
| `content-unit-inventory.md` | The unit this package counts (one ruling) and its baseline | operator |
| `progress.md` | Live log, status matrix, `## Operator replies`, `## Open blockers` | dispatch tool |
| `receipts.md`, `release-notes.md` | Written by the closure card E7.4; absent until then | dispatch tool |
| `artifacts/`, `artifacts/README.md` | Per-card evidence (`artifacts/epic_<n>/`) | dispatch tool |
| `references/README.md` | Doctrine, skills, sibling packages | operator |

## 3. In-repo cross-references

See `references/README.md`. The nearest siblings: `../stc-41-gear-and-equipment-sets/` (built the gear screen and the
equipment sets this package reshapes) and `../stc-42-pcgen-import-and-campaign-folder/` (built the campaign folder and
the Adventure Log).

## 4. Relationship to other packages

- **STC-47** (import) is running and **STC-48** (ten books) is authored. STC-49 runs beside both. It writes none of
  the three backend files STC-48's book cards write. The measured overlap with STC-47 is 4 shared files, all of the
  "both add rows" kind (`risks-and-open-questions.md §4`).
- **STC-46** (rule packs) is closed and merged.

## 5. Build version target

`<major>.<tranche-base>.<build>`: major `0`; tranche base `49`; build is monotonic. Card E7.4 sets `0.49.0` at closure.
If `origin/develop` already holds a higher version then, the higher version stays (`epic-breakdown.md`, E7.4).

## 6. Architecture-docs and closure obligation

Closure fires once, as Epic E7, in this order: final scan (E7.1), retrospective written and cited (E7.2), branch and
worktree sweep (E7.3), version, architecture docs, release notes and receipt (E7.4), pull request, merge and alpha
pipeline (E7.5), graphify last (E7.6). If E7.1 finds anything short, the closure stops there.

A `## Open blockers` entry is a request for a ruling, never a closure path, and a card tagged `needs-todd` is the same
request in YouTrack. Both stop what depends on that card (`workflow-instruction.md §8`).

## 7. Cross-reference

`../../governance/blocker-closure-doctrine.md`, `../../governance/deferral-revisit-doctrine.md`,
`../../governance/no-stub-mvp-doctrine.md`, `references/README.md`.
