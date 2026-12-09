---
title: STC-48 — risks and open questions
artifact_type: risks-and-open-questions
bundle_id: STC-48
date: 2026-12-09
---

# STC-48 — risks and open questions

## 1. Self-healable (the agent fixes it, no question)
| Risk | Fix |
|---|---|
| A registration the checker does not list | the red build names it; add it; raise a card to teach the checker |
| A count pin moves | grep old and new counts across `tests/ src/ apps/`; update; receipt |
| The converter rewrites `data/sheet_rules/_*` | copy only the book's files from the `--dump` directory |
| A rebase brings in shared-file changes | re-run the count sweep (`technical-design.md §4`) |
| YouTrack write fails | `YT-PENDING` in the receipt; the lead reconciles (`workflow-instruction.md §2.6` step 7) |
| A card is not on the board | the REST add of `youtrack.md §6` |

## 2. Not self-healable (needs the operator: `needs-todd`)
| Risk | Question it becomes |
|---|---|
| The testers' version for E4.1 and E4.2 | "Are all testers on 0.45 or newer?" Not true on 2026-12-06. |
| A book's `.MOD` rows change a held book's record | name the record; ask whether to accept |
| A third-party copyright line on a Heroes of Golarion record that is unclear | leave out, or keep? |
| The license sort changes a standing license ruling | which ruling, what change |
| A `data/stubs/<id>.json` seems needed | never the agent's call |
| A write outside the card's write scope | the path and the reason |

## 3. Open flags
| Flag | State |
|---|---|
| `decisions.md` D-11 reads the chassis pause rule narrowly | lead's choice; the operator may overturn |
| The ten books are fixed by an estimate (files, not records) | E0.2 re-derives; the ten stay |
| The book tools were read, not run | E0.1 re-reads them against the merged tools (`technical-design.md`, provenance) |
| YouTrack as the only board is an experiment | the retrospective answers it (E5.2) |

## 4. Cross-bundle file-touch partition
| Package | Files it owns that this package may not touch | Check |
|---|---|---|
| STC-47 | the book tools, `system_books.rs` before its merge, its own docs | merged first (`decisions.md` D-6) |
| STC-46 | rule-pack files | a diff naming one stops the card (`needs-todd`) |

## 5. Highest risk
Blood of the Beast: 832 `.MOD` rows (estimated, E0.2 re-derives) aimed at other books. It runs last so a fault there does not stop the other nine.
