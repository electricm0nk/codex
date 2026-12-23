---
bundle_id: STC-50
slug: remaining-pf-books-in-lanes
status: batch notes; each batch pull request adds its line; the pull request check and the build after the merge are the test evidence
---

# STC-50 Release Notes

Version 0.50.<build> (decisions.md D-12). J1 moved the version files from 0.49.0 to 0.50.0.

## Summary

STC-50 adds the remaining PF books to the corpus in batches. Each book is converted on its own, then a batch is joined
into the app in one pull request. A per-book manifest (`data/corpus/<id>/book.json`) now drives the book lists in the code.

## User-Visible Changes

- **Batch 1 (J1, CODEX-209): eleven books.** Their equipment, magic items, feats, class features and the small kinds
  (abilities, templates, deities, languages, race traits) are in the corpus and reach the sheet. The per-book counts and
  the kinds still to come are in `artifacts/joins/J1.md`.

## Defects Fixed

- The count tool now reads a book code with lower-case letters (J1).

## Operational Notes

- A new book is registered with `python3 scripts/book_registry.py --join <id>`; the count pins move with
  `python3 scripts/book_counts.py --write` (workflow-instruction.md section 5).

## Verification Evidence

The pull request check is the gate (`AGENTS.md` rule 10). Each batch receipt under `artifacts/joins/` names the local
stages it ran and the sampled book.

## Known Issues

- Kinds not made yet for batch 1 (spells, monsters, classes, companions): `artifacts/joins/J1.md` and `todo.md`.

## Update Eligibility

Apps on 0.45 or newer read the new update files. The update is for testers on the alpha channel; the channel manifest
is `docs/stc/stc-16/tranche-2.5/manifest.yaml`.
