# CODEX-127 cycle receipt: inventory producer keeps the books already in the file

Card ID: CODEX-127 (found in E1.2, CODEX-19)

Status: complete (attempt 3 closes the B1 `--check` acceptance on the 12 added books; attempt 1 code at `f96f2f7ec7`, attempt 2 at `857239ca47`).

## Fix
- Attempt 1, `f96f2f7ec7`: `scripts/book_inventory_producer.py` writes the books already in `--out` plus the `--book` arguments (`books_to_write`); `--replace` keeps the old meaning (only the asked books). `--check` still remakes the file for its own books. B1 in `epic-breakdown.md` says the command adds the book.
- Attempt 2, new `books_in_file`: a file given as `--out` that is not an inventory (bad JSON, no `books`, a book without `id`) is refused with exit 1 (`Refused`), not a traceback. Before, `books_to_write` and `--check` did `json.load(...)["books"]` and `b["id"]` bare, so `JSONDecodeError`/`KeyError` escaped `main()` (which caught only `Refused` and `OSError`) and the docstring's exit codes did not hold. `--check` uses the same helper.

## Test first
- `test_asked_books_are_added_to_the_books_already_in_the_file_unless_replace` (attempt 1): red `AttributeError: books_to_write`, green after.
- `test_a_file_that_is_not_an_inventory_is_refused_not_a_traceback` (attempt 2): red before the change, `AttributeError: module 'book_inventory_producer' has no attribute 'books_in_file'`, `FAILED (errors=1)`, 13 tests. Green after: `python3 -m unittest scripts/tests/test_book_inventory_producer.py` -> `Ran 13 tests in 0.052s` / `OK`.

## Picker (`python3 scripts/affected_tests.py --base origin/tranche-48`, base `f96f2f7ec7`)
```
2 changed files; 1 test files picked
run now:
  python script tests:
    python3 -m unittest scripts/tests/test_book_inventory_producer.py
why: scripts/book_inventory_producer.py: rule 4 script: named by 1 tests, 0 stages
     scripts/tests/test_book_inventory_producer.py: rule 1 test file: a python test
```
No slow tier, no cargo run (no Rust file changed); the PR check is the gate.

## B1 acceptance evidence (attempt 3, oracle present)
Oracle: `scripts/fetch-pcgen-oracle.sh --check` -> `pcgen-oracle: OK 7f818006e371188e5717fd18d74d18a420747fc6 /home/ubuntu/workspace/repos/pcgen`; `export PCGEN_CORPUS_ROOT=/home/ubuntu/workspace/repos/pcgen/data PCGEN_REPO_DIR=/home/ubuntu/workspace/repos/pcgen` (attempt 2 had these unset, hence NO ORACLE).
- `python3 scripts/book_inventory_producer.py --check --out docs/work-inventory.pathfinder-1e-added.json` -> `OK docs/work-inventory.pathfinder-1e-added.json books=12`, exit 0 (the B1 acceptance, on the 12 books of the file; `python3 -c "import json;print(len(json.load(open('docs/work-inventory.pathfinder-1e-added.json'))['books']))"` -> 12).
- Real producer run of the fix, on a scratch copy of the file: `python3 scripts/book_inventory_producer.py --book animal_archive --out <copy>` -> `wrote <copy> books=12 units=4040`; `cmp <copy> docs/work-inventory.pathfinder-1e-added.json` -> identical. One `--book` no longer drops the other 11, and the output is byte-identical to the landed file. Run from the tree at `857239ca47`; no tracked file changed (`git status --porcelain` empty).

## Section 6 audits (diff `origin/tranche-48` vs the tree, attempt 2 files)
1. Bundle tags: `git diff origin/tranche-48...HEAD | grep -cE '^\+.*\b(sd[0-9]+_|SD[0-9]+_|Sd[0-9]+|t_[0-9a-f]{8,})\b'` -> `0`.
2. No-stub: `git diff origin/tranche-48 -- scripts | grep -ciE '^\+.*(STUB|MOCK|placeholder|not yet implemented|todo|fixme|hack)'` -> `0`.
3. Name guard: `git diff origin/tranche-48 | python3 scripts/name_term_guard.py --scan-stdin` -> `name-terms: stdin 58 lines, 0 hits`, exit 0.
Test inventory: no test file added or moved (a test added to an existing file).

## Section 7 rows
- **YouTrack:** CODEX-127 State Done, totalComments 4 (the fourth, `Attempt 2 landed ... 857239ca47`, 2026-12-17 03:36:05), read back with `mcp__youtrack__get_issue CODEX-127` during attempt 3 on 2026-12-16 (tool clock; the card's own times read 2026-12-17); a comment for attempt 3 follows this read, so the count is then 5; still carries `todd-review`, which the operator removes.
- **Found cards:** none.
- **Build scope:** attempt 1 `f96f2f7ec7` on base `1d81c91278`-era `origin/tranche-48`; attempt 2 on `f96f2f7ec7`; landed SHAs in `git log --grep 'CODEX-127' origin/tranche-48`.
- **Does not cover:** (1) `--check` and one `--book` run were made against the oracle for the 12 added books (above); only the `animal_archive` single-book path was run, not each of the 12. (2) `--check` on a corrupt file is refused in `books_in_file` after the oracle lookup, so without an oracle it prints NO ORACLE first (exit 1 either way); only the helper is unit-tested. (3) A well-formed file whose `id` values are not table books is refused later by `produce`, unchanged and not re-tested here.
