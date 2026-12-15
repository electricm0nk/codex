# CODEX-103 cycle receipt

- **Card ID:** CODEX-103 (found in E4.4: name-term guard fails on the E4.2 and E4.3 receipts)
- **Status:** complete
- **Change:** receipt text only. Reworded one guarded word (hash 1e6b41f0) in `artifacts/epic_4/CODEX-65_cycle_receipt.md` line 12 and `artifacts/epic_4/CODEX-66_cycle_receipt.md` line 19 to "the second non-fantasy sheet file" / "the other non-fantasy sheet".
- **Red:** `git diff origin/develop... | python3 scripts/name_term_guard.py --scan-stdin` -> exit 1, `name-terms: stdin 8477 lines, 2 hits` (stdin:6341, stdin:6383; the two files above).
- **Green:** same command on the committed branch -> exit 0 (run before push).
- **Tests:** none changed; no code touched, so no unit test or type check applies.
- **Build scope:** docs only; no build run.
- **YouTrack:** Done after landing.
- **Found cards:** none.
- **Smoke rows this change breaks or needs:** none.
- **Does not cover:** only the diff against origin/develop at this branch's base is scanned; later receipts naming the same word would fail again. The reworded lines no longer name the second sheet file, so they are less exact about which file was edited.
