---
title: STC-48 — Paizo Books, First Ten — Release Package
status: authored, not launched — launch waits for the operator's go AND for STC-47 merged to develop (scope-draft.md §7)
bundle_id: STC-48
slug: paizo-books-first-ten
scope: docs/stc/stc-48-paizo-books-first-ten
artifact_type: release-index
canonical_branch: tranche-48
board: YouTrack project CODEX, board "Codex STC-48", epic CODEX-1 (./youtrack.md)
target_version: 0.49.0
canonical_source: docs/stc/stc-48-paizo-books-first-ten (this folder)
date: 2026-12-09
---

# STC-48 — Paizo Books, First Ten — Release Package

> ## OPERATING METHOD — REQUIRED FOR THIS BUNDLE
>
> **This bundle runs as a `Workflow`-tool script, invoked from a live local session**, after the operator's go. Not a
> cloud session (the cloud idea was shelved 2026-12-09, `decisions.md` D-9), not a timer loop, not a one-shot task.
> **The cards live in YouTrack.** Every dispatched agent moves its own card to `In Progress` when it starts and to
> `Done` when its receipt says `complete`; it makes a new card when it finds work; it asks the operator with the tag
> `needs-todd`. `workflow-instruction.md §2.6` is the rule; `youtrack.md` is the card map.
> [`scope-draft.md`](./scope-draft.md) is the *what*; [`workflow-instruction.md`](./workflow-instruction.md) is the *how*.
>
> **Not launched.** The operator asked for the package to be written, not started (2026-12-09). Launch needs the
> operator's go in `progress.md ## Operator replies` and STC-47 merged to `develop`.

This folder is the canonical surface for STC-48, built to the STC standard (the global `stc-bundle-authoring` chassis and
`stc-codex-overlay`), with one deliberate difference: the board is YouTrack, not a `kanban.md` (`decisions.md` D-1).

## 0. Preamble

STC-48 puts ten Paizo Pathfinder 1e books into Codex's data, the first chunk of the books the pinned PCGen data holds and
Codex does not. Paizo OGL books only; no other publisher (`decisions.md` D-4). Beside them it carries three small things
that were in the STC-48 intake: a license sort of every other publisher and game system (research only), and the
retirement of two legacy wire values (waiting on the testers' version). A **late requirement** (operator, 2026-12-11,
intake card CODEX-82) adds one epic, E6: a rule pack may print on its own sheet form, a PDF the app fills
(`decisions.md` D-15 to D-20); its follow-up E6.6–E6.8 (2026-12-14) lets the map fill one widget, check boxes and groups
(`decisions.md` D-24). The work STC-47 left (436 import difference rows and its open review findings) is
Epic E7, carded by the intake step E0.3 on 2026-12-14 (`decisions.md` D-23). The run is an **experiment in visibility**: the
operator reads progress from the YouTrack board, not from this folder.

**Names.** This repo is public. No third-party game is named in work this package makes, except PF and SF
(`../stc-47-pcgen-import/decisions.md §9`). The rule pack E6 serves is named **"Pack A"** only. New tests and fixtures are named by what they guard, not by the package.

## 1. Bundle snapshot

Figures are as of `tranche-48` at `354fa5e310` (= `origin/develop`, 2026-12-06). Every command runs from the repo root.

| Field | Value |
|---|---|
| Bundle ID | `STC-48` |
| Slug | `paizo-books-first-ten` |
| Canonical branch | `tranche-48` (local only; pushed at launch, `workflow-instruction.md §1`) |
| Board | YouTrack `CODEX`, board `Codex STC-48` (agile `218-4`, sprint `233-3`), epic `CODEX-1` |
| Epics / cards | 8 (E0–E7) / 43 (`awk '/^### E[0-9]+\.[0-9]+/{n++} END{print n}' docs/stc/stc-48-paizo-books-first-ten/epic-breakdown.md`) |
| Intake cards | 15 tagged `STC-48-intake`: CODEX-2…13, CODEX-15, CODEX-82 and CODEX-89 (`youtrack.md §2`; YouTrack search `tag: STC-48-intake`, denominator: all CODEX cards with that tag) |
| Books in scope | 10 of the 119 Paizo book folders held by none of our data (`awk -F'\t' '$1=="paizo"&&$4=="none"{u++} END{print u}' docs/stc/stc-48-paizo-books-first-ten/artifacts/epic_0/book-census.tsv` → `119`; the old census gave 121, the two folders adventurers_armory_2 and melee_tactics_toolbox are mapped since STC-47); the ten are the 10 largest by record count (`decisions.md` D-3). The count of records per book is **measured** by E0.2 (`content-unit-inventory.md`) |
| Definition of Done | 14 rows, `scope-draft.md §4` (`awk '/^## 4/{f=1;next} /^## 5/{f=0} f && /^[0-9]+\. /{n++} END{print n}' docs/stc/stc-48-paizo-books-first-ten/scope-draft.md`) |
| Target version | `0.49.0`, no change of the version files; the publish stamps `0.49.<run>` (D-27) |
| Dispatch mechanism | `Workflow` script from a live local session, `workflow-instruction.md §2` |
| Cadence | N/A |
| Launch gates | operator's go; STC-47 merged to `develop` (the book tools live only on `tranche-47` today) |
| Closure gate | `tranche-48 → develop` PR, merged by the lead when green; retrospective; sweep; release notes; architecture docs; graphify last — `workflow-instruction.md §11` |

## 2. Files in this folder

| File | Job | Owner |
|---|---|---|
| `scope-draft.md` | The *what*: intent, epics, Definition of Done, launch gates | operator |
| `workflow-instruction.md` | The *how*: preflight, dispatch, the YouTrack rule, cycle procedure, closure | operator |
| `youtrack.md` | Card map: work card ↔ criterion ↔ intake card; the intake-to-work rule | operator |
| `decisions.md` | Decision record D-1… | operator |
| `forward-scope-register.md` | What STC-47 and the intake push here; what this package pushes on | operator |
| `technical-design.md` | The book path as it is, file by file | operator |
| `technical-requirements.md` | Prerequisites, test lanes, normative requirements, out of scope | operator |
| `epic-breakdown.md` | Parallel/serial map, then every card's criterion | operator |
| `risks-and-open-questions.md` | Self-healable vs not; open questions for the operator | operator |
| `acceptance-and-verification.md` | Gate commands per criterion and per card | operator |
| `content-unit-inventory.md` | Per-book, per-kind units; baseline and "done" figures | operator |
| `progress.md` | Live log, status matrix, `## Operator replies`, `## Open blockers` | dispatch tool |
| `receipts.md`, `release-notes.md` | Written by the closure cards (E5.4); absent until then | dispatch tool |
| `artifacts/`, `artifacts/README.md` | Per-card evidence (`artifacts/epic_<n>/`) | dispatch tool |
| `references/README.md` | Doctrine, skills, sibling packages | operator |

## 3. In-repo cross-references

See `references/README.md`. The nearest siblings: `../stc-47-pcgen-import/` (built the book tools; its card E4.11 is their
first real use) and `../stc-45-abilities-feedback/` (the book census).

## 4. Relationship to other packages

- **STC-47 runs first.** It owns the book tools, the one book table, and the first two real books. STC-48 does not
  launch until it is merged (`decisions.md` D-6). STC-48 changes none of STC-47's files before then.
- **STC-46** (rule packs) is closed and merged (`git merge-base --is-ancestor 9eb6b6cbec origin/develop` exits 0,
  2026-12-11). Pack-model ingest of other publishers still waits (`decisions.md` D-4). **E6 changes pack files**, on the
  merged code, inside its own write scope (`technical-requirements.md §3` item 4).
- **STC-49** (gear screens) may run beside this package on frontend files only. E6 changes no screen (`decisions.md` D-20).

## 5. Build version target

`<major>.<tranche-base>.<build>`: major `0`; tranche base `48`; build is monotonic. The first concrete value is read at
launch (E0.1), not guessed here: the `develop` tip carries the last build number.

## 6. Architecture-docs and closure obligation

Closure fires once, as Epic E5 (E6 has a higher number but runs **before** E2.2; `decisions.md` D-19), in this order: final scan (E5.1), retrospective written and cited (E5.2), branch and
worktree sweep (E5.3), architecture docs, release notes and receipt (E5.4), pull request, merge and alpha pipeline
(E5.5), graphify last (E5.6). If E5.1 finds anything short, the closure stops there: no retrospective, no sweep, no
pull request. `workflow-instruction.md §11` has the steps; `epic-breakdown.md` has each criterion.

A `## Open blockers` entry is a request for a ruling, never a closure path, and a card tagged `needs-todd` is the same
request in YouTrack. Both stop what depends on that card (`workflow-instruction.md §8`).

## 7. Cross-reference

`../../governance/blocker-closure-doctrine.md`, `../../governance/deferral-revisit-doctrine.md`,
`../../governance/no-stub-mvp-doctrine.md`, `references/README.md`.
