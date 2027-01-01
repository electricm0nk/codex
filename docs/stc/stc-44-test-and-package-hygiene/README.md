---
title: STC-44 — Test and Package Hygiene — Release Package
status: planning
bundle_id: STC-44
slug: test-and-package-hygiene
scope: docs/stc/stc-44-test-and-package-hygiene
artifact_type: release-index
canonical_branch: tranche-44
board: local-file ./kanban.md
target_version: 0.44.0
canonical_source: docs/stc/stc-44-test-and-package-hygiene (this folder)
date: 2026-11-30
---

# STC-44 — Test and Package Hygiene — Release Package

> ## OPERATING METHOD — REQUIRED FOR THIS BUNDLE
>
> **This bundle runs as a `Workflow`-tool script, invoked from a live local session** — not a cloud session, not
> an agent team, not a timer loop, not a one-shot task. `workflow-instruction.md §2.4` says how to write the
> script. [`scope-draft.md`](./scope-draft.md) is the *what*; [`workflow-instruction.md`](./workflow-instruction.md)
> is the *how*. Two runs (A: tests; B: package names), three planned operator stops (E0.G, E3.G, end of Run A).

This folder is the canonical surface for STC-44. It is the first package built to the STC standard (the global
`stc-bundle-authoring` chassis and `stc-codex-overlay`).

## 0. Preamble

STC-44 is test work only (operator, 2026-11-30). It makes the test and release process faster with software
changes, gives every test a verdict, names tests for what they check, keeps an enforced test inventory, stops
code from naming or reading packages, and moves every package folder to `docs/stc/`.

## 1. Bundle snapshot

| Field | Value |
|---|---|
| Bundle ID | `STC-44` (also written SD-44 in older docs) |
| Slug | `test-and-package-hygiene` |
| Canonical branch | `tranche-44`, from `origin/develop` `e301d33e69` |
| Board | `./kanban.md` |
| Epics / cards | 7 (C, E0 – E5) / 37, 35 at authoring + E1.9, E1.10 discovered by E0.4 (`awk -F'\|' '$2 ~ /^ (C\|E)[0-9]/' kanban.md \| awk 'END{print NR}'`) |
| Target version | `0.44.0`; the publish stamps `0.44.<run>` |
| Dispatch mechanism | `Workflow` script from a live local session, `workflow-instruction.md §2` |
| Cadence | N/A |
| Runs | A: C, E0, E1, E2, E3. B: E4, E5. No run passes 7 days without a re-plan |
| Closure gate | `tranche-44 → develop` PR, merged by the lead when green; retrospective written and cited; sweep; release notes; architecture docs; graphify last — `workflow-instruction.md §11` |

## 2. Files in this folder

| File | Job | Owner |
|---|---|---|
| `intake.md` | The operator's items and the retrospective inputs | operator |
| `forward-scope-register.md` | What came in; the planned deferrals going out (VMs, the desktop, host changes) | operator |
| `scope-draft.md` | The *what*: epics, Definition of Done, defaults, the 7-day line | operator (accepted 2026-11-30) |
| `decisions.md` | Rulings (quoted), standing rules, defaults (§12), corrections to the intake (§14) | operator |
| `technical-design.md` | The four instruments; the speed changes; the verdict data flow; the guard | operator |
| `technical-requirements.md` | Prerequisites, normative requirements, out of scope | operator |
| `epic-breakdown.md` | The parallel/serial map, then every card with its acceptance | operator |
| `kanban.md` | The board: one row per card; the script reads it | dispatched agents |
| `risks-and-open-questions.md` | Ranked risks with controls; defaults; non-self-healable conditions | operator |
| `acceptance-and-verification.md` | Every gate's command; traceability from intake to card | operator |
| `content-unit-inventory.md` | What is counted, with baselines and commands | operator |
| `workflow-instruction.md` | The *how*: the dispatch prefix, the per-cycle procedure, closure | operator |
| `progress.md` | Live: summary, run handle, dispatch log, operator replies, cycle log, open blockers | dispatch |
| `receipts.md` | Closure-script receipts; the per-cycle receipt schema | dispatch |
| `release-notes.md` | Created by C2 (interim), finished by E5.2 | dispatch |
| `artifacts/` , `artifacts/README.md` | Per-card receipts and evidence | dispatch; index by the author |
| `references/README.md` | Doctrine, skill and sibling-package pointers | operator |

## 3. In-repo cross-references

- Predecessor: `../../release/SD-43-market-inventory-and-abilities/` (moves to `../stc-43-market-inventory-and-abilities/` in E4.4).
- Successor intake: `../stc-45-abilities-feedback/intake.md`.
- Conduct: `../../../AGENTS.md`, `../../../CLAUDE.md`.
- Doctrine: `../../governance/blocker-closure-doctrine.md`, `../../governance/deferral-revisit-doctrine.md`,
  `../../governance/no-stub-mvp-doctrine.md`.
- Architecture docs: `../../architecture/` (closure re-verifies every touched topic).
- Retrospectives: `../../retro/`.

## 4. Relationship to other packages

No other package is live. STC-45 has an intake only. This package ships on `tranche-44`.

## 5. Build version target

`<major>.<package number>.<build>`: `0.44.<run>`, where `<run>` is the GitHub run number of the first publish
after E5.3 merges (`workflow-instruction.md §0`).

## 6. Closure obligation

The pipeline is in `workflow-instruction.md §11` and is not repeated here. Its hard gate: every card `complete`
and every acceptance gate green; **a filed blocker does not satisfy it**. If anything is short, closure stops
before the retrospective and before the PR, and reports what is short with the command that shows it.

## 7. Launch readiness

Every placeholder is resolved or has a named resolution point (`workflow-instruction.md §9`; C0 runs the gate).
Open defaults the operator may still overrule: `decisions.md §12` (D-1, D-3 to D-9).
