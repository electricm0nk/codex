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
- Q2, first run (corrected 2026-12-27): it stopped, and the stop was false. The clone's `origin/develop` was old
  (4bdd36822f, the merge base of that clone); the real develop head was newer and already held the stc-50 big join
  receipt that gave the two other hashes (a8266cc0 1, 1e6b41f0 1). Fetched again: `git fetch origin develop
  system/more-books`, `git rev-parse --short origin/develop`: 1c8e757dc9; `git merge-base --is-ancestor 4bdd36822f
  origin/develop`: exit 0. With it, `git diff origin/develop...HEAD | python3 scripts/name_term_guard.py --scan-stdin
  --token-shapes` at a541271690 (no book): exit 0, `stdin 385761 lines, 0 hits`. No other hash in this lane.
- Q2: done (second run, 2026-12-27). Lane tool run again (command of Q1; `book_lane_data` built to
  `$HOME/cargo-target/5e-rules-book`): exit 0, records 3172, files 3174, longest path 147 (commands of Q1). The
  book's staged diff through the guard (`git diff --cached | python3 scripts/name_term_guard.py --scan-stdin
  --token-shapes`): exit 1, `stdin 219065 lines, 101 hits`, by hash (`grep -o 'hash [0-9a-f]*' <out> | sort | uniq -c`)
  8d239f1b 99, b751bfb6 2, no other hash. Files: 24 by content (each `FAIL` line number mapped to its `diff --git`
  line, `sort -u | wc -l`), 22 by name (`name_term_guard.line_hits` on each staged path; `git diff --cached
  --name-only | python3 scripts/name_term_guard.py --scan-stdin --plain`: `stdin 3174 lines, 22 hits`), every name
  file in the content set (`comm -23 <names> <content> | wc -l`: 0), so 24. `book.json` and `LICENSE.json` hold no
  hit (`python3 scripts/name_term_guard.py --scan-stdin --plain < <file>`: 0 hits each): the lane tool does not
  write the `INFOTEXT` product name in a guarded form. Each file exists (`test -f`). Their SHA-256 path hashes were
  added to `scripts/name_term_allowed_path_hashes.txt` under one comment line (ruling 2026-12-27, option A, this one
  book): 24 entries (`awk '/^#.*2026-12-27/{f=1;next} /^#/{f=0} f' scripts/name_term_allowed_path_hashes.txt | wc -l`),
  102 in all (`grep -c -v '^#' scripts/name_term_allowed_path_hashes.txt`; it was 78). Gates with the book staged:
  `(git diff origin/system/more-books...HEAD; git diff --cached) | python3 scripts/name_term_guard.py --scan-stdin
  --token-shapes`: exit 0, `stdin 219163 lines, 0 hits`; the same with `origin/develop...HEAD`: exit 0,
  `stdin 604859 lines, 0 hits`. Commit 9a56f947b8 (allow file only).
- Q3: done. Book committed (2afa0c036f) and pushed. A second run with the whole pinned PCGen `data` tree (needed by
  test_system_lane) changed only the `ingested_at` stamp (`git diff -U0 | grep -E '^[+-] ' | grep -v -c
  '"ingested_at"'`: 0) and was put back. After the push: book gate exit 0, `gate 0 hit(s), 0 kept rules word use(s)
  (0 word(s))`; both guard gates of Q2 on the committed diff: exit 0, 0 hits. 5e_universal_rules `LICENSE.json`
  `licence_from.book` is 5e_system_reference_document_5_0, a folder now in the repo
  (`ls -d data/pcgen-systems/5e/corpus/*/`: both books). Lane check (with `book_lane_data` on PATH): yellow, exit 0,
  14 todo lines; without it on PATH the check says red, which is why the status table of the first run said red.
- Q4: done. `more-books-left-out.tsv`: a column `written`; the book's 13 rows have reason `-` and `written
  2026-12-27 (...)`, every other row `-` (the file holds only this book's rows); left out now 0
  (`awk -F'\t' 'NR>1 && $2!="-"{print $1}' docs/stc/system-lanes/more-books-left-out.tsv | sort -u | wc -l`).
  Status: `python3 scripts/system_lane_status.py 5e` gives `folders on branch 0; ... left out 0; check yellow 2;
  check red 0; records 3347` (no `origin/system/5e` branch); the table is written with `--branch
  system/5e-rules-book`, as part 2 used `--branch system/more-books`: `folders on branch 2; done 2; held 0; left out 0;
  check yellow 2; check red 0; records 3347` (`grep '^Totals' docs/stc/system-lanes/5e-status.md`). The status record
  count is 3171 for the book (`book_lane.records`), one less than the `find` count of 3172. README: open question 1
  moved to 'Decided rulings' (2026-12-27, option A); the former question 2 is now 1; totals row 5e `2 2 0 0 3347`,
  all row `299 207 77 0 71723` (the all-row command of the README). Pull request text:
  `5e-rules-book-pull-request.md`.
- Checks: package name guard PASS, baseline unchanged; `python3 scripts/test_inventory.py check`: ok, 1457 = 1457;
  `git diff --stat origin/system/more-books...HEAD -- data/corpus apps .github Cargo.toml Cargo.lock crates`: empty;
  paths over 200 characters under `data/pcgen-systems`: 0; only this book changed under `data/pcgen-systems`.
  Unit tests (rule 10): test_name_term_guard 24 passed, test_book_lane 25 passed, test_system_lane 139 passed and
  3 skipped, test_system_lane_no_protected_names 3 passed, test_system_lane_trial 2 passed. test_system_lane's
  `SmallSystemEntries.test_the_real_books` failed first on a sparse PCGen checkout (it reads every small system's
  data) and failed the same at a541271690 without the book; with `git sparse-checkout add data` it passed.

5E RULES BOOK LANE: DONE
