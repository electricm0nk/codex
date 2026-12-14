# Cycle receipt: E5.4 Adventure Log screen

- **Card ID:** CODEX-71 (E5.4)
- **Status:** complete
- **Base:** `origin/tranche-49` at `4f1542263b`; branch `stc49/E5.4`; code commit `cb63a464a1` (before the landing rebase).
- **Build scope:** through `scripts/run_tests.sh` on guest `test-01` (result id `20261214T035012Z-445716`, SHA `4f1542263b` plus the uncommitted card change as a snapshot, which is the content of `cb63a464a1`):
  `bash -c 'cd apps/desktop && npm run typecheck && npm test -- adventureLogModel campaign'`: exit 0; `tsc --noEmit` clean; 12/12 test files passed (denominator = test files whose path holds `adventureLogModel` or `campaign`); `adventureLogModel: 8 cases passed`.
  Not the full check (AGENTS.md rule 10; the PR check runs it). No cargo started (frontend only).
- **Files:** `apps/desktop/src/campaign/adventureLogModel.ts` (`shownEntry`, `adventureLogColumns`, `editButtonLabel`, `ADVENTURE_LOG_DELETE_QUESTION`, `deleteShownEntry`), `adventureLogModel.test.ts` (4 new cases), `tabs/AdventureLogTab.tsx` (two columns, toolbar Add / Edit / Delete, list by column set, pane), new `tabs/AdventureLogView.tsx` (read-only view: the recap rendered by MDXEditor with `readOnly`, the app's one Markdown engine and plugin list), `CampaignSheet.tsx` (passes `showAdventureLogDate ?? false`), `docs/testing/test-inventory.tsv` (the existing row's purpose widened; no new test file) and the rendered `.md`. All Lane C plus the inventory row.

## What it does
Left: toolbar Add, Edit, Delete ("+" is gone), then the list; the In-game date column is present only when the campaign's option (E5.2 `showAdventureLogDate`) is on, and is 6.5rem wide. Right: the pane, read-only, showing the selected entry or the first row (D-18). Edit swaps in `MdxMarkdownEditor` and reads Done; Done swaps back (D-20). Delete asks `window.confirm("Are you sure? This will delete for all users.")`; on yes calls `deleteAdventureLogEntry` (E5.3's command) with the shown entry's path, clears the selection so the pane shows the first entry left, and reloads the tree (D-21). An empty log: nothing shown, Edit and Delete disabled. Add keeps the "+" flow (Your name, Title, Create, Cancel) and opens the new entry in the editor, as "+" did. The two columns wrap (flex-wrap) so a narrow window puts the pane below the list (D-18). A `[[link]]` followed from the pane opens that page in the pane until a row is clicked; Delete is disabled while a linked page shows (it is not a log entry).

## Test names, red then green (`apps/desktop/src/campaign/adventureLogModel.test.ts`)
- `testShownEntry`: no selection shows the first row; the selected entry shows; a selection no longer listed falls back to the first row; an empty log shows nothing.
- `testColumns`: option off `Session|Author|Title`; on `Session|In-game date|Author|Title`.
- `testEditButtonLabel`: Edit / Done.
- `testDeleteShownEntry`: the question's exact text; no -> remove not called and the user was asked that text; yes -> remove called with the shown entry's path (`Adventure Log/2.md`); after it, `shownEntry(left, null)` is the first entry left; no shown entry -> not called.
- RED: `npx tsx src/campaign/adventureLogModel.test.ts` -> `SyntaxError: The requested module './adventureLogModel' does not provide an export named 'ADVENTURE_LOG_DELETE_QUESTION'` (the model had no shown-entry rule nor any of the others). GREEN: `adventureLogModel: 8 cases passed` (local tsx run, then test-01 above).

## Audits (diff vs `origin/develop`, at `cb63a464a1`)
1. Bundle-tag leaks: nothing printed.
2. No-stub: nothing printed.
3. Name guard: this card's diff (`git diff origin/tranche-49... | python3 scripts/name_term_guard.py --scan-stdin`) 0 hits, exit 0. Against `origin/develop`: 2 hits, both in `artifacts/epic_4/CODEX-65_cycle_receipt.md` and `CODEX-66_cycle_receipt.md` (located with `awk` on the diff line numbers 5179 and 5221); owned by CODEX-103, so no new card.
4. Wired integration: `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`. Caller of E5.3's command now exists: `AdventureLogTab.tsx:87` `deleteAdventureLogEntry(campaignDir, path)` -> `delete_adventure_log_entry`.
5. Write scope: `git diff --name-only origin/tranche-49...` names the five `apps/desktop/src/campaign/**` files above, plus the inventory row, render and this receipt.

- **YouTrack:** CODEX-71; final state and comment count in the last comment on the card (Done expected; 4 comments: start, red/green, landed+done).
- **Found cards:** none.
- **Smoke rows this change breaks or needs (for E6.2):** breaks `campaign-adventure-log-plus` (clicks `+`, which is now `Add`; its expect `Smoke DM\tThe Sunken Road` still holds with the date column hidden, as Author and Title stay adjacent). New rows needed: `campaign-adventure-log-pane` (with no selection the pane shows the first row's recap), `campaign-adventure-log-edit-done` (Edit opens the editor and reads Done; Done goes back), `campaign-adventure-log-delete` (Delete asks the exact question; on yes the entry leaves the list and the pane shows the first left; a native confirm needs the harness to accept it), `campaign-adventure-log-date-column` (column absent by default; present after the Edit Campaign check box is on).
- **Does not cover:** the rendered tab itself (no DOM test harness in this app; the layout, widths, wrap, and the button wiring are proven only by typecheck and the E6.2 smoke rows); that MDXEditor's `readOnly` shows frontmatter the way users expect; the `[[link]]` path in the pane; another user deleting the shown entry while it is open in the editor (the list falls back to the first row on the next re-read, the open editor's autosave may then fail its stat); the real Tauri IPC.
