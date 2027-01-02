---
title: STC-52 — artifacts
artifact_type: artifacts-index
bundle_id: STC-52
date: 2027-01-02
---

# STC-52 — artifacts

Proof lives here. Card status does not: it lives in YouTrack (`../youtrack.md`).

| Folder | Holds | Written by |
|---|---|---|
| `cycle_0/` | the package build: `card-plan.json` (the card set a program can read), `plan_check.py` (checks the plan against the repo and against `epic-breakdown.md`), the seven scout records `scout-*.md` (copies; their figures are the scouts' claims), `scout-tools/` (the scouts' scripts, so that the commands in the package still run) | the package authors |
| `epic_1/` to `epic_7/` | one receipt per card: `<card id>_cycle_receipt.md`, for example `epic_2/E2.1_cycle_receipt.md`; and the files a card's "New files" line names (for example `epic_5/split-plan.md`, `epic_6/rule-kinds.tsv`, `epic_6/one-language.md`, `epic_6/pack-design.md`, `epic_6/skills.diff`) | the card agent; the first card of an epic makes the folder |

None of the folders `epic_1/` to `epic_7/` exists at package build
(`ls docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/` prints `README.md` and `cycle_0`).

## The receipt

The form is `../workflow-instruction.md`, section 8. Its line `- **Status:** complete` is read by the checkpoint
commands of section 10 of that file, so the path and the line are exact, not free text.

## The plan files

- `python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/plan_check.py check`: unknown waits,
  wait cycles, one-sided collisions, owned files that do not exist, a file held by two cards with no order.
- The same script with `breakdown-check`: fails when `../epic-breakdown.md` differs from `card-plan.json`.
- With `map` or `cards`: prints the tables.

The lead changes `card-plan.json` first, then `../epic-breakdown.md`, then runs both checks.

## What is not here

- No operator sample and no content of one. The druid sample stays outside the repo.
- No screen-test output. A screen run writes under `$HOME/smoke-stc52-<key>`; the receipt names the result file.
- The scouts' 23 MB dump and their tried copies were not copied (size from the first author's report; not measured
  again).

## Closure-readiness report

Written by E7.1 as the first part of its receipt (`epic_7/E7.1_cycle_receipt.md`): one line per item of the
Definition of Done (`../scope-draft.md`) with its status and the command that shows it, and one line per card that a
checkpoint moved to STC-53.
