# Cycle receipt: CODEX-116, the Loadout figure is wholly visible at every window tried (D-3)

- **Card ID:** CODEX-116 (found by CODEX-109). Lane G.
- **Status:** complete
- **Base:** `origin/tranche-49` at `e73b9ce9ac`. Branch `stc49/CODEX-116`, worktree `.worktrees/stc49-CODEX-116` at the repo
  root. `git merge-base --is-ancestor origin/tranche-49 HEAD` exits 0.
- **Code commits (before the landing rebase):** `417c3c31e5` (attempt 1) and `4f3fb17f63` (attempt 2, the fix that holds).
  The SHA that landed is in the card's Done comment.
- **Build scope:** the card's gate only (AGENTS.md rule 10), through `scripts/run_tests.sh`:
  `npm test -- characterHub/gear characterHub/loadout characterHub/Loadout characterHub/GearDetail characterHub/statLine`
  gave `15/15 test files passed` (the denominator is the test files whose path holds one of those words). `npm run
  typecheck` exited 0. Both ran on guest `test-01` at `417c3c31e5` plus the attempt-2 tree (the same content as
  `4f3fb17f63`). The full `npm test` and the full check did not run: the pull request check runs them.
- **YouTrack:** `Done` at the end step, read back in the lead's answer. Tag `todd-review` (two decisions, below). This
  card wrote 4 comments before the Done comment: start, RED/GREEN, the decision, smoke.
- **Found cards:** none.
- **Smoke rows this change breaks or needs (for E6.2):** it needs `sheet-gear-loadout-figure-whole`, `-1280` and
  `-small`, which are now green (see below). No row needed a new pin. It breaks none that I found: no row that opens
  Gear reads the open stat block's text afterwards. To check, I searched `spec.json` for rows that click `Gear` and
  then expect or forbid `HIT POINTS`, `INITIATIVE`, `ENCUMBRANCE`, `ARMOR CLASS` or `stat block`. The search found
  none.
- **Does not cover:** see the end of this receipt.

## The fault, and the cause

CODEX-109 found the fault: the Gear tab's box scrolled, and the figure was cut at 1920x1200 with the stat block open,
at 1280x1200 and at 1024x600. It had three causes:

1. With the stat block open, the sheet's tab row sits at y=960 in a 1280x1200 window. That leaves too little room
   under it for the figure, whatever the Gear tab's own layout does.
2. Every box above the board, and the lists box, had a fixed least height. The board's least height was 22rem
   (CODEX-108). In a short window these least heights added up to more than the tab box, so the tab box scrolled the
   figure out of view.
3. Attempt 1 gave each box a flex shrink. That did not work: flex shrink acts only inside one container. The
   money/weight/Market row sits in a different column from the board, so it never gave up its height. The figure was
   still cut at 1024x600 (smoke run 2 below; retro `rework`).

## What changed

| File | Change |
|---|---|
| `apps/desktop/src/characterHub/gearLayout.ts` | The tab box is a size container (`containerType: 'size'`). A new helper `yields(maxHeight)` gives a box its own height (`flex: none`) up to a cap, and the box scrolls past the cap. The caps are measured against the tab box: `topRow` (money, weight, Market) `max(0px, 100cqh - 41rem)`; the new `head` and `tools` `max(2.25rem, 100cqh - 30rem)`. The board is `flex: 1 1 22rem` with `minHeight: 2.5rem` (it was `1 1 0` / `22rem`). The lists' least height is `2rem` (was `6rem`). The links may shrink (`minHeight: 0`). |
| `apps/desktop/src/characterHub/GearScreen.tsx` | `data-testid="gear-head"` wraps the heading, the AC line, the tab buttons, the set row and the notes. `data-testid="gear-tools"` wraps the warnings, the pack and vault icons and the filter. |
| `apps/desktop/src/characterHub/CharacterSheet.tsx` | The stat block shows open only when `tab !== 'Gear'`. On the Gear tab it shows as its line, with no triangle. |
| `apps/desktop/src/characterHub/statLine.tsx` | `StatLine`'s `onToggle` is optional. With no toggle there is no triangle. (This is a lane N file; decision 1 covers it.) |
| `apps/desktop/src/characterHub/gearLayout.test.ts` | Tests updated and added; listed below. No new test file, so no new inventory row. |

How the space is shared, from the caps (1rem = 16 px; the tab box heights are read off the smoke screenshots, so they
are estimates):

| Tab box height | Money row | Heading and tools | Board |
|---|---|---|---|
| about 860 px (1920x1200 and 1280x1200, with the stat line) | up to 204 px, then it scrolls | whole | 22rem or more: the dot numbers stay at 8 px or more |
| about 220 px (1024x600) | 0 px | 36 px each, then they scroll | what is left, at least 2.5rem: the dot numbers drop below 8 px |

## Decisions made without the operator (tag `todd-review`, comment on CODEX-116)

1. **On the Gear tab the stat block shows as its one-line box, with no triangle.** The open or collapsed choice is kept
   and still applies on every other tab.
   - Other options: (b) the open block shrinks and scrolls in its own box on the Gear tab; (c) the figure shrinks to a
     sliver under the open block.
   - If this is overturned in favour of (b): change the stat block wrapper in `CharacterSheet.tsx` for the Gear tab
     only, and revert the optional toggle in `statLine.tsx`.
2. **D-3 and CODEX-108's least size for the dot numbers.**
   - When the window has room: the boxes above the board give up height first, so the board keeps 22rem and the dot
     numbers keep 8.1 px. These boxes are the money row, then the heading and the tools; each scrolls in its own box.
   - Only in a smaller window does the board shrink, to at least 2.5rem. There D-3 wins: the figure stays whole and
     the dot numbers drop below 8 px.
   - This breaks D-3's "only lists scroll" for those three boxes in short windows.
   - Other options: (b) keep the 22rem floor and let the tab box scroll, which fails D-3 at 1280x1200 and at 1024x600;
     (c) a least height worked out from the window (`vh`).

## Tests: red, then green

**Attempt 1.**
- RED: `npm test -- characterHub/gearLayout` (through the door, run here) failed with `Error: a link may shrink below
  its content, so the room left reaches the figure: expected 0, got undefined`.
- GREEN: 15/15 files, typecheck exit 0.
- Smoke run 2 then showed that attempt 1 was not enough.

**Attempt 2.**
- RED: `npx tsx src/characterHub/gearLayout.test.ts` failed with `Error: the tab box is the size the boxes in it
  measure against (cqh): expected size, got undefined`.
- GREEN: 15/15 files, typecheck exit 0 (test-01).

| Test (in `gearLayout.test.ts`) | What it holds |
|---|---|
| `verifiesTheGearTabFillsTheCentreAndLeavesItNothingToScroll` | the tab box is a size container |
| `verifiesTheBoxesAboveTheFigureGiveUpTheirHeightInOrder` (new) | The money row keeps at least 200 px at a tab box of 860 px and 0 px at 220 px. The heading and tools are whole at 860 px and keep one line (at most 40 px) at 220 px. The least heights fit in 220 px. |
| `verifiesTheFigureTakesTheHeightAndTheListsScrollInTheirOwnBox` | The board is `1 1 22rem`, its least height is at most 2.5rem and more than 0, and the lists' least height is at most 2rem. |
| `verifiesTheGearScreenRendersTheColumn` | The `gear-head` box comes before the tab panel, and the `gear-tools` box comes before the board. |
| `verifiesTheGearTabShowsTheStatLineSoTheFigureHasTheColumn` (new) | The sheet shows the line on the Gear tab, and a line with no toggle has no triangle. |
| `verifiesTheDotNumbersNeverDropBelowTheirSmallestSize` | 8 px at the board's first height (its 22rem basis) and at the figure box's least width. |

## The proof in the running app (UI smoke; the evidence is on the dev box, not committed)

The command was `scripts/run_tests.sh -- bash -c 'cd apps/desktop && RUN_DESKTOP_AGENT=c116 node
scripts/ui-smoke/run.mjs --only sheet-gear-loadout-figure-whole,sheet-gear-loadout-figure-whole-1280,sheet-gear-loadout-figure-whole-small
--out $HOME/smoke-c116'`. Both guests were held, so the door ran it here.

| Run | Code | Result |
|---|---|---|
| 1 | `417c3c31e5` | Launch failed: the cold Tauri build was killed at the first-window wait (retro `incident`, key `ui-smoke-cold-build-launch-timeout`). |
| 2 | `417c3c31e5` | `whole` PASS, `-1280` PASS, `-small` FAIL: `box 'loadout-figure' is cut off`. In the screenshot the money row fills the tab box. |
| 3 | `4f3fb17f63` | **3 of 3 green**: `jq -r '.[] \| "\(.id) \(.status)"' ~/smoke-c116/results.json` gives `sheet-gear-loadout-figure-whole green`, `sheet-gear-loadout-figure-whole-1280 green`, `sheet-gear-loadout-figure-whole-small green`. |

What the screenshots of run 3 show:
- **1280x1200:** the whole figure at about 22rem, with readable dot numbers. The money box is whole, and the carried
  weight and the Market scroll inside the money row's box.
- **1024x600:** the whole figure, about 90 px tall, beside the slot table. The heading's box shows "Gear / AC 16"; the
  Loadout, Pack and Stash buttons scroll inside that box.

## Audits (on this card's diff, `origin/tranche-49...HEAD`)

1. Bundle-tag leaks: nothing.
2. No-stub tokens: nothing.
3. Name guard: `name-terms: stdin 255 lines, 0 hits`, exit 0 (run on attempt 1's diff; attempt 2 adds no names).
4. Wired integration (the four commands of `no-stub-mvp-doctrine.md` §"Per-cycle audit", on `origin/tranche-49...HEAD`):
   `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
5. Write scope: the five lane-G files above, plus `statLine.tsx` (lane N; decision 1), this receipt, `progress.md`
   (DISCOVERED) and `docs/retro/events/stc49-codex-116.jsonl`.

## Process notes

- I first made the worktree inside the lead's tree (`.worktrees/tranche-49/.worktrees/`), then moved it at once with
  `git worktree move` to the repo root's `.worktrees/`. Nothing was written in the lead's tracked files.
- The local smoke build used the worktree's own `apps/desktop/src-tauri/target` (3.4 G), not
  `$HOME/cargo-target/stc49-CODEX-116`. It is deleted with the worktree.

## Does not cover

- The windows tried are the three rows only. In each of them the left rail is open, the theme is the default (dark),
  and the character is Aldric. Not tried:
  - the light theme;
  - the rail collapsed;
  - a character with many warnings, or with a ring question open. Those sit in the tools and heading boxes, which
    would then scroll sooner.
  - Windows wider or narrower than these, where the money row wraps differently.
- The caps are tuned to the content as it is today: 41rem, 30rem and 2.25rem. A taller heading or tools row would
  scroll in its box sooner; it would not cut the figure.
- `cqh` needs a webview with container queries. WebKitGTK 2.52 on this box has them. The macOS and Windows webviews
  were not run.
- The unit test checks the style model and the static markup. It does not lay out the page; the smoke rows do that.
  Those rows check that the figure's box is inside the window and inside every box that clips it. They do not check
  that the dot numbers can be read.
