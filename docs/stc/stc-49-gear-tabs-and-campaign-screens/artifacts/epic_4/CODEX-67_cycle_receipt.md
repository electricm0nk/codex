# Cycle receipt: E4.1 Collapse the stat block

- **Card ID:** CODEX-67 (E4.1); serves intake CODEX-48; per `decisions.md` D-14.
- **Status:** complete
- **Base:** `origin/tranche-49` at `90922ea7e8` (E1.1 and E4.3 landed); branch `stc49/E4.1`, worktree `.worktrees/stc49-E4.1`. Code commit `cdc40bd44e` (SHA before the rebase onto `tranche-49`; the landed SHA is in the YouTrack Done comment).
- **Build scope:** `apps/desktop` unit tests through `scripts/run_tests.sh` on guest test-02 (base `90922ea7e8` plus the uncommitted change): `npm test -- statLine squareBlock createSheetBlock sheetLayout CharacterSheet characterSheet` = 5/5 files passed; every other test that reads `CharacterSheet.tsx` (`grep -rl "CharacterSheet.tsx" src --include=*.test.ts`, 18 more files) = 18/18 passed; `npm run typecheck` exit 0. Not the full check (AGENTS.md rule 10). `python3 scripts/test_inventory.py check`: `ok: 1423 units = 1423 inventory rows`.
- **Test names red then green** (`apps/desktop/src/characterHub/statLine.test.ts`):
  - RED (`npx tsx src/characterHub/statLine.test.ts` on test-02): `ERR_MODULE_NOT_FOUND ... src/characterHub/statLine` — the list of values did not exist.
  - GREEN, same command: `statLine.test.ts: all assertions passed`. Functions: `verifiesTheLineAndTheOpenBlockGiveTheSameFourValues`, `verifiesTheLineLabelsAndNoCondition`, `verifiesTheTriangleIsAButtonThatSaysItsState`, `verifiesTheCollapsedBoxIsTheNameBoxSize`, `verifiesTheCreateScreenHasNoTriangle`.

## Change
- New `characterHub/statLine.tsx`: `StatSources` (hp, initiative row, ac, encumbrance), `STAT_LINE` (the one list: label + value from the sources; encumbrance = `describeEncumbrance(...).levelLabel` without " Load"), `statLineEntries`, module state `isStatBlockOpen`/`rememberStatBlockOpen` (default open, held while the app runs, across characters), `NAME_BOX_STYLE`, `StatBlockToggle` (button, `aria-expanded`, ▾ open / ◂ collapsed), `StatLine` (one box in the name box style).
- `CharacterSheet.tsx`: builds one `stats: StatSources`; `SquareBlock` and `ArmorClassPanel` read it; the line reads it; `IdentityPanel` uses `NAME_BOX_STYLE` (fixed height `3.4rem`, so both boxes are one size); the triangle sits above the open block and inside the collapsed box.
- Create (`CreateCharacterForm.tsx`) and `SquareBlock` unchanged: no triangle there. Print unchanged: the Print dialog uses the Rust pipeline; the toggle and line carry `no-print`.

## Audits (diff `origin/tranche-49...HEAD`)
1. Bundle-tag leaks: nothing printed.
2. No-stub grep: nothing printed.
3. Name guard: `name-terms: stdin 306 lines, 0 hits`, exit 0.
4. Four checks: `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
5. Write scope: `CharacterSheet.tsx`, new `characterHub/statLine.tsx`, `statLine.test.ts`, `docs/testing/test-inventory.{tsv,md}`, this receipt — all lane N for E4.1.

- **YouTrack:** CODEX-67 Done at the end (read back; 4 comments: start, RED, pushed, Done).
- **Found cards:** none.
- **Smoke rows this change breaks or needs:** breaks none (the block starts open; rows reading "Hit Points" on a sheet — `open-starfinder-sheet`, `level-up-starfinder-soldier-accept`, found with a `json` scan of `spec.json` for `"Hit Points"` / `"Encumbrance"` — are the Starfinder sheet, which this card does not touch). Needs one new row for E6.2: on a Pathfinder sheet, click "Collapse the stat block" → `sheet-stat-line` shows `HP:`, `Initiative:`, `AC:`, `Encumbrance:`; click "Expand the stat block" → the 2x2 block returns.
- **Does not cover:** no rendered click in a DOM (no DOM test harness; the toggle state is proven through the module state and static markup, the sheet wiring by source-text checks); the equal height of the two boxes is by a shared fixed-height style, not a measured layout; the Starfinder and third sheet kinds have no collapse (D-14 names the sheet's block; the Pathfinder sheet is the one with `combatRow`); AC is the value passed to the Defense tile (`ac`), not re-checked against the engine here.
