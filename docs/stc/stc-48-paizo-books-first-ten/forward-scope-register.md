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

## Structurally implied
| Item | Why | Where |
|---|---|---|
| Architecture docs say the real book path | E4.10 changed the path; two docs still say it is closed | E5.4 |
| The checker's gaps found by real books | the checker is a floor | found cards (`workflow-instruction.md §2.6`) |

## Candidates (operator decides)
| Item | Card |
|---|---|
| The other 111 Paizo books | CODEX-14, tag `STC-49-intake` |
| Other OGL publishers, pack model | after STC-46 and a few releases (`decisions.md` D-4) |
| Non-OGL publishers, private repo | the license sort feeds this (E3.1) |

## Excluded
| Item | Why |
|---|---|
| Cloud run for low-priority ingest | shelved, `decisions.md` D-9 |
| Any non-Paizo publisher in this run | operator, 2026-12-07: "nothing from other publishers" |

## What this package pushes on
The old file `docs/stc/stc-48-intake.md` (on `tranche-47`, STC-47's tree) is now out of date: YouTrack holds the intake. Replace it with one line pointing at YouTrack, **in STC-47's tree and with the operator's yes**. This package does not touch it.

## Sibling registers
`../stc-47-pcgen-import/` (owner of the book tools); STC-46 (pack model).
