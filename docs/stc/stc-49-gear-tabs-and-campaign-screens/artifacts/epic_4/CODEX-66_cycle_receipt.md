# Cycle receipt: E4.3 Open then Cancel

- **Card ID:** CODEX-66 (E4.3)
- **Status:** complete
- **Base:** `origin/tranche-49` at `06ba20718e`; branch `stc49/E4.3`, worktree `.worktrees/stc49-E4.3`. Code commit `407c177e8f`.
- **Build scope:** `apps/desktop` unit test `src/characterHub/hubNavigation.test.ts` and `npm run typecheck` (exit 0), through `scripts/run_tests.sh` (guest test-02, commit `407c177e8f`). Not the full check (AGENTS.md rule 10). `test_inventory.py check`: 1421 units = 1421 inventory rows.
- **Test names red then green:** `hubNavigation.test.ts`: "Cancel returns to the open sheet" (RED: module `hubNavigation` did not exist, so Cancel could not give the sheet; the page sent Cancel to `landing`), "Load from the main screen cancels to the main screen", "a deleted open character cancels to the main screen", "Open from a sheet keeps the campaign return target" (page-source checks: three sheet kinds mark Load as entered from a sheet; Open no longer resets `sheetReturnMode`).

## Change
- New `characterHub/hubNavigation.ts`: pure `loadCancelTarget({enteredFromSheet, sheetCharacterId, rows})` gives `sheet` or `landing`.
- `CharacterHubPage.tsx`: new `loadFromSheet` state; the three sheet `onOpen` handlers set it and no longer overwrite `sheetReturnMode` (so a campaign return survives Open then Cancel); main-screen Load clears it; Load's Cancel calls `loadCancelTarget` with the live list (a character deleted on Load is no longer in `surface.rows`, so Cancel goes to the main screen).

## Audits
1. bundle-tag leaks: nothing. 2. no-stub grep: nothing. 3. name guard on `git diff origin/tranche-49`: 0 hits (against `origin/develop` one hit at a line of the E4.2 receipt, not this card's). 4. four checks: OK_NO_TOKENS, OK_NO_NOOP_HANDLERS, OK_NO_MOCK_LEAKS, OK_NO_WOULD_STRINGS. 5. write scope: `CharacterHubPage.tsx`, new `hubNavigation(.test).ts`, test-inventory rows.

- **YouTrack:** CODEX-66 Done (read back at the end).
- **Found cards:** none.
- **Smoke rows this change breaks or needs:** none known; the Open/Cancel flow has no row (`grep -n '"Cancel"' apps/desktop/scripts/ui-smoke/spec.json` was not run; E6.2 may add one).
- **Does not cover:** the page wiring is checked by source-text assertions, not a rendered click path (no page test file exists); the deleted-character case relies on `surface.rows` being refreshed by `onRefresh` after delete. The Starfinder sheet and the other non-fantasy sheet share the same handler shape but were not exercised in a render.
