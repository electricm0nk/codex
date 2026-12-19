# CODEX-172 cycle receipt

Card: test_fast_linker failed on pack-key-tests.yml (mold in the apt list).
Result: already fixed on origin/tranche-48 by found CODEX-189 (commit d62f0e56b8, "matrix job guard": the test skips steps guarded by `runner.os == 'Linux'`). No code change in this card.

## Evidence (head 811b1bb408)
- `python3 -m unittest scripts/tests/test_fast_linker.py` -> Ran 4 tests, OK.
- `git log --oneline -3 -- scripts/tests/test_fast_linker.py .github/workflows/pack-key-tests.yml` -> d62f0e56b8 is the latest touch of the test.
- `python3 scripts/affected_tests.py --base origin/tranche-48` -> "0 changed files; 0 test files picked; run now: nothing".
- Files written by this card: this receipt and the progress.md cycle log line only.
- Not covered: the CI run of the workflow itself (pull request check).
- YouTrack: CODEX-172 set Done (state read back in the card comment below).
