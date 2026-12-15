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
| E1 and E6 both add rows to `docs/testing/test-inventory.tsv` | rebase, then `python3 scripts/test_inventory.py render` and `check` |
| STC-47 moved a print or pack line E6 cites | re-read with the command beside the fact (`technical-design.md §8`); log a `correction` |

## 2. Not self-healable (needs the operator: `needs-todd`)
| Risk | Question it becomes |
|---|---|
| The testers' version for E4.1 and E4.2 | "Are all testers on 0.45 or newer?" Not true on 2026-12-06. |
| A book's `.MOD` rows change a held book's record | name the record; ask whether to accept |
| A third-party copyright line on a Heroes of Golarion record that is unclear | leave out, or keep? |
| The license sort changes a standing license ruling | which ruling, what change |
| A `data/stubs/<id>.json` seems needed | never the agent's call |
| A write outside the card's write scope | the path and the reason |
| E6: what "template" means | fill the PDF (pick), copy the arrangement, or draw it the same? **Open, asked on CODEX-83, 2026-12-11** |
| E6: the licence | may the PDF travel inside the pack? **Open, asked on CODEX-83** |
| E6: the PDF is 58 MB, the pack limit is 50 MB | smaller copy in the pack (pick), or raise the limit (a major rules version)? **Closed by D-25 (operator, 2026-12-14): the limit is 500 MB, the form ships as it is; built by CODEX-137** |
| E6: the real form has no usable fields | then "fill" means text at fixed places; E6.2–E6.4 change first |
| E6: a form sheet cannot carry the pack's foot line | print without it, or add a page? |

## 3. Open flags
| Flag | State |
|---|---|
| `decisions.md` D-11 reads the chassis pause rule narrowly | lead's choice; the operator may overturn |
| The ten books are fixed by an estimate (files, not records) | E0.2 re-derives; the ten stay |
| The book tools were read, not run | E0.1 re-reads them against the merged tools (`technical-design.md`, provenance) |
| YouTrack as the only board is an experiment | the retrospective answers it (E5.2) |
| E6 is built on a reading the operator has not confirmed (`decisions.md` D-16) | E6.1 is the gate; nothing of E6.2–E6.5 starts before the answer |
| E6's proof uses a form made by the test | it does not show the real Pack A sheet; that needs the pack-repo work (`forward-scope-register.md`) |
| The real form's fields were not counted (no PDF reader on the lead's machine on 2026-12-11) | E6.1 counts them |

## 4. Cross-bundle file-touch partition
| Package | Files it owns that this package may not touch | Check |
|---|---|---|
| STC-47 | the book tools, `system_books.rs` before its merge, its own docs | merged first (`decisions.md` D-6) |
| STC-46 (closed, merged) | none now. Only E6 cards write pack files | a diff of any other card naming a pack file stops that card (`needs-todd`) |
| STC-49 | frontend files under `apps/desktop/src/` (its card CODEX-81: `packs/build/PackBuildScreen.tsx`, `characterHub/LoadCharacterScreen.tsx`, `CharacterHubPage.tsx`) | E6 writes none (`decisions.md` D-20); `git diff --name-only origin/tranche-48... -- apps/desktop/src` prints nothing for an E6 card |

## 5. Highest risk
Blood of the Beast: 832 `.MOD` rows (estimated, E0.2 re-derives) aimed at other books. It runs last so a fault there does not stop the other nine.
