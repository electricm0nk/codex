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

4. **This is a race, not a precision operation (operator, 2026-12-22).** *"We need to be much better about trying to run
   full test suites after every little thing. This is a race, not a precision operation. We want to move bulk and keep
   todo lists for anything that might exceed our time budget."* What follows from it, as the lead reads it:
   - A lane runs only its own book's cheap check. No full suite, no slow tier, no wide `verify.sh` run in a lane.
   - A wide check runs once per joined batch, on GitHub, never per book and never per small fix.
   - Each lane has a time box (set after the two-book measure of step 0). A problem that does not yield inside the box
     becomes one line in the package todo list (what, where, the command that shows it), and the lane moves on.
   - The todo list is one file in the package plus one YouTrack card per entry. It is planned work for later, named
     at launch. It is not a hidden skip: every entry carries its evidence.
   - Receipts are short: what was converted, the counts with their commands, the check result, the todo entries.
     No second checker per lane; one sampled check per batch.

5. **All of them (operator, 2026-12-22: "Which books. All of them.").** Every Paizo book folder in the pinned PCGen
   data that is not held yet. Batches are fine. *"We can remove unstarted batches from scope after the reset"*: a batch
   that has not started when the quota window ends leaves the scope by the operator's word, then.
6. **A book is a pack, and every pack is core (operator, 2026-12-22).** *"These are packs but I want them to be core.
   Each pack should be able to be worked on independently/simultaneously. I don't like the way other packs were
   treated differently from core in stc-49. We need them to all act as indistinguishable from each other. Do not try
   to fix the stc-49 stuff right now - we will get to that in stc-51. Just treat them right the first time."*
   The lead's reading, to be confirmed in the package's decisions:
   - One shape and one code path. A new book's folder has the same data shape as a book held today, and the app
     reads it through the same path. No "is this a pack" branch anywhere for these books: not in the engine, not in
     the screens, not in the print path.
   - Independent. Everything a book needs to be found and read lives in its own folder (its list file). The join
     must not need a hand edit of a shared list per book; the core finds a book by its folder.
   - "Pack" here means the unit of independent work and of later packing. It does not mean the pack file format of
     the first rule pack, and it does not move these books onto that loader (ruling 3 stands).
   - The different treatment that STC-49 gave packs is not fixed here. It is STC-51 work. STC-50 only does not add
     to it.

7. **Each part of an adventure path is one book (operator, 2026-12-22).** *"Each part is one book. I want to, as much
   as possible, make them able to be independently able to be worked upon."* An adventure path folder holds one
   sub-folder per part, each with its own `.pcc` file (46 parts in 20 folders, scout count). Each part gets its own
   lane and its own folder. Adventure paths run after the player and setting books.
8. **Independence is the design rule (operator, same message).** Where a choice exists, take the one that lets a
   book be worked on alone: its own folder, its own list file, its own check, its own todo entries.
9. **The card deck folder is out (lead, 2026-12-22; the operator did not answer this one).** `gamemastery_cards/critical_fumble_deck`
   is not a rule book. If the operator wants it, it is one more lane.

10. **Other open game systems go in this repo, one parked branch per system (operator, 2026-12-23).** *"if they are open,
    they belong in core. We could refrain from merging them into develop at the end. Just give each game system it's
    own branch and leave it parked that way."* Branch `system/<folder>`, cut from `tranche-50` (it holds the lane tool),
    data only, no pull request, no merge. The lanes run in the cloud, because the host is full
    (`uptime`: load 37 on 24 cores, 2026-12-23). Sizes (`find <folder> -name '*.pcc' | wc -l` under `$PCGEN_CORPUS_ROOT`):
    `35e` 142, `3e` 86, `modern` 55, `deadlands` 5, and 8 folders with 1 or 2. First: one cloud test lane on
    `deadlands` (cloud task `trig_0133m9Wyc3BRiLkN1zVFjXcg`). These systems have no engine in the app: the result is
    checked data that waits.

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

## Scout facts (read-only agent, 2026-12-22, develop at the intake branch base)

Each figure is the scout's, with its command; the package build re-derives them.

- **Untouched: 109 folders** (`comm -23` of `find "$PCGEN_REPO_DIR/data/pathfinder/paizo" -mindepth 2 -maxdepth 2 -type d`
  against the paths in `BOOK_DIRS`): 71 player_companion, 17 campaign_setting, 20 adventure_path, 1 gamemastery_cards.
  The 20 adventure paths keep their books one level down (46 `.pcc` files); the card deck is not a rule book. Sizes
  run from about 30 to 1307 `.lst` lines per folder (`cat <folder>/*.lst | wc -l`).
- **One book of STC-48 changed 1683 files outside its own corpus folder** (`git show --name-only` over the card's
  commits): 756 in its own folders under other roots (`data/sheet_rules/<book>`, grants, tables, catalog code);
  23 hand-edited registration lists (`BOOK_DIRS`, the `RuleSetId` variant, `pub mod` lines, catalog chain lists,
  generator bins); 17 files with pinned counts; 871 generated shared outputs (674 sheet-rule files of 33 other
  books, 190 `data/sheet_rules/_*`, 7 aggregate files); 16 other.
- **The sheet-rule converter has no per-book mode.** It loads every book as one tree and rewrites all of
  `data/sheet_rules`. A book's `.MOD` rows change other books' files. Some generators take one book
  (`ingest_spells <id>`, `ingest_race_traits <id>`, the two `gen_cache_*` with `--coordinates`,
  `book_inventory_producer.py --book <id>`); the gap-table and settle generators run the whole corpus.
- **How the app finds books:** sheet rules by a folder scan at run time; feats, spells, gap tables and rules tables
  through Rust code per book (enum variant, table statics, chain lists).
- **No command prints the books a book needs.** The code that reads it is private (`closure.rs`, `required_campaigns`).
- **No PF core-versus-pack branch exists in `rules_core` today.** Packs live only under the desktop `packs/` folder.
- 7 of the 51 held book folders have no `LICENSE.json`.

Biggest obstacles to "one agent per book, no shared file", in order: the whole-tree converter; the per-book Rust
registration; the pinned counts and aggregate generated files.

## Proposed shape (lead; shown to the operator 2026-12-22)

Three tracks, after the scout facts:

- **Track A, wide.** One agent per book (88 player and setting books, then 46 adventure path parts). A lane writes
  only the book's own data folder: records, license sort, counts against PCGen, the list of books it needs, its
  list file, its todo entries. No shared file.
- **Track B, one lane, beside track A.** The hand-edited registration lists are generated from the book folders'
  list files; the 51 held books get the same list file, so old and new books are read the same way. Pinned counts
  are produced by one command.
- **Track C, batches, one at a time.** Join about 10 books: generate the lists, run the converter once for the whole
  tree, run the count command once, one pull request check. Leftovers go on the todo list.

The first proposal, kept for the record:


- **Step 0, one lane, short.** Build the lane tool: one command that converts and checks one book and writes only that
  book's folder. Build the converter once and share the built tool, so a lane starts no compiler. Prove it on two
  books. Measure the time, memory and tokens of one book before the wide run.
- **Step 1, wide.** Every untouched book at once, one agent per book.
- **Step 2, batches.** Join about 10 books at a time, in the order books need each other, with one wide check per
  batch. What is not joined by the end stays as finished, checked data.

## Open questions

- **Q1. Which books?** Answered by ruling 5: all. Order inside the run: the lead batches by what books need from each other.
- **Q2. What is "done" for a lane?** Answered by ruling 4: bulk. Data in, counted, licensed, the lane's own check green; everything else is a todo entry.
- **OPEN Q3. Where do lanes run: this host, the cloud, or both?** Lead's pick: this host first with one shared built
  tool; measure two books; move overflow lanes to the cloud only if the measured load says so.
- **OPEN Q4.** Can the converter run for one book without rewriting the shared `data/sheet_rules/_*` files? Not
  tested. Step 0 proves it.
- **OPEN Q5.** Tool changes from the STC-48 retrospective (the test door leases from the broker; `--no-fail-fast` on
  the root job; the fixed list of quick checks; the found-card tool; receipt checks): which go into step 0?

## Cards already waiting for a next package

`CODEX-193`, `CODEX-150`, `CODEX-135`, `CODEX-101` (tag `next-package-intake`), `CODEX-178` (tag `STC-49-intake`).
The operator decides which move to STC-50.

## Operator direction, 2026-12-23 16:30 (during the run)

"we are hardly making a dent in our quota - we need to be throwing more at it!"
The lead reads it as: use more agents at the same time. It changes no earlier ruling. Record: decisions.md D-15.

## Operator ruling, 2026-12-23 16:50

Batches 2, 3 and 4 go in one pull request (the operator chose option 1 of 3). Record: decisions.md D-16.

## Operator direction, 2026-12-23 19:05

"Remember to use our test-broker". Record: decisions.md D-17.
- 2026-12-24 18:15 (operator, STC-50 run): batches 5 to 13 (93 books) go to `develop` in one pull request. Package decisions.md D-18.
