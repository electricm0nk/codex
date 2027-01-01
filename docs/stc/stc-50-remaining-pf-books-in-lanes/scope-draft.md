---
title: STC-50 — scope draft
artifact_type: scope-draft
bundle_id: STC-50
date: 2026-12-22
---

# STC-50 — scope draft

**Goal.** Every untouched book folder of the pinned PCGen data becomes a book the app reads exactly like the books held
today: 88 player and setting books, then 41 adventure path parts, each part one book (`content-unit-inventory.md §1`
has each count with its command). The card deck is out (D-1 item 9). Operator: *"maximize out our parallelization"*,
inside the quota window that ends Friday 2026-12-25.

**Three tracks.**
- **A, wide.** One agent, one branch, one folder per book. Writes only the D-5 paths: records, license sort, counts
  against PCGen, the books it needs, `book.json`, its todo entries. P0 first (2 books, measured).
- **B, one lane beside A, code, test first.** B1 lane tool (first: A's wide run waits for it); B2 registration lists
  generated from `book.json`, held books given one; B3 one count command; B4 PR workflow fixes; B5 the fixed
  quick-stage list.
- **C, serial batches.** About 10 books per batch in dependency order, 13 batches: generate, convert once, count once,
  quick stages, one push, one PR check into `develop`, fix once, todo the rest.

**Done:** `decisions.md` D-3. **Not in scope:** `forward-scope-register.md` "Excluded" and "Candidates".
