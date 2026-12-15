# Cycle receipt: CODEX-102 Main menu off the pack build screen asks the Close question

- **Card ID:** CODEX-102 (found in E4.4 / CODEX-81; relates to CODEX-81). Lane N.
- **Status:** complete
- **Criterion (the card text):** the ☰ menu's Main menu leaves the pack build screen by another door than Close; the
  hub's claim `claimMain(() => setMode('landing'))` dropped the answers with no question. Fix shape: the pack build
  screen reports "must ask" up to the hub, and the claimed goMain asks through `mustAskBeforeClose` first;
  `AppMenu.test.ts`, which pins the claim's exact text, moves with it.
- **Base:** `origin/tranche-49` at `2941b41952`; branch `stc49/CODEX-102`, worktree `.worktrees/stc49-CODEX-102`.
  Code commit `3fa3ead446` (SHA before the rebase onto `tranche-49`; the landed SHA is in the YouTrack Done comment).
- **Build scope:** `apps/desktop` unit tests and the type check through `scripts/run_tests.sh`, at the code commit's tree
  (run here: result file reason `test-01 held, test-02 held`, `jq -c '{host,reason}' ~/.local/state/codex-run-tests/results/20261214T041905Z-703181.json`):
  `npm test -- packCharacterList AppMenu LoadCharacterScreen hubNavigation packPrint packSavedCharacters && npm run typecheck`
  = `6/6 test files passed` (denominator: the files whose path holds one of the words — the E4.4 gate set plus
  `hubNavigation`), `tsc --noEmit` exit 0. Not the full check (AGENTS.md rule 10). No new test file, so no
  test-inventory row.
- **Test names red then green:**
  - `apps/desktop/src/packs/build/packCharacterList.test.ts`, new function `leavingAsksTheQuestionOnlyWhenItMust`.
    RED: `SyntaxError: The requested module './packCharacterList' does not provide an export named 'closeAfterAsking'`.
    GREEN: `packCharacterList.test.ts: all assertions passed`.
  - `apps/desktop/src/layout/AppMenu.test.ts`, the hub claim assertion (rewritten) and two new assertions (the hub hands
    `mustAskRef={packMustAsk}`; the build screen keeps `props.mustAskRef.current = mustAskBeforeClose(answers, buildSaved)`
    and clears it to `false` when it goes). RED: `Error: CharacterHubPage.tsx claims claimMain under mode !== 'landing',
    asking closeAfterAsking(packMustAsk.current, ...) before setMode('landing')`. GREEN: `AppMenu.test.ts: all assertions passed`.

## Change
- `packs/build/packCharacterList.ts`: `closeAfterAsking(mustAsk, confirm)` — true to leave; asks
  "Close and lose this character?" only when `mustAsk`. One question for both doors.
- `packs/build/PackBuildScreen.tsx`: Close uses `closeAfterAsking(mustAskBeforeClose(answers, buildSaved), window.confirm)`;
  new optional prop `mustAskRef` kept equal to `mustAskBeforeClose(answers, buildSaved)` and set to `false` on unmount.
- `characterHub/CharacterHubPage.tsx`: `packMustAsk = useRef(false)` handed to `PackBuildScreen`; the Main menu claim
  is `() => { if (closeAfterAsking(packMustAsk.current, (q) => window.confirm(q))) setMode('landing'); }`. On every other
  screen the ref is `false`, so Main menu leaves with no question as before.
- `layout/AppMenu.test.ts`, `packs/build/packCharacterList.test.ts`: as above.
- `CharacterSheet.tsx` not touched (CODEX-106 holds it).

## Audits (card diff `origin/tranche-49...HEAD`)
1. Bundle-tag leaks: nothing printed.
2. No-stub grep: nothing printed.
3. Name guard: `name-terms: stdin 166 lines, 0 hits`, exit 0.
4. Four checks: `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
5. Write scope (`git diff --name-only origin/tranche-49...`): `CharacterHubPage.tsx`, `AppMenu.test.ts`,
   `PackBuildScreen.tsx`, `packCharacterList.ts` and its test, this receipt — all lane N.

- **YouTrack:** CODEX-102 Done at the end (comments: start, RED, Done).
- **Found cards:** none.
- **Smoke rows this change breaks or needs:** breaks none — no `spec.json` row whose id holds "pack" uses "Main menu"
  (python scan of 266 rows). Worth one row for E6.2: answer the first pack build step, ☰ → Main menu → the confirm
  "Close and lose this character?"; answer no → still on the step.
- **Does not cover:** no rendered click in a DOM or real window: the hub-to-screen wiring is proven by source assertions
  in `AppMenu.test.ts` (the house pattern) and the decision by the pure `closeAfterAsking`; the native `window.confirm`
  itself is not exercised. App closing the window (not Main menu) is not guarded.
