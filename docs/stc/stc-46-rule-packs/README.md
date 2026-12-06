---
title: STC-46 — Rule Packs — Release Package
status: planning — authored 2026-12-05; scope not accepted; not launched
bundle_id: STC-46
slug: rule-packs
scope: docs/stc/stc-46-rule-packs
artifact_type: release-index
canonical_branch: tranche-46 (cut at launch, not before)
board: local-file ./kanban.md
target_version: 0.46.0
canonical_source: docs/stc/stc-46-rule-packs (this folder)
date: 2026-12-05
---

# STC-46 — Rule Packs — Release Package

> ## OPERATING METHOD — REQUIRED FOR THIS BUNDLE
>
> **This bundle runs as a `Workflow`-tool script, invoked from a live local session** — not a cloud session, not
> an agent team, not a timer loop, not a one-shot task. `workflow-instruction.md §2.4` says how to write the
> script. [`scope-draft.md`](./scope-draft.md) is the *what*; [`workflow-instruction.md`](./workflow-instruction.md)
> is the *how*. Five runs (0: the files STC-47 also edits, first, so STC-47 can start; A: the rules and the checker; B: the engine, Pack A, the import; C: a character from a
> pack; D: closure).
>
> **Not launched.** Operator, 2026-12-05: *"Use the stc skill to build the package bit do not start it."* Launch
> waits for the operator's acceptance of `scope-draft.md` and the prerequisites in `technical-requirements.md §1`.

This folder is the canonical surface for STC-46, built to the STC standard (the global `stc-bundle-authoring`
chassis and `stc-codex-overlay`).

## 0. Preamble

STC-46 lets the app load a game system that does not ship with it. A pack is data only. The app gets a pack from a
GitHub repo (the default) or from one uploaded file, checks it with one checker, and makes and prints a character
with it. A new engine, named by how the sheet works and not by any game, computes the sheet. The pack rules are
written down in `docs/packs/` for people, for form tools and for an AI. The new pack path is built **beside** the
current one: Pathfinder 1e, Starfinder 1e and the other built-in game stay where they are. Pack A proves it.

**Names.** This repo is public. No third-party game is named in this package or in the work it makes
(`decisions.md §1`). The two third-party packs are **Pack A** and **Pack B**.

## 1. Bundle snapshot

| Field | Value |
|---|---|
| Bundle ID | `STC-46` |
| Slug | `rule-packs` |
| Canonical branch | `tranche-46`, cut from `origin/develop` after STC-45 merges (P-1); not cut at authoring |
| Board | `./kanban.md` |
| Epics / cards | 9 (C, E0 – E7) / 51 at authoring (`awk -F'\|' '$2 ~ /^ (C\|E)[0-9]/' kanban.md \| awk 'END{print NR}'`) |
| Target version | `0.46.0`; the publish stamps `0.46.<run>` |
| Dispatch mechanism | `Workflow` script from a live local session, `workflow-instruction.md §2` |
| Cadence | N/A |
| Runs | A: C, E0, E1, E2. B: E3, E4, E5. C: E6. D: E7. No run passes 7 days without a re-plan |
| Closure gate | `tranche-46 → develop` PR, merged by the lead when green; retrospective written and cited; sweep; release notes; architecture docs; graphify last — `workflow-instruction.md §11` |

## 2. Files in this folder

| File | Job | Owner |
|---|---|---|
| `intake.md` | The operator's words and rulings of 2026-12-05, the working model, the questions | operator |
| `forward-scope-register.md` | What came in; what is ruled later | operator |
| `scope-draft.md` | The *what*: epics, Definition of Done, out of scope | operator (not yet accepted) |
| `decisions.md` | Rulings (quoted), lead defaults the operator may overrule, standing rules | operator |
| `technical-design.md` | The pack file; the rules; the checker; the engine; the import; the screens; the print | operator |
| `technical-requirements.md` | Prerequisites, normative requirements, out of scope | operator |
| `epic-breakdown.md` | The parallel/serial map, then every card with its acceptance | operator |
| `kanban.md` | The board: one row per card; the script reads it | dispatched agents |
| `risks-and-open-questions.md` | Ranked risks with controls; open questions; non-self-healable conditions | operator |
| `acceptance-and-verification.md` | Every gate's command; traceability from the intake to the cards | operator |
| `content-unit-inventory.md` | What is counted, with baselines and commands | operator |
| `workflow-instruction.md` | The *how*: the dispatch prefix, the per-cycle procedure, closure | operator |
| `progress.md` | Live: summary, run handle, dispatch log, operator questions, cycle log, open blockers | dispatch |
| `receipts.md` | Closure-script receipts; the per-cycle receipt schema | dispatch |
| `release-notes.md` | Placeholder; E7.2 writes it | dispatch |
| `artifacts/`, `artifacts/README.md` | Per-card receipts and evidence | dispatch; index by the author |
| `references/README.md` | Doctrine, skill and sibling-package pointers | operator |

## 3. In-repo cross-references

- Predecessor: `../stc-45-abilities-feedback/` (in flight at authoring). Successor intake: `../stc-47-intake.md`.
- Conduct: `../../../AGENTS.md`, `../../../CLAUDE.md`.
- Doctrine: `../../governance/blocker-closure-doctrine.md`, `../../governance/deferral-revisit-doctrine.md`,
  `../../governance/no-stub-mvp-doctrine.md`.
- Architecture docs: `../../architecture/` (closure re-verifies every touched topic).
- The pack rules this package writes: `../../packs/` (new).

## 4. Relationship to other packages

STC-45 is in flight on `tranche-45` and edits files this package also reads (`game_system.rs`, the landing screen,
the print model). STC-46 launches after STC-45 merges (P-1). STC-47 (the import, the other Pathfinder books) edits
Pathfinder data and code; STC-46 does not. They share the version, `verify.sh`, the PR check and the test list, so
STC-46's Run 0 makes all its edits to those first; STC-47 starts after Run 0 (`epic-breakdown.md §0`, Q-7).

## 5. Build version target

`0.46.<run>`, where `<run>` is the GitHub run number of the first publish after E7.5 merges
(`workflow-instruction.md §0`).

## 6. Closure obligation

The pipeline is in `workflow-instruction.md §11` and is not repeated here. Its hard gate: every card `complete`
and every acceptance gate green; **a filed blocker does not satisfy it**. If anything is short, closure stops
before the retrospective and before the PR, and reports what is short with the command that shows it.

## 7. Launch readiness

Not ready. Open before launch: the operator's acceptance of `scope-draft.md` (P-10); STC-45 merged (P-1); the
operator's answers or acceptance of the defaults in `decisions.md §5` (D-1 to D-20), above all D-4 (write scope in
the Pack A repo) and the CI secrets of P-6. Every placeholder is resolved or has a named resolution point
(`workflow-instruction.md §9`; C0 runs the gate).
