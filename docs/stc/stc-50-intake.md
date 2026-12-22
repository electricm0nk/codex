# STC-50 intake

Items for the requirements intake of the STC-50 package. The operator opened the intake on 2026-12-22. Nothing here is
built yet. Open questions are marked **OPEN**.

## Goal (operator, 2026-12-22)

*"We have a ton of books that we haven't touched yet. The goal will be to maximize out our parallelization."* The
operator has a usage quota that ends on Friday 2026-12-25 and wants to use as much of it as possible on finished work.

## Rulings so far

1. **Each book runs in its own lane, as data only (operator, 2026-12-22: "Meaning one, I think").** One branch and one
   folder per book. A lane converts the book, sorts open content from Product Identity, counts it against the pinned
   PCGen data and checks it. A lane writes no shared file: not the book list, not a pinned count in a test, not a
   generated rules file. Joining a book to the core ("integration") is later work, in batches.
2. **The book folder is shaped like a pack.** Each lane writes a small list file: what the folder holds, its license,
   and which other books it needs. Reason: a later package can turn the folder into a real pack without a redo.
3. **Books as real packs that the app loads is a later package (operator, 2026-12-22: "Perhaps we can tackle meaning 2
   after the wide run").** Not in STC-50.

## Facts looked up at intake (2026-12-22)

- Paizo book folders in the pinned PCGen data: `find "$PCGEN_REPO_DIR/data/pathfinder/paizo" -mindepth 2 -maxdepth 2 -type d | wc -l`
  -> 158. Books held: `ls data/corpus | wc -l` -> 51. So about 100 are untouched. This is an estimate: some folders
  are not books, and the two lists are not matched by name yet.
- In STC-48 the ten books ran one after the other, because each book writes the same shared files
  (`docs/stc/stc-48-paizo-books-first-ten/decisions.md`, the ruling on serial book cards).
- The close of STC-48 cost four full pull request checks; the first showed 58 failed tests for ten books
  (`docs/retro/paizo-books-first-ten-retrospective.md` section 6). Integration of 100 books needs batches with one
  wide check per batch.
- The host has 24 cores and 122 GiB (`nproc`, `free -g`); cargo is capped at 6 jobs and 3 lanes. The operator plans
  to shrink the host's memory after STC-48. The test broker owns the two test machines since 2026-12-20.

## Proposed shape (lead; not yet accepted)

- **Step 0, one lane, short.** Build the lane tool: one command that converts and checks one book and writes only that
  book's folder. Build the converter once and share the built tool, so a lane starts no compiler. Prove it on two
  books. Measure the time, memory and tokens of one book before the wide run.
- **Step 1, wide.** Every untouched book at once, one agent per book.
- **Step 2, batches.** Join about 10 books at a time, in the order books need each other, with one wide check per
  batch. What is not joined by the end stays as finished, checked data.

## Open questions

- **OPEN Q1. Which books first?** Lead's pick: the main rules line first, then the rest.
- **OPEN Q2. What is "done" for a lane?** Lead's pick: data in, counted, licensed, checked; sheet wiring gaps become cards.
- **OPEN Q3. Where do lanes run: this host, the cloud, or both?** Lead's pick: this host first with one shared built
  tool; measure two books; move overflow lanes to the cloud only if the measured load says so.
- **OPEN Q4.** Can the converter run for one book without rewriting the shared `data/sheet_rules/_*` files? Not
  tested. Step 0 proves it.
- **OPEN Q5.** Tool changes from the STC-48 retrospective (the test door leases from the broker; `--no-fail-fast` on
  the root job; the fixed list of quick checks; the found-card tool; receipt checks): which go into step 0?

## Cards already waiting for a next package

`CODEX-193`, `CODEX-150`, `CODEX-135`, `CODEX-101` (tag `next-package-intake`), `CODEX-178` (tag `STC-49-intake`).
The operator decides which move to STC-50.
