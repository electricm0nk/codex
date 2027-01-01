# Cycle receipt: E4.4 Rule-pack characters: find and keep

- **Card ID:** CODEX-81 (E4.4); serves intake CODEX-80; per `decisions.md` D-29.
- **Status:** complete
- **Base:** `origin/tranche-49` at `d27099e44a`; branch `stc49/E4.4`, worktree `.worktrees/stc49-E4.4`. Code commits `ae15ff7955` and `6865d08217` (SHAs before the rebase onto `tranche-49`; the landed SHA is in the YouTrack Done comment).
- **Build scope:** `apps/desktop` unit tests and the type check through `scripts/run_tests.sh`, at `6865d08217`
  (`run_tests.sh: running here (test-01 held, test-02 held)`):
  `npm ci && npm test -- LoadCharacterScreen packCharacterList packSavedCharacters packPrint AppMenu && npm run typecheck`
  = `5/5 test files passed` (denominator: the files whose path holds one of the words; they are every test that reads a
  changed file except `hubNavigation`, found with `grep -rlE "CharacterHubPage|LoadCharacterScreen|PackBuildScreen" src scripts --include=*.test.ts --include=*.test.mjs`),
  `tsc --noEmit` exit 0; then `npm test -- hubNavigation` = `1/1 test files passed`. The first run of the same gate on
  test-01 at `ae15ff7955` passed 5/5 tests and failed the type check (fixtures lacked `StoredPack.offered`); fixed in
  `6865d08217`. Not the full check (AGENTS.md rule 10). `python3 scripts/test_inventory.py check`: `ok: 1424 units = 1424 inventory rows`.
- **Test names red then green:**
  - `apps/desktop/src/packs/build/packCharacterList.test.ts` (new). RED (`npx tsx src/packs/build/packCharacterList.test.ts`):
    `ERR_MODULE_NOT_FOUND ... src/packs/build/packCharacterList` — the list function did not exist. GREEN: `packCharacterList.test.ts: all assertions passed`.
    Functions: `theListGivesPackCharactersWithTheirPackNameNewestFirstInsideAPack`, `aPackWhoseListFailsKeepsTheGoodPacks`,
    `theLoaderAsksEveryStoredPackAndSurvivesARejection`, `closeAsksOnlyWithAnAnswerAndNoSave`.
  - `apps/desktop/src/characterHub/LoadCharacterScreen.test.ts`, new function `verifiesAPackCharacterRowShowsItsPackAndOpensItThere`.
    RED (`npx tsx src/characterHub/LoadCharacterScreen.test.ts`): `SyntaxError: The requested module './LoadCharacterScreen' does not provide an export named 'PackCharacterRows'` — the Load screen had no pack row. GREEN: exit 0, `PASS` in the gate.

## Change
- New `packs/build/packCharacterList.ts`: `packCharacterList` (pure: rows with pack + pack name, packs in stored order,
  newest first inside a pack; a failing pack's error lines prefixed with its name, other packs kept),
  `loadPackCharacterList` (`listPacks` then `packListCharacters` per pack, one rejection kept as error lines),
  `mustAskBeforeClose` (true only when some step answer has a method, a value, a pick or non-blank text, and no save).
- `LoadCharacterScreen.tsx`: `PackCharacterRows` (heading "Rule-pack characters", label, pack name, save time, Open;
  error lines as an alert) under the character list; the screen loads the rows once with the desktop runtime;
  new prop `onOpenPackCharacter`.
- `CharacterHubPage.tsx`: Open sets the pack and the character id and shows `PackBuildScreen`; its Close returns to
  Load when opened from there, to the landing screen otherwise.
- `PackBuildScreen.tsx`: new prop `openCharacterId` (calls its own `open` on mount); Close asks
  `window.confirm('Close and lose this character?')` when `mustAskBeforeClose(answers, buildSaved)` (the app's existing
  confirm pattern, as Delete on the Load screen); after Finish and save the saved list is loaded again (`loadList`).
- No backend file changed.

## Audits
1. Bundle-tag leaks (`origin/develop...`): nothing printed.
2. No-stub grep (`origin/develop...` and `origin/tranche-49...`): nothing printed.
3. Name guard: card diff `origin/tranche-49...`: `name-terms: stdin 457 lines, 0 hits`, exit 0. Tranche diff
   `origin/develop...`: `2 hits`, both in other cards' receipts (`CODEX-65_cycle_receipt.md`, `CODEX-66_cycle_receipt.md`;
   attributed by the last `diff --git` header before each hit line) — found card CODEX-103.
4. Four checks (`origin/develop...HEAD`): `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
5. Write scope (`git diff --name-only origin/tranche-49...`): `CharacterHubPage.tsx`, `LoadCharacterScreen.tsx` and its
   test, `PackBuildScreen.tsx`, new `packs/build/packCharacterList.ts` and its test, `docs/testing/test-inventory.{tsv,md}`,
   this receipt, `progress.md` — all lane N for E4.4.

- **YouTrack:** CODEX-81 Done at the end (read back in the end step; comments: start, RED, GREEN + found cards, Done).
- **Found cards:** CODEX-102 (Main menu off the pack build screen leaves without the Close question), CODEX-103
  (name-term guard hits in the E4.2/E4.3 receipts). Both on the board (45 cards on sprint `233-4` after the adds,
  `jq length` of the board read), linked `relates to` CODEX-81. Neither blocks this card.
- **Smoke rows this change breaks or needs:** breaks none — `pack-reopen-example-character-from-the-list` clicks Close
  only after Finish and save (no question then); `pack-build-example-character-through-every-step` and the other pack
  rows do not click Close (python scan of `spec.json` rows whose id holds "pack" for `"Close"`). Needs one new row for
  E6.2: make a Lantern Road character, Finish and save, Close, Main menu → Load, click
  `Open Lantern Road character (Lantern Road)` → "Lantern Road character saved" and "Saved with lantern-road".
  A second row is worth adding: answer the first step, Close → the confirm "Close and lose this character?" (the smoke
  driver must answer a native confirm).
- **Does not cover:** the real pack files on disk and the real `pack_list_characters` answers (unit tests use invented
  packs); no rendered click in a DOM (the Open target is proven by calling the hookless `PackCharacterRows` and its
  button's handler; the hub and build-screen wiring and the confirm are not executed by a unit test); the Load list's
  pack rows are loaded once per visit to Load, not after a pack is added in Settings while Load is open; the Main menu
  door around the Close question (CODEX-102).
