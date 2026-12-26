# Pull request: system/more-books into develop

Title: System lanes: the rulings of 2026-12-25 and 2026-12-26 in the tools, 14 more parked books, 6 small defects fixed

Not opened by the lane; this is the text for it. Both parts of the more books lane are on the branch
(`more-books-progress.md`, its part 1 and its `## Part 2`).

## What it adds

Four operator rulings are built into the system lane tools, each test first: the by-permission sentence, the 5e
helper book and the `pi_review` books (all 2026-12-26, part 1), and ruling R1 of 2026-12-25 on names another book
flags (part 2): "if the names were already in pcgen, then we should assume it's ok." 14 books are added and parked.

Books added, by system (`git diff --name-only --diff-filter=A origin/develop...HEAD -- data/pcgen-systems | awk -F/ '{print $3"/"$5}' | sort -u`;
records of each: `find data/pcgen-systems/<S>/corpus/<id> -mindepth 2 -name '*.json' | wc -l`):

- 35e, 7 books, 3016 records: 35e_shadmar 25, 35e_dragons 147, 35e_evil 244, 35e_gods 296, 35e_undead 172,
  35e_questionloyalty 123, 35e_midnight35 2009.
- 3e, 4 books, 885 records: 3e_dragons 146, 3e_evil 272, 3e_gods 295, 3e_undead 172.
- spycraft, 2 books, 1640 records: spycraft_book 1296, spycraft_shadowforce_archer 344 (the first spycraft folders).
- 5e, 1 book, 176 records: 5e_universal_rules (the first 5e folder).

Every added book: no hold reason and no `ISLICENSED:YES`; check yellow (`python3 scripts/book_lane.py check --id <id>`),
none red.

Seven parked books are made again for the small defects (`git diff --name-only --diff-filter=MR origin/develop...HEAD -- data/pcgen-systems | awk -F/ '{print $5}' | sort -u`):
3e_seafarers, 3e_srdmonsters, 35e_curses, 35e_sherwood, modern_pulpfantasy, 35e_murchadslegacy_campaign (part 1),
darwins_world_2_dw2_terrors (part 2, its `LICENSE.json`). Each commit holds only what the defect changes; files
whose only change was the `ingested_at` stamp of the rerun were put back.

All parked books now: 206 folders in 10 systems, 68552 records
(`git ls-files data/pcgen-systems | awk -F/ '{print $3"/"$5}' | sort -u | wc -l`; `git ls-tree -d --name-only HEAD data/pcgen-systems/ | wc -l`;
the records from the totals lines, command in `README.md`). No rules engine reads them and no build ships them
(`git grep -n pcgen-systems -- apps crates .github scripts/verify.sh` prints nothing).

## Tool changes

Part 1:

- The by-permission sentence (M1). A `.pcc` line that says the book is printed under the open licences "by
  permission" of the system's publisher no longer holds the book, nor do the ordinary licence sentences beside it
  (`book_lane.OPEN_BY_PERMISSION`, `ORDINARY_LICENCE_SENTENCES`, `open_by_permission_line`).
- The 5e helper book (M2). A book on a one-entry list, with no licence line, needed by an open book, takes that
  book's licence fields; `LICENSE.json` says so in `licence_from` (`system_lane.LICENCE_FROM_NEEDING_BOOK`,
  `licence_source`, `has_licence_line`).
- The `pi_review` books (M3). A marked name that is also a rules word no longer holds the book; it is hidden in its
  own record only; `book.json` keeps `pi_review` `needed` and a note.
- Small defects (M5): two 3e elf races are races (`book_inventory_producer.is_monster_race_row`); the PCGen
  conversion line of an OGL text is a Section 15 entry (`system_lane.S15_CONVERSION`); a race `.MOD` row of a monster
  is filed in `monster_mod/` (`book_lane.race_mod_kind`).

Part 2:

- The book gate (P1, ruling R1). `python3 scripts/book_lane.py gate --id <id>` (`book_lane.own_flag_gate`,
  `name_hash`): the names the book's own files flag `NAMEISPI:YES` stand in no record name, key, description, record
  key or file name of the book (also with `s`, `es`, `'s`); a flagged rules word (M3) is a hit only in the records its
  own rows make and is counted by hash elsewhere. It prints path and name hashes only and exits 1 on a hit. It
  replaces the gate part 1 ran over book folders (the tool-file check of
  `scripts/tests/test_system_lane_no_protected_names.py`), which stays a gate for tool files, tests, docs and receipts.
- `book.json` gives flagged rules words by count and 8-hex hash, not in clear text (P3): `license.pi_rules_words_count`,
  `license.pi_rules_word_hashes`, and the todo entry.
- Mac Roman text files and the Product Identity designation (P4): `system_lane.decode` reads a file whose only high
  bytes are Mac Roman dashes and quotes as Mac Roman; `book_lane.designation_lines`, `book_notice` carry a `.pcc`
  designation of Product Identity in `LICENSE.json` `notice`, the book's own flagged names hidden (35e_shadmar).
- The COPYRIGHT todo entries name the `.pcc` that supplies the licence (P5; 5e_universal_rules).
- The status table shows why a book is left out, in a new `left out` column read from `more-books-left-out.tsv`, and
  such a book is no work-list line (P6, `system_lane_status.left_out`).
- Tests, all in `scripts/tests/test_system_lane.py`, each red before its change: part 1 `OpenLicenceByPermission`,
  `LicenceFromTheNeedingBook`, `PiReviewBooksComeIn`, `SmallDefectsM5`; part 2 `OwnFlagGateP1` (3), `ShadmarFixesP4`
  (3), `StatusLeftOutReason` (1), and `RulesWordsStayInTokens` and the real-helper test of
  `LicenceFromTheNeedingBook` moved to the new state. No test file added.

## Checks and results (on the head with these docs)

- Repo name guard over the diff: `git diff origin/develop...HEAD | python3 scripts/name_term_guard.py --scan-stdin --token-shapes`:
  exit 0, 0 hits. Commit messages (`git log --format=medium origin/develop..HEAD | python3 scripts/name_term_guard.py --scan-stdin --plain`)
  and the path list (`git diff --name-only origin/develop...HEAD | ... --plain`): 0 hits. Each commit as the pre-push hook reads it
  (`git show --format=medium --first-parent -m <c>` over `git rev-list origin/develop..HEAD`): 0 refused. No allow entry added.
- Package name guard: `python3 scripts/package_name_guard.py --baseline scripts/package_name_guard_baseline.json`: PASS,
  baseline unchanged (`git diff --name-only origin/develop...HEAD -- scripts/package_name_guard_baseline.json` empty).
- Test inventory: `python3 scripts/test_inventory.py check`: `ok: 1457 units = 1457 inventory rows`.
- Longest path: 240 on the branch, develop's own (`git ls-tree -r --name-only HEAD | awk '{print length($0)}' | sort -rn | head -1`);
  under `data/pcgen-systems` 200, develop's own; the longest added path 196
  (`git diff --name-only --diff-filter=AR origin/develop...HEAD | awk '{print length($0)}' | sort -rn | head -1`).
- Scope: `git diff --stat origin/develop...HEAD -- data/corpus apps .github Cargo.toml Cargo.lock` is empty. No Rust
  file changed (`git diff --name-only origin/develop...HEAD -- '*.rs'` empty).
- Book gate over the 14 added books (`python3 scripts/book_lane.py gate --id <id>`): 0 hits each. Kept rules-word
  uses, by book: 35e_evil 31 (3 words), 35e_undead 74 (1), 35e_midnight35 29 (1), 35e_questionloyalty 5 (1),
  3e_evil 31 (3), 3e_undead 74 (1), spycraft_book 4 (1), spycraft_shadowforce_archer 4 (2), the other 6 books 0.
- The tool-file flagged-name check (`protected_names`, `hits`) over the 80 files of `docs/stc/system-lanes/`: 0 hits;
  over the tool files (`python3 -m pytest -q scripts/tests/test_system_lane_no_protected_names.py`): passed.
- Unit tests (pinned PCGen, `book_lane_data` on PATH): `python3 -m pytest -q scripts/tests/test_system_lane.py
  scripts/tests/test_system_records.py scripts/tests/test_book_lane.py scripts/tests/test_system_lane_trial.py
  scripts/tests/test_book_inventory_producer.py scripts/tests/test_system_lane_no_protected_names.py
  scripts/tests/test_name_term_guard.py`: 228 passed (221 of part 1 and the 7 new ones).
- `scripts/verify.sh --local --only` `name-terms`, `test-inventory`, `package-name-guard`, `package-name-guard-selftest`,
  `doc-links`: each exit 0.

What the book gate covers and what it does not: it reads the flags of the book's own files only (its `.pcc` file
lines), so a name only a needed book, or any other book, flags is no hit (ruling R1); the run itself still hides the
flags of a needed book, so the gate is the weaker of the two there. It reads the record's name, key, description,
record key and every file and folder name; it does not read tokens (`raw_tokens`, where ruling M3 keeps rules words),
`book.json` or `LICENSE.json`. It matches whole words in the lane's `_norm` form (case ignored, marks as breaks, the
plural endings); a flagged name glued inside a longer word is not its matter (the run's glued redaction and the
check's own Product Identity gate read that). It does not read names that no row flags.

## Books still held or left out, and why

- Left out, 1 book: 5e_system_reference_document_5_0 (`awk -F'\t' 'NR>1{print $1}' docs/stc/system-lanes/more-books-left-out.tsv | sort -u`).
  No hold reason, but a run of it makes the repo name guard hit: 2 guard hashes, 8d239f1b 121 uses and b751bfb6 2
  uses, in record names, keys, descriptions, tokens and 22 file names, none in a licence line
  (`more-books-left-out.tsv`, by hash, field and count). As far as the context shows both are ordinary words of the
  rules (a class feature name, and two neighbouring words the guard joins), not product or company names. It waits
  for an operator ruling (README open question 1). Its reason shows in `5e-status.md`.
- Still held by a second reason, 4 of the 16 `pi_review` books (`grep -E '^\| (35e_itck|3e_hallowedmight|modern_moderndispatch075|35e_forgedmagic) ' docs/stc/system-lanes/*-status.md`):
  35e_itck, 3e_hallowedmight and modern_moderndispatch075 (their own permission sentence), 35e_forgedmagic (it needs a
  book with `ISLICENSED:YES`).
- The private-deal books (ruling R4): 69 rows in the `<S>-private-repo.tsv` lists
  (`for S in 35e 3e modern fantasy_craft; do awk 'NR>3' docs/stc/system-lanes/$S-private-repo.tsv | wc -l; done`); none is written here.
- Held in all: 77 (the totals lines, command in `README.md`).

## What was not checked

- The slow tier, the full suite and the release check were not run (AGENTS.md rule 10); the PR check is the gate.
- `cargo check` was not run in part 2: no Rust file changed. The lane's Rust helper was built to run the books.
- The added books were not reviewed record by record. Names that no row flags are kept as shipped (ruling R1); no
  one has read them for product names.
- The Mac Roman rule is proved on invented bytes and on the 6 such text files of the pinned data (a scratch count: `system_lane.is_mac_roman` over every non UTF-8 `.txt`, `.lst`, `.pcc` of the 11 systems); a Mac Roman file
  with accented letters (bytes outside 0xD0-0xD5) is still read as Windows-1252.
- The brief's replacement-character check (`git grep -l $'\xef\xbf\xbd' HEAD -- data/pcgen-systems '*LICENSE.json' | wc -l`)
  gives 0; the wrong character was U+00D5, found by `git grep -l -E 'Õ|Ò|Ó' <head> -- 'data/pcgen-systems/*LICENSE.json'`
  (2 before, 0 after). Other misread characters of that kind were not searched for.
- One sentence the by-permission rule reads as ordinary limits use of the book's closed portions; it is named in
  `docs/stc/system-lanes/more-books-receipt.md` M1 for the operator to confirm.

Receipts: `docs/stc/system-lanes/more-books-receipt.md` (part 1), `docs/stc/system-lanes/more-books-progress.md`
(both parts), `docs/stc/system-lanes/more-books-left-out.tsv`.
