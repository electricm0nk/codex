---
title: STC-52 — references
artifact_type: references-index
bundle_id: STC-52
date: 2027-01-02
---

# STC-52 — references

## Scope

- `docs/stc/stc-52-intake.md`: the intake. Its rulings 1 to 13 and its problem rows P1 to P5 are the operator's
  words. The single source of scope. It is not edited by this package.
- `docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/card-plan.json`: the card set.
- `docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-*.md`: the seven scout records. A
  scout's cause is a reading of code at commit `6e652fbbff3`; a card repeats the steps first.

## Doctrine

- `AGENTS.md`: TDD, rule 7 (a proof is as wide as its cases), rule 8 (a warning is not a control), rule 9 (figures
  carry commands), rule 10 (proof size matches change size; the picker and the door), "Concurrency and Measurement",
  "If you are dispatching work to other agents", "Test Inventory".
- `docs/governance/no-stub-mvp-doctrine.md`, "Per-cycle audit": the four checks every code card runs.
- `docs/governance/blocker-closure-doctrine.md` and `docs/governance/deferral-revisit-doctrine.md`: a blocker against
  a planned deferral. Ruling 12 is the one planned deferral of this package.
- `docs/governance/workflow-instruction-template.md`: the repo's own template; E5.2 changes it.
- `docs/retro/schema.json` and `scripts/retro.py`: the retro log.
- `scripts/pcgen-oracle-pin.env` and `scripts/fetch-pcgen-oracle.sh`: the PCGen pin. PCGen is never cited by a
  literal local path.

## Skills

- `stc-bundle-authoring` (the chassis), then `stc-codex-overlay` (the Codex binding). Both are outside the repo; the
  repo pointer is `.claude/skills/stc-authoring/SKILL.md`. E6.5 prepares a change to them as a diff; applying it
  waits for the operator.

## Sibling packages

- `docs/stc/stc-51-ui-testing-fixes/`: the last package and the pattern for this one's files. Its release notes get
  one section from E6.4 (`decisions.md` D-34, question O-12). Its retrospective:
  `docs/retro/stc-51-ui-testing-fixes-retrospective.md`.
- `docs/stc/stc-50-remaining-pf-books-in-lanes/`: the lane run whose collisions ruling 1 answers; the source of the
  open todo cards (`decisions.md` D-4). `docs/stc/stc-50-system-lanes-handoff.md`: the system lanes.
- `docs/stc/stc-46-rule-packs/`: the rule packs; the base of rulings 6 and 7. `docs/architecture/rule-packs.md`.
- `docs/stc/stc-47-pcgen-import/`: the import that reads the druid sample.

## Architecture

- `docs/architecture/desktop-app.md` (E1, E2, E3 change what it says; E7.2 checks it against the code).
- `docs/architecture/rules-engine.md`, `docs/architecture/rules-data-tables.md`, `docs/architecture/rule-packs.md`
  (E2.1, E3.1, E3.2; the base of E6.1 to E6.3).
- `docs/architecture/pcg-import.md` (E3.5). `docs/architecture/testing.md` and
  `docs/architecture/release-pipeline.md` (E4, E5.2, E6.4).
- `docs/architecture/parts.md`: does not exist yet; E5.3 writes it. It is the page a fresh session of STC-53 starts
  from.

## Retrospective

Written at closure (E7.3): `docs/retro/stc-52-pathfinder-fixes-and-system-parts-retrospective.md`, cited here in the
same commit. CODEX-473 (the connection that drops on a leased test machine) is a line of that retrospective, not a
card (the operator's brief).
