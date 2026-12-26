# Pull request: system/more-books into develop

Title: System lanes: three rulings of 2026-12-26 in the tools, 3 more parked books, 3 small defects fixed

## What it adds

Three operator rulings of 2026-12-26 are built into the system lane tools, each test first. The rulings let 15 books
out of the holds (`git diff -U0 origin/develop...HEAD -- 'docs/stc/system-lanes/*-status.md' | awk -F'|' '/^\+\|/ && $13 ~ /^ - *$/' | wc -l`). 3 of them are written and parked; 12 are left out at the flagged-name gate (below).

Books added, by system (`git diff --name-only --diff-filter=A origin/develop...HEAD -- data/pcgen-systems | awk -F/ '{print $3"/"$5}' | sort -u`):

- 35e: 35e_shadmar, 25 records (`find data/pcgen-systems/35e/corpus/35e_shadmar -mindepth 2 -name '*.json' | wc -l`).
- 5e: 5e_universal_rules, 176 records, the first 5e folder (same command, its folder).
- spycraft: spycraft_book, 1296 records, the first spycraft folder (same command, its folder).

All parked books now:
195 folders in 10 systems (`git ls-files data/pcgen-systems | awk -F/ '{print $3"/"$5}' | sort -u | wc -l`;
`git ls-tree -d --name-only HEAD data/pcgen-systems/ | wc -l`). No rules engine reads them and no build ships them
(`git grep -n pcgen-systems -- apps crates .github scripts/verify.sh` prints nothing).

Six parked books are made again for the small defects. Each commit holds only what the defect changes.

## Tool changes

- The by-permission sentence (M1). A `.pcc` line that says the book is printed under the open licences "by permission"
  of the system's publisher no longer holds the book. The ordinary licence sentences beside it in that line hold
  nothing either. `ISLICENSED:YES`, a permission mail, a use policy and a needed held book still hold. One real line
  has the shape; one book changed state. (`scripts/book_lane.py`: `OPEN_BY_PERMISSION`,
  `ORDINARY_LICENCE_SENTENCES`, `open_by_permission_line`.)
- The 5e helper book (M2). A book on a one-entry list, with no licence line, needed by an open book, takes that
  book's licence fields. Its `LICENSE.json` says so in `licence_from`. (`scripts/system_lane.py`:
  `LICENCE_FROM_NEEDING_BOOK`, `licence_source`, `has_licence_line`; `scripts/book_lane.py`: the run and `relicense`.)
- The `pi_review` books (M3). A marked name that is also a rules word no longer holds the book. The name stays hidden
  in its own record only. `book.json` keeps `pi_review` `needed` and a note with the ruling. A `LICENSE:` line that
  claims names still holds.
- Small defects (M5). (a) Two 3e elf player races are races, not monsters (`book_inventory_producer.is_monster_race_row`).
  (b) The PCGen conversion line of an OGL text file is a Section 15 entry (`system_lane.S15_CONVERSION`). (c) A race
  `.MOD` row of a monster is filed in `monster_mod/` (`book_lane.race_mod_kind`).
- Tests: `OpenLicenceByPermission`, `LicenceFromTheNeedingBook`, `PiReviewBooksComeIn`, `SmallDefectsM5` in
  `scripts/tests/test_system_lane.py`. Two old tests pinned the state the rulings change; they now pin the ruled state.
  No test file added.

## Checks and results

- Name guard over the diff: `git diff origin/develop...HEAD | python3 scripts/name_term_guard.py --scan-stdin --token-shapes`: 0 hits.
  Commit messages and the path list: 0 hits. Each commit as the pre-push hook reads it: 0 refused.
- Package name guard: `python3 scripts/package_name_guard.py --baseline scripts/package_name_guard_baseline.json`: exit 0, baseline unchanged.
- Longest path: 240, develop's own; under `data/pcgen-systems` 200
  (`git ls-tree -r --name-only HEAD | awk '{print length($0)}' | sort -rn | head -1`).
- `git diff --stat origin/develop...HEAD -- data/corpus`: empty. Pathfinder and Starfinder books untouched.
- Flagged-name check (`scripts/tests/test_system_lane_no_protected_names.py` functions) over `docs/stc/system-lanes/`
  and every added or renamed data file: 0 hits.
- Unit tests of the changed files (seven test files, pinned PCGen, `book_lane_data` on PATH; the command is in `docs/stc/system-lanes/more-books-receipt.md` M6): 221 passed.
- `cargo check -p codex-ingest`: exit 0. No Rust file changed.
- `python3 scripts/test_inventory.py check`: ok.
- `scripts/verify.sh --local --only` `name-terms`, `test-inventory`, `package-name-guard`, `package-name-guard-selftest`,
  `doc-links`: each PASS.

## Books still out, and why

- Left out at the flagged-name gate, 12 books (`awk -F'\t' 'NR>1{print $1}' docs/stc/system-lanes/more-books-left-out.tsv | sort -u | wc -l`): 35e_dragons, 35e_evil, 35e_gods, 35e_undead, 35e_questionloyalty,
  35e_midnight35, 3e_dragons, 3e_evil, 3e_gods, 3e_undead, spycraft_shadowforce_archer,
  5e_system_reference_document_5_0. The check finds names that other books flag and these books ship unflagged.
  The hits by path hash: `docs/stc/system-lanes/more-books-left-out.tsv`. The SRD 5 book also has name guard hits.
  This needs an operator ruling (README open question 1).
- Still held by a second reason, 4 of the 16 `pi_review` books (`grep -E '^\| (35e_itck|3e_hallowedmight|modern_moderndispatch075|35e_forgedmagic) ' docs/stc/system-lanes/*-status.md`): 35e_itck, 3e_hallowedmight and
  modern_moderndispatch075 (their own permission sentence), 35e_forgedmagic (it needs a book with `ISLICENSED:YES`).
- The private-deal books (ruling R4): 69 rows in the `<S>-private-repo.tsv` lists
  (`for S in 35e 3e modern fantasy_craft; do awk 'NR>3' docs/stc/system-lanes/$S-private-repo.tsv | wc -l; done`); none is written here.

## What was not checked

- The slow tier, the full suite and the release check were not run. The PR check is the gate.
- The left-out books were run but not reviewed record by record.
- The new rules are proved on the pinned PCGen data and on invented lines only.
- One sentence the by-permission rule reads as ordinary limits use of the book's closed portions. It is named in
  `docs/stc/system-lanes/more-books-receipt.md` M1 for the operator to confirm.

Receipts: `docs/stc/system-lanes/more-books-receipt.md`, `docs/stc/system-lanes/more-books-progress.md`.
