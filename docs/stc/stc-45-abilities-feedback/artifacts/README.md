# STC-45 Artifacts

Per-epic receipts and evidence. Each dispatched card writes `<epic>/<card-id>_cycle_receipt.md` (schema:
`../receipts.md §2`) and keeps its logs, JSON, map files and `files_you_own.txt` beside it under
`<epic>/<card-id>/`. Nothing here may hold an operator's sample file, a fetched character file, a character name
from one, or personal data; receipts carry commands and counts.

| Directory | Holds |
|---|---|
| `cycle_0/` | C0, C1 receipts; `gen_workflow.py`, `workflow.template.js`, `workflow.js` |
| `epic_0/` | The instruments' receipts; `book-census.tsv`, `class-spell-lists.tsv`, `multiclass-members.tsv`, `pcg-line-routing.tsv`, `equipment-names.tsv`, `equipment-unmatched.tsv`, `class-feature-census.txt`, `run-plan.md` |
| `epic_1/` | `difference-table.tsv`; the export and comparison receipts. The characters themselves are in `tests/fixtures/pcg_characters/` |
| `epic_2/` | The redaction map file; the repeatable-pick census |
| `epic_3/` | The damage-ability census; the firearm data map file |
| `epic_4/` | The scout plans of `scout/` (count: `find artifacts/epic_4/scout -type f | awk 'END{print NR}'`). Epic 4 moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`): no receipt, name map, book onboarding or Drizzt list lands here. Planned before: the name map file; the book onboarding receipts; Drizzt's custom-entry list |
| `epic_5/` | The round-trip results; bundle sizes |
| `epic_6/` | `sf-choice-census.tsv`, `cpr-choice-census.tsv` |
| `epic_8/` | `spell-surface-census.tsv`, `spell-fields.tsv`, `item-spells.tsv` |
| `epic_7/` | Closure receipts |
