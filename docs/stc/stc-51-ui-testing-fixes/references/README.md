---
title: STC-51 — references
artifact_type: references-index
bundle_id: STC-51
date: 2026-12-27
---

# STC-51 — references

## Scope

- `docs/stc/stc-51-intake.md`: the intake, 16 items (`awk '/^\| [0-9]+ \|/' docs/stc/stc-51-intake.md | wc -l`),
  2 rulings, the answers of 2026-12-27. The single source of scope.
- `docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json`: the card set.

## Doctrine

- `AGENTS.md`: TDD, rule 7 (a proof is as wide as its cases), rule 9 (figures carry commands), rule 10 (proof size
  matches change size), "Concurrency and Measurement", "If you are dispatching work to other agents".
- `docs/governance/no-stub-mvp-doctrine.md`, §"Per-cycle audit": the four checks every code card runs.
- `docs/governance/blocker-closure-doctrine.md` and `docs/governance/deferral-revisit-doctrine.md`.
- `docs/retro/schema.json` and `scripts/retro.py`: the retro log.

## Skills

- `stc-bundle-authoring` (the chassis), then `stc-codex-overlay` (the Codex binding); the repo pointer is
  `.claude/skills/stc-authoring/SKILL.md`.

## Sibling packages

- `docs/stc/stc-50-remaining-pf-books-in-lanes/`: the last package; the current words for the door, the test broker
  and the board steps (`workflow-instruction.md`, `youtrack.md`). Its retrospective:
  `docs/retro/stc-50-remaining-pf-books-in-lanes-retrospective.md`.
- `docs/stc/stc-49-gear-tabs-and-campaign-screens/`: the last UI package; the form of the dispatch prefix, the
  YouTrack protocol and the screen-test receipts.
- `docs/stc/stc-47-pcgen-import/` and `docs/stc/stc-48-paizo-books-first-ten/`: the import and its totals check.
- `docs/stc/stc-46-rule-packs/`: the rule packs (item 1, CODEX-135).
- `docs/stc/stc-45-abilities-feedback/intake.md`: the earlier ruling that languages are not custom records.
- `docs/stc/stc-40-pf-sheet-design/decisions.md`: the page-1 languages placement that item 14 changes on paper.

## Architecture

- `docs/architecture/pcg-import.md` (E1.2, E1.3 change it with the code; a test reads it).
- `docs/architecture/desktop-app.md`, `docs/architecture/rule-packs.md`, `docs/architecture/persistence.md` (E8.2).

## Retrospective

Written at closure (E8.2): `docs/retro/stc-51-ui-testing-fixes-retrospective.md`, cited here in the same commit.
