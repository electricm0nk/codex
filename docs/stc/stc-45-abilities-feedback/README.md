---
title: STC-45 — Abilities Feedback, Import and Editor — Release Package
status: planning
bundle_id: STC-45
slug: abilities-feedback
scope: docs/stc/stc-45-abilities-feedback
artifact_type: release-index
canonical_branch: tranche-45
board: local-file ./kanban.md
target_version: 0.45.0
canonical_source: docs/stc/stc-45-abilities-feedback (this folder)
date: 2026-12-03
---

# STC-45 — Abilities Feedback, Import and Editor — Release Package

> ## OPERATING METHOD — REQUIRED FOR THIS BUNDLE
>
> **This bundle runs as a `Workflow`-tool script, invoked from a live local session** — not a cloud session, not
> an agent team, not a timer loop, not a one-shot task. `workflow-instruction.md §2.4` says how to write the
> script. [`scope-draft.md`](./scope-draft.md) is the *what*; [`workflow-instruction.md`](./workflow-instruction.md)
> is the *how*. Four runs (A: instruments and the test set; B: counts, gear, editor, spells; C: the import and the other
> two games; D: closure). No planned operator stop.
>
> **Moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`):** the import (all of Epic 4) and the rest of
> Starfinder (E6.4's 17 open rows, E6.5). Run C now holds only what landed of E6 and the merge check E6.MC.

This folder is the canonical surface for STC-45, built to the STC standard (the global `stc-bundle-authoring`
chassis and `stc-codex-overlay`).

## 0. Preamble

STC-45 is the operator's feedback round on SD-43, and what the operator found on 2026-12-03 when two real PCGen
characters were imported. It makes the app police counts and add to them from the Custom tab; makes a PCGen
import always arrive and say what it left out; makes an imported sheet agree with PCGen on every printed value;
shows weapons with their to-hit, iterative attacks and range bands; caps spells known and spells added to a spellbook (not spells copied in), and
prints a spell page with tick boxes; puts one editor in every text box; and
brings the choice screens to Starfinder and Cyberpunk RED.

**Moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`):** the PCGen import work (it always arrives,
it agrees with PCGen on every value, the two books, Drizzt) and the rest of Starfinder (17 open census rows of
E6.4; E6.5, skill ranks). Cyberpunk RED went to STC-47 on 2026-12-04 (`decisions.md §4`). The text above is the
scope as accepted on 2026-12-03.

## 1. Bundle snapshot

| Field | Value |
|---|---|
| Bundle ID | `STC-45` |
| Slug | `abilities-feedback` |
| Canonical branch | `tranche-45`, from `origin/develop` `dbf1b52b66` |
| Board | `./kanban.md` |
| Epics / cards | 10 (C, E0 – E8) / 85 at authoring; 90 on the board on 2026-12-05, after Epic 4 left (`awk -F'\|' '$2 ~ /^ (C\|E)[0-9]/' kanban.md \| awk 'END{print NR}'`) |
| Target version | `0.45.0`; the publish stamps `0.45.<run>` |
| Dispatch mechanism | `Workflow` script from a live local session, `workflow-instruction.md §2` |
| Cadence | N/A |
| Runs | A: C, E0, E1. B: E2, E3, E5, E8. C: E6 (E4 moved to STC-47, 2026-12-05, `decisions.md §15`; was "E4, E6"). D: E7. No run passes 7 days without a re-plan |
| Closure gate | `tranche-45 → develop` PR, merged by the lead when green; retrospective written and cited; sweep; release notes; architecture docs; graphify last — `workflow-instruction.md §11` |

## 2. Files in this folder

| File | Job | Owner |
|---|---|---|
| `intake.md` | The operator's items and rulings, with the day's measures | operator |
| `forward-scope-register.md` | What came in; the planned deferrals going out (tree views, layout, the other books) | operator |
| `scope-draft.md` | The *what*: epics, Definition of Done, defaults, the 7-day line | operator (accepted 2026-12-03) |
| `decisions.md` | Rulings (quoted), defaults (§12), standing rules (§13), corrections to the intake (§14) | operator |
| `technical-design.md` | The comparison; counts and adds; weapons; the import path; the book path; the editor | operator |
| `technical-requirements.md` | Prerequisites, normative requirements, out of scope | operator |
| `epic-breakdown.md` | The parallel/serial map, then every card with its acceptance | operator |
| `kanban.md` | The board: one row per card; the script reads it | dispatched agents |
| `risks-and-open-questions.md` | Ranked risks with controls; open questions; non-self-healable conditions | operator |
| `acceptance-and-verification.md` | Every gate's command; traceability from intake to card | operator |
| `content-unit-inventory.md` | What is counted, with baselines and commands | operator |
| `workflow-instruction.md` | The *how*: the dispatch prefix, the per-cycle procedure, closure | operator |
| `progress.md` | Live: summary, run handle, dispatch log, operator replies and questions, cycle log, open blockers | dispatch |
| `receipts.md` | Closure-script receipts; the per-cycle receipt schema | dispatch |
| `release-notes.md` | Placeholder; C1 writes interim notes; E7.2 finishes them | dispatch |
| `artifacts/`, `artifacts/README.md` | Per-card receipts and evidence | dispatch; index by the author |
| `references/README.md` | Doctrine, skill and sibling-package pointers | operator |

## 3. In-repo cross-references

- Predecessor: `../stc-44-test-and-package-hygiene/`. The package this one is feedback on:
  `../stc-43-market-inventory-and-abilities/`.
- Successor intake: `../stc-47-intake.md` (the Pathfinder books; the legacy wire values; since 2026-12-05 also the import, item 9, and the rest of Starfinder, item 10).
- Conduct: `../../../AGENTS.md`, `../../../CLAUDE.md`.
- Doctrine: `../../governance/blocker-closure-doctrine.md`, `../../governance/deferral-revisit-doctrine.md`,
  `../../governance/no-stub-mvp-doctrine.md`, `../../governance/ogl-pi-blacklist.md`.
- Architecture docs: `../../architecture/` (closure re-verifies every touched topic).
- Retrospectives: `../../retro/`.

## 4. Relationship to other packages

No other package is live in this repo: the Solaris Arcanum package (first numbered STC-46 here) moved to its own
private repo on 2026-12-03 (`decisions.md §11d`). STC-47 has an intake only; it takes the books STC-45 does not bring in, sized by
E0.5's census. This package ships on `tranche-45`.

## 5. Build version target

`<major>.<package number>.<build>`: `0.45.<run>`, where `<run>` is the GitHub run number of the first publish
after E7.5 merges (`workflow-instruction.md §0`).

## 6. Closure obligation

The pipeline is in `workflow-instruction.md §11` and is not repeated here. Its hard gate: every card `complete`
and every acceptance gate green; **a filed blocker does not satisfy it**. If anything is short, closure stops
before the retrospective and before the PR, and reports what is short with the command that shows it.

## 7. Launch readiness

The operator accepted `scope-draft.md` on 2026-12-03. Every
placeholder is resolved or has a named resolution point (`workflow-instruction.md §9`; C0 runs the gate). Open
defaults the operator may overrule: `decisions.md §12` (D-1 to D-19). Not checked at authoring: P-4 and P-5
(the oracle on its pin; PCGen runs on this box).
