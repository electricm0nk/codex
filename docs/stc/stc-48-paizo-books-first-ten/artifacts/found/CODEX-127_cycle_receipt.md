# CODEX-127 cycle receipt: inventory producer keeps the books already in the file

Status: complete.

Fix: `scripts/book_inventory_producer.py` now writes the books already in `--out` plus the `--book` arguments
(`books_to_write`); `--replace` keeps the old meaning (only the asked books). `--check` is unchanged (it remakes the file for its own books).
B1 text in `epic-breakdown.md` names that the command adds the book.

Test first: `test_asked_books_are_added_to_the_books_already_in_the_file_unless_replace` in
`scripts/tests/test_book_inventory_producer.py`. Red before the change (`python3 -m unittest scripts/tests/test_book_inventory_producer.py`: 1 error, AttributeError `books_to_write`), green after (12 tests OK).

Picker (`python3 scripts/affected_tests.py --base origin/tranche-48`): 3 changed files; run now only
`python3 -m unittest scripts/tests/test_book_inventory_producer.py`; slow tier left to the PR check.

Not covered: a real run against the oracle corpus (no corpus run; the unit test covers the book-list choice only, `produce` is unchanged).
Audit: no stubs; no new test file (test inventory unchanged).
