# Cycle receipt: E7.1 closure scan

- **Card ID:** CODEX-74 (E7.1)
- **Status:** partial. The scan is SHORT; closure does not go on until the rows below close.
- **Base:** `origin/tranche-49` at `ef5252fc20`; branch `stc49/E7.1`.
- **Build scope:** no code run. Reads of YouTrack (search_issues, get_issue), receipts, retro events. AGENTS.md rule 10: no test re-run on unchanged code; rows 1-9 and 13 stand on the E1-E5 receipts, row 10 on the CODEX-72 and CODEX-73 receipts.

## Row 11 (YouTrack searches, 2026-12-15)
- `subtask of: CODEX-53 State: -Done` returns CODEX-74 (this card), CODEX-75 to 79 (E7.2 to E7.6, open by design), and **CODEX-148, CODEX-142 (Open found cards): SHORT**.
- `tag: STC-49-intake State: -Done` returns **CODEX-135 (Open) and CODEX-101 (Submitted): SHORT**. Both are Features filed by STC-48 for a later package. New card CODEX-149 (`todd-review`, decision: retag them).
- `project: CODEX tag: needs-todd #Unresolved` returns nothing: holds. (Without `project: CODEX` the search returns 20+ cards of other projects.)

## Other rows
- Row 10: CODEX-72 and CODEX-73 receipts `complete`; CODEX-73 Done (read back, resolved 2026-12-15 08:35); `independent-check.md` has 72 rows; every card it raised (107, 108, 109, 116) Done. Smoke: 289 of 289 green or manual per the CODEX-73 receipt.
- Retro: 25 events tagged `youtrack` (python count over `docs/retro/events/*.jsonl`, tag field contains `youtrack`): the retrospective section can be built.
- All 36 receipts under `artifacts/` contain "complete" (`grep -L -i complete` prints nothing).
- Row 12: by design not yet (E7.2 to E7.6).

## Remainder (3 short items)
1. CODEX-148 Open (found in E6.2, `sheet-gear-enter-on-worn-item` order-dependent): needs a fix run.
2. CODEX-142 Open (found in CODEX-141, printed manifester spell page): needs a fix run.
3. CODEX-135 and CODEX-101 tagged STC-49-intake, not Done: CODEX-149.

- **YouTrack:** CODEX-74 left `In Progress` (not Done).
- **Found cards:** CODEX-149 (Task, parent CODEX-53, Open, on sprint 233-4, relates to CODEX-74; read back).
- **Smoke rows this change breaks or needs:** none.
- **Does not cover:** rows 1-9 and 13 were not re-run and their test names not re-read one by one; only the receipts' status. The pull request check is the re-run.

## Attempts 2 and 3 (2026-12-15)
- Attempt 2: CODEX-149 Done; CODEX-101 and CODEX-135 retagged `next-package-intake` (todd-review). `project: CODEX tag: STC-49-intake #Unresolved` is empty. Remainder item 3 above is closed.
- Attempt 3: `subtask of: CODEX-53 State: -Done` still returns CODEX-148 and CODEX-142 (Open) plus CODEX-75 to 79 (open by design). No fix has landed since, so the scan is still SHORT. No tests run, no product change.
- Remainder: CODEX-148 and CODEX-142 need fix runs; then run E7.1 again and move CODEX-74 to Done.
