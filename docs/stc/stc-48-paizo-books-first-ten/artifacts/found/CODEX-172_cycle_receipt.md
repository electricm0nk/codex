# CODEX-172 cycle receipt

- **Card ID:** CODEX-172
- **Status:** complete
- **Objective:** `test_fast_linker` failed on `pack-key-tests.yml` (job `pack-tests` installs `mold`). The card offers two ways out: (a) the test must know the workflow's Linux job, or (b) the workflow must not install mold.
- **Option taken:** (a). Already landed by found CODEX-189 (commit d62f0e56b8): the test skips steps guarded by `runner.os == 'Linux'` on the non-Linux matrix jobs. Option (b) was NOT taken: `.github/workflows/pack-key-tests.yml` still installs mold in the step "Install Linux build dependencies" (`if: runner.os == 'Linux'`, `sudo apt-get install -y ... patchelf mold`). The guard is the fix, not a removal. No code change in this card.
- **Acceptance line:** the card (a found card, no row in `epic-breakdown.md`; its progress.md line 212 says only "Task, on the board, no owner") has no command of its own. Its failing evidence names this command, so it is the acceptance line: `python3 -m unittest scripts/tests/test_fast_linker.py` must pass.
- **Build scope with SHA:** python unit module only, run locally in the worktree `.worktrees/stc48-found-CODEX-172`, whose HEAD is `eae9616faa` = `origin/tranche-48` at run time (`git rev-parse --short HEAD`; `git rev-parse --short origin/tranche-48` -> same). No cargo build; no CARGO_TARGET_DIR used.
- **Row-count output (2026-12-18):**
  - `python3 -m unittest scripts/tests/test_fast_linker.py 2>&1 | tail -4` -> `Ran 4 tests in 0.383s` / `OK`
  - `git log --oneline -3 -- scripts/tests/test_fast_linker.py .github/workflows/pack-key-tests.yml` -> d62f0e56b8 is the latest touch of the test.
  - `python3 scripts/affected_tests.py --base origin/tranche-48` -> `run now: nothing (no test or stage names a changed file)` (this card changes docs only).
- **Files written by this card:** this receipt and one line in `progress.md ## Cycle log`.
- **YouTrack:** CODEX-172 State `Done`; 2 comments (the earlier one naming d62f0e56b8 and this receipt, plus one naming the acceptance line and option taken). Read back: `yt -g "$B/issues/CODEX-172?fields=customFields(name,value(name))"` -> State Done; `yt -g "$B/issues/CODEX-172/comments?fields=id" | jq length` -> `2`.
- **Found cards:** none.
- **Does not cover:** the CI run of `pack-key-tests.yml` itself (the pull request check) was not checked; the test only reads the workflow text. It treats only the literal guard `runner.os == 'Linux'` as Linux-only. Other stale script modules are covered by CODEX-189's receipt, not here.
