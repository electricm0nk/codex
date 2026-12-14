# Cycle receipt: CODEX-108, the figure's dot numbers keep a smallest size (CODEX-41: labels stay readable when scaled)

- **Card ID:** CODEX-108 (found by E6.1, CODEX-72). Lane G.
- **Status:** complete
- **Base:** `origin/tranche-49` at `979863abfe`; branch `stc49/CODEX-108`, worktree `.worktrees/stc49-CODEX-108`
  (`git merge-base --is-ancestor origin/tranche-49 HEAD` exit 0).
- **Code commit:** `5021b4a7f8` before the rebase; the landed SHA is named in the card's Done comment.
- **Build scope:** the card's gate only (AGENTS.md rule 10): `npm test -- characterHub/gear characterHub/loadout
  characterHub/Loadout characterHub/GearDetail` (14/14 files, denominator = files whose path holds one of the words)
  and `npm run typecheck` (exit 0), through `scripts/run_tests.sh` on guest `test-01` at `979863abfe` plus this card's
  tree. Not the full `npm test`, not the full check: the pull request check runs those.
- **YouTrack:** `Done` at the end step (read back in the lead's answer). Comments by this card: 4 (start, RED, ruling,
  Done). Tag `needs-todd` marks the ruling below.
- **Found cards:** none.
- **Smoke rows this change breaks or needs (for E6.2):** breaks none found
  (`grep -n "loadout-board\|loadout-figure-drop" apps/desktop/scripts/ui-smoke/spec.json` prints nothing). Needs: the
  small-window check already handed to E6.2 by CODEX-109 should read the dot numbers at the least board (22rem) and see
  the tab box scroll below it.
- **Does not cover:** the px figures are arithmetic from the CSS and the view box, not measured on screen; they assume
  1rem = 16 px (the app sets no root font size: `grep -n "font-size" apps/desktop/src/theme.css` shows none on `html`
  or `:root`) and a user who has not changed the browser's base size or zoom. The test reads the style model and the
  static markup; it does not lay out the page, so it does not prove the figure box really gets the board's full height
  (that is `height: 100%` in a stretched flex row, unchanged by this card). The slot table's text (0.8rem) is not
  scaled and was not in question.

## Ruling (`needs-todd`, decided and continued)

CODEX-41 asks for "a smallest text size" and a test, with no number. Pick: **8 px**, held by the board's least height
`22rem` (352 px: 4.6 x 352 / 200 = 8.1 px) and the figure box's least width `11rem` (176 px: 4.6 x 176 / 100 = 8.1 px;
the SVG is drawn with `meet`, so a narrow box shrinks it as much as a short one). Options (6 px floor; larger dots) and
the pick are on CODEX-108. "No minimum window size" still holds: below the least the Gear tab's own box scrolls
(CODEX-106).

## What changed

| File | Change |
|---|---|
| `apps/desktop/src/characterHub/LoadoutFigure.tsx` | `export const NUMBER_SIZE = 4.6`; the dot `<text>` uses it. |
| `apps/desktop/src/characterHub/gearLayout.ts` | `export const LEAST_NUMBER_PX = 8`; `board.minHeight` `10rem` -> `22rem`. |
| `apps/desktop/src/characterHub/GearScreen.tsx` | the figure box (`loadout-figure-drop`) `minWidth` `0` -> `11rem`. |
| `apps/desktop/src/characterHub/gearLayout.test.ts` | new `verifiesTheDotNumbersNeverDropBelowTheirSmallestSize`. |

No new test file, so no inventory row.

## Tests: red, then green

RED: `scripts/run_tests.sh -- bash -c 'cd apps/desktop && npm test -- characterHub/gearLayout'` (guest test-01), with
`NUMBER_SIZE` and `LEAST_NUMBER_PX` exported at the old values:

```
Error: at the board's least height the dot numbers are 3.68px, under the smallest 8px
FAIL src/characterHub/gearLayout.test.ts
```

(A first run before the exports existed failed on the missing export; not counted as the RED.)

GREEN: `scripts/run_tests.sh -- bash -c 'cd apps/desktop && npm test -- characterHub/gear characterHub/loadout
characterHub/Loadout characterHub/GearDetail; echo TEST=$?; npm run typecheck; echo TC=$?'` -> `14/14 test files
passed.`, `TEST=0`, `TC=0` (test-01).

| Acceptance (CODEX-108) | Assertion in `gearLayout.test.ts` |
|---|---|
| a smallest number size is set | `the smallest number size is at least 8px` (`LEAST_NUMBER_PX`) |
| the numbers hold it at the board's least height | `at the board's least height the dot numbers are ...px, under the smallest 8px` (now 8.10) |
| and at the figure box's least width | `at the figure box's least width the dot numbers are ...px, under the smallest 8px` (now 8.10) |
| the test reads the real drawing | `each dot number is drawn at the figure's number size`; `the figure draws in a 100 x 200 view box` |

## Audits (on this card's commit)

1. Bundle-tag leaks: `git diff origin/develop -- . ':!docs/stc' | grep -nE '^\+.*\b(sd[0-9]+_|SD[0-9]+_|Sd[0-9]+|t_[0-9a-f]{8,})\b'` -> nothing.
2. No-stub: nothing.
3. Name guard: `name-terms: stdin 105 lines, 0 hits`, exit 0.
4. Wired integration (on `git show HEAD`): `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
5. Write scope: the four lane-G files above, this receipt, `progress.md`, the retro event file.
