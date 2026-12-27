# The fifth edition rules book lane: progress (branch system/5e-rules-book)

Book: 5e_system_reference_document_5_0. Operator ruling 2026-12-27 (option A): allow the exact files of this book
that hold guard hashes 8d239f1b and b751bfb6. Cut from `origin/system/more-books` at 61128a576c. No guarded word and
no name PCGen flags is written here; hashes only. Pinned PCGen: `scripts/fetch-pcgen-oracle.sh --dest <dir>`
(OK 7f818006e3), plus `git sparse-checkout add data/5e system/gameModes` in that checkout. `book_lane_data` built
with `cargo build --locked --release -p codex-ingest --bin book_lane_data` (this box has no mold: the linker was set
to lld by `CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS` for the local build only, no repo change).

- Q1: done. No hold reason: `book_lane.hold_reason(<corpus>, <pcc>)` gives None, `book_lane.hold_rules` gives [].
  No `ISLICENSED` line (`grep -c ISLICENSED <its .pcc>`: 0) and no `LICENSE:` line. Licence lines of the `.pcc`
  (`grep -n -E '^(COPYRIGHT|INFOTEXT|ISLICENSED|LICENSE|#INFOTEXT)' <its .pcc>`), field by field:
  - `ISLICENSED`: none. `LICENSE`: none.
  - `COPYRIGHT` (line 18): `Copyright 2016, Wizards of the Coast, Inc.`
  - `COPYRIGHT` (line 19): `System Reference Document 5.0 Copyright 2016, Wizards of the Coast, Inc.; Authors Mike
    Mearls, Jeremy Crawford, Chris Perkins, Rodney Thompson, Peter Lee, James Wyatt, Robert J. Schwalb, Bruce R.
    Cordell, Chris Sims, and Steve Townshend, based on original material by E. Gary Gygax and Dave Arneson.`
  - `COPYRIGHT` (line 20): `PCGen dataset conversion for "System Reference Document 5.0" Copyright 2016, PCGen Data
    team (Including, but not limited to Andrew "Legacyking" Maitland, Wemes, Quonic, NGuill, Bahamut Dragon, Paul
    "Nylanfs" Grosse)`
  - `#INFOTEXT` (line 22, a comment): `OGL.txt`. `INFOTEXT` (line 23): one sentence that names the book as the basic
    rules of the fifth edition (not copied: it holds a short product name). `INFOTEXT` (line 68): `Supports 6.06.00`.
  These are the same three COPYRIGHT lines that 5e_universal_rules already carries in its `LICENSE.json`
  `section_15`. The repo name guard over these lines: `name-terms: stdin 13 lines, 0 hits`.
  Lane tool: `python3 scripts/book_lane.py run --id 5e_system_reference_document_5_0 --pcgen-path
  5e/wizards_of_the_coast/srd5/_system_reference_document_5.0.pcc` wrote the folder (not committed, see Q2).
  Records 3172 (`find data/pcgen-systems/5e/corpus/5e_system_reference_document_5_0 -mindepth 2 -name '*.json' | wc -l`),
  3174 files (`find <folder> -type f | wc -l`), longest path 147 (`find <folder> -type f | awk '{print length($0)}' | sort -rn | head -1`).
  Check yellow, exit 0, 14 todo lines (`python3 scripts/book_lane.py check --id 5e_system_reference_document_5_0`).
  Book gate: `python3 scripts/book_lane.py gate --id 5e_system_reference_document_5_0`: exit 0,
  `gate 0 hit(s), 0 kept rules word use(s) (0 word(s))`. The part 1 report counted 46 lines of the old check for
  this book; the right gate gives 0 hits.
- Q2: stopped. The repo name guard hits with two OTHER hashes, not in this book. With the book staged:
  `(git diff origin/develop...HEAD; git diff --cached) | python3 scripts/name_term_guard.py --scan-stdin --token-shapes`:
  exit 1, `stdin 6110812 lines, 103 hits`; by hash (`grep -o 'hash [0-9a-f]*' <out> | sort | uniq -c`):
  8d239f1b 99, b751bfb6 2, a8266cc0 1, 1e6b41f0 1. The two other hits are already on the base branch, without
  the book: `git diff origin/develop...HEAD | python3 scripts/name_term_guard.py --scan-stdin --token-shapes` at
  HEAD = `origin/system/more-books` 61128a576c gives exit 1, `stdin 5891747 lines, 2 hits` (a8266cc0 1,
  1e6b41f0 1). Both stand in one file, `docs/stc/stc-50-remaining-pf-books-in-lanes/artifacts/joins/big-join.md`
  (found by mapping each hit line to its `diff --git` line), a receipt of the stc-50 big join that is in
  `system/more-books` and not in `origin/develop` (`git diff --stat origin/develop...HEAD -- <that file>`: 1232
  insertions; last commit on it 1e4c2e9fc9, 2026-12-25). `origin/develop` is 4bdd36822f, the merge base. So
  the Q2 gate cannot exit 0 on this branch, and the brief says to stop on any other hash. Neither that file nor
  the allow list was changed.
  What was found for this book, ready for when the gate can pass: the book's own diff (`git diff --cached` of the
  folder) gives `stdin 219065 lines, 101 hits`, 8d239f1b 99 and b751bfb6 2, no other hash; its path list
  (`git diff --cached --name-only | python3 scripts/name_term_guard.py --scan-stdin --plain`) gives
  `stdin 3174 lines, 22 hits`, all 8d239f1b. Files with a hit: 24 by content (each hit line mapped to its
  `diff --git` line, `sort -u | wc -l`), 22 by name (`name_term_guard.line_hits` on each path), every name file
  also in the content set: 24 allow entries would be added. None was added.
- Q3: not started (the book is not committed; the folder was left untracked in the run's tree only).
- Q4: not started (README open question 1, `more-books-left-out.tsv` and the status table unchanged; no pull
  request text written).

Needed to go on: an operator ruling on the two hits of a8266cc0 and 1e6b41f0 in the stc-50 big join receipt on
`system/more-books` (fix that receipt on its own branch, or say this lane may gate on
`origin/system/more-books...HEAD` instead of `origin/develop...HEAD`).

5E RULES BOOK LANE: STOPPED AT Q2
