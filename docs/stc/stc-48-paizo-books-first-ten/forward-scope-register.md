---
title: STC-48 — forward-scope register
artifact_type: forward-scope-register
bundle_id: STC-48
date: 2026-12-09
---

# STC-48 — forward-scope register

## Committed (into `scope-draft.md`)
| Item | From | Where |
|---|---|---|
| Ten Paizo books | operator, 2026-12-07 and 2026-12-09 | E1 |
| License sort of other publishers and systems | operator, 2026-12-09 | E3.1 |
| Retire `release_notes_path` | `docs/stc/stc-48-intake.md` item 1 (on `tranche-47`) = CODEX-12 | E4.1 |
| Retire legacy wire values | same file, item 3 = CODEX-13 | E4.2 |
| A rule pack prints on its own sheet form (app side) | operator, 2026-12-11 = CODEX-82; handover of the STC-49 lead | E6 |
| The sheet form fills one widget, check boxes and groups (app side) | Pack A lead's reading of the form, posted on CODEX-82 2026-12-14; operator: app first, then the pack | E6.6–E6.8 (`decisions.md` D-24) |

## Structurally implied
| Item | Why | Where |
|---|---|---|
| Architecture docs say the real book path | E4.10 changed the path; two docs still say it is closed | E5.4 |
| The checker's gaps found by real books | the checker is a floor | found cards (`workflow-instruction.md §2.6`) |
| The example pack and the pack pages carry the sheet form | the pack pages are tested against the checker; a rule with no example is a doc that lies | E6.5 |

## Candidates (operator decides)
| Item | Card |
|---|---|
| The other 111 Paizo books | CODEX-14, tag `STC-49-intake` |
| Marks drawn at page positions where a pack's sheet form has no field (rank marks, a node graph; Pack A lead, 2026-12-11) | CODEX-135, tag `STC-49-intake` (`decisions.md` D-24) |
| Other OGL publishers, pack model | after STC-46 and a few releases (`decisions.md` D-4) |
| Non-OGL publishers, private repo | the license sort feeds this (E3.1) |

## Excluded
| Item | Why |
|---|---|
| Cloud run for low-priority ingest | shelved, `decisions.md` D-9 |
| Any non-Paizo publisher in this run | operator, 2026-12-07: "nothing from other publishers" |

## What this package pushes on
**To the pack's own private repo (its next package), needed before Pack A prints a full sheet:** a copy of the sheet PDF
under the 50 MB pack limit; the field map for it; sources for the pack's blank sheet fields (99 of 119 had none on
2026-12-11, by that repo's intake note; not re-counted here). The operator must be told this is needed: it is in the
closing comment of CODEX-82. Until it is done, the app can fill a form and Pack A's sheet is mostly empty.

The old file `docs/stc/stc-48-intake.md` (on `tranche-47`, STC-47's tree) is now out of date: YouTrack holds the intake. Replace it with one line pointing at YouTrack, **in STC-47's tree and with the operator's yes**. This package does not touch it.

## Sibling registers
`../stc-47-pcgen-import/` (owner of the book tools); STC-46 (pack model).
