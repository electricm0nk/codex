# Cycle receipt: E7.1 closure scan

- **Card ID:** CODEX-74 (E7.1)
- **Status:** complete (attempt 4, 2026-12-15). The scan holds; closure goes on to E7.2. Attempts 1 to 3 ended partial on CODEX-148, CODEX-142 and the tag of CODEX-101/135; all three are closed.
- **Base:** `origin/tranche-49` at `b44244ed42`; branch `stc49/E7.1`.
- **Build scope:** no code run. Reads of YouTrack (search_issues, get_issue), receipts, retro events. AGENTS.md rule 10: no test re-run on unchanged code since the E6.2 full smoke run (289 of 289) and the E1-E5 receipts; this card changes docs only.

## Row 11 (YouTrack searches, read 2026-12-15 after CODEX-148 and CODEX-142 went Done)
- `subtask of: CODEX-53 State: -Done` returns CODEX-74 (this card, In Progress until this receipt lands) and CODEX-75 to 79 (E7.2 to E7.6, Open by design). Nothing else. CODEX-148 (Done 10:07, fix b44244ed42, found card CODEX-150 is a Feature tagged `next-package-intake`) and CODEX-142 (Done 09:35, fix caded063bd) read back `Done`.
- `project: CODEX tag: STC-49-intake State: -Done` returns nothing (CODEX-101 and 135 were retagged by CODEX-149, Done).
- `project: CODEX tag: needs-todd #Unresolved` returns nothing.

## Other rows
- Rows 1-9 and 13: stand on the E1-E5 receipts (status complete); not re-run (see Does not cover).
- Row 10: CODEX-72 and CODEX-73 receipts `complete` (CODEX-73: attempt 7, 289 of 289 rows green or manual); `independent-check.md` present; every card it raised (107, 108, 109, 116) Done; every `Found in` card (102, 103, 106, 107, 108, 109, 116, 122, 126, 128, 129, 138-142, 148, 149) Done.
- Receipts: 39 files `find artifacts -name '*cycle_receipt.md' | wc -l`; 38 carry a `- **Status:**` line (all `complete`, except this card's before this write); CODEX-126 carries its status inline, `complete`.
- Retro: 25 events tagged `youtrack` (python count over `docs/retro/events/*.jsonl`); the retrospective section can be built.
- Row 12: by design not yet (E7.2 to E7.6).

- **YouTrack:** CODEX-74 set to `Done` after the push (read back in the final comment).
- **Found cards:** none this attempt (CODEX-149 from attempt 1, Done).
- **Smoke rows this change breaks or needs:** none.
- **Does not cover:** rows 1-9 and 13 were not re-run and their test names not re-read one by one; only the receipts' status. Row 10's `scripts/verify.sh` full result stands on the CODEX-72/73 receipts, not on a run here. The pull request check is the re-run. Anything filed after this read (2026-12-15) is not seen.
