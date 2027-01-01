# Cycle receipt: E2.1 Figure and slot table

- **Card ID:** CODEX-58 (E2.1)
- **Status:** complete
- **Base:** `origin/tranche-49` at `7a716d9bd3`; branch `stc49/E2.1`, worktree `.worktrees/stc49-E2.1`
  (`git merge-base --is-ancestor origin/tranche-49 HEAD` exit 0).
- **Code commit:** `ccc4670959` before the rebase; the landed SHA is the one the push to `tranche-49` reports (named in
  the card's Done comment).
- **Build scope:** the card's gate only (`epic-breakdown.md §3`, AGENTS.md rule 10): the six gear test files and
  `npm run typecheck`, through `scripts/run_tests.sh` (ran on guest `test-01`), at `7a716d9bd3` plus the content of
  `ccc4670959`. Not the full `npm test` and not the full check: the pull request check runs those.
- **YouTrack:** `Done` at the end step (read back in the lead's answer); comments by this card: 4 (start, RED+GREEN,
  found card + decision, Done). Tag `needs-todd` added as the marker of a decision taken without the operator (below).
- **Found cards:** CODEX-106 (the Gear tab page still scrolls; needs a `CharacterSheet.tsx` layout change outside
  lane G). On the board (`agiles/218-5/sprints/233-4`, read back: 1 match), linked `relates to` CODEX-58, logged in
  `progress.md ## DISCOVERED`.
- **Smoke rows this change breaks or needs (for E6.2):** needs (1) the Loadout figure (`data-testid="loadout-figure"`)
  wholly inside the window at a normal window height, (2) the same at a small window height, (3) no page scroll on the
  Gear tab at both heights (this one fails until CODEX-106 lands), (4) a worn item's dot reads `data-state="in-use"`
  and its slot-table row names it, an empty slot's row reads "Open". Breaks: none known; no existing row reads the
  Loadout tab's markup before the location sections (E6.2 confirms against `spec.json`).

## What changed

| File | Change |
|---|---|
| `apps/desktop/src/characterHub/loadoutSlots.ts` (new) | `FIGURE_DOTS`: one table of slot → (x, y) on a 100 × 200 view box, numbered from 1 in `WORN_SLOTS` order, one dot per place (`placesOf`, the Ring two); `loadoutSlots(model)` → each dot with its slot label ("Ring 1", "Ring 2") and the item worn there or null |
| `apps/desktop/src/characterHub/LoadoutFigure.tsx` (new) | `LoadoutFigure`: one `svg` with `viewBox="0 0 100 200"`, a line figure, each dot a circle with its number; open = `fill="none"` (hollow), in use = filled; theme variables only. `LoadoutSlotTable`: number, slot, item or "Open" (italic, faint) |
| `apps/desktop/src/characterHub/GearScreen.tsx` | the Loadout tab shows `LoadoutBoard` (figure and table side by side) in a box of height `min(34rem, calc(100vh - 14rem))`; the figure keeps a 1:2 box and shrinks with the window, the table scrolls inside |
| `apps/desktop/src/characterHub/gearScreenModel.test.ts` | case 23 "one column: no tables" now allows exactly one table, the Loadout slot table (D-3 layout C put a slot table on that tab; the item lists stay one column) |
| `apps/desktop/src/characterHub/loadoutSlots.test.ts` (new) | 5 cases, below |
| `docs/testing/test-inventory.tsv`, `.md` | new row for `loadoutSlots.test.ts` |

The slots, by name (`awk '/^export const WORN_SLOTS/,/^\];/' apps/desktop/src/characterHub/gearScreenModel.ts | grep -c "slot: '"`
→ 18 entries; 17 body slots plus "No slot"): Main hand, Off hand, Both hands, Shield, Armor, Head, Headband, Eyes,
Shoulders, Neck, Chest, Body, Belt, Wrist, Hands, Ring (two dots), Feet = **18 dots**. "No slot" gets no dot: it is not
a place on the body; worn slotless items are extra rows after the slot table (D-13, E2.2).

## Tests: red, then green

RED (the card's named one: the dot table does not exist). Command:
`scripts/run_tests.sh -- bash -c 'cd apps/desktop && npm ci && npm test -- loadoutSlots gearMoves'` (the guest's fresh
tree had no `node_modules`; `npm ci` first). Output:

```
  code: 'ERR_MODULE_NOT_FOUND',
  url: 'file:///home/ubuntu/trees/stc49-E2.1/apps/desktop/src/characterHub/loadoutSlots'
FAIL src/characterHub/loadoutSlots.test.ts
1/2 test files passed.
```

A second red after the first green: `gearScreenModel.test.ts` case 23, `Error: one column: no side-by-side panels, no
tables` — the new slot table broke the older "no tables" rule; changed in the same commit, reason above.

GREEN / gate: `scripts/run_tests.sh -- bash -c 'cd apps/desktop && npm test -- loadoutSlots gearMoves gearScreenModel gearPlaces gearKind GearDetail; npm run typecheck'`
on `test-01`: `6/6 test files passed.` (gearScreenModel 25 cases, gearPlaces 6, gearKind 6, loadoutSlots 5,
gearMoves, GearDetail); `tsc --noEmit` exit 0, no output.

| Acceptance (`epic-breakdown.md` E2.1) | Assertion in `loadoutSlots.test.ts` |
|---|---|
| every slot of `WORN_SLOTS` has a dot, the Ring two | `dots for <slot>` (per body slot); `one dot per body slot, plus the second ring` |
| no dot is without a slot | `dot <n> sits on a body slot of WORN_SLOTS` |
| a table row with the same number | `table rows match dots by number and slot`; `the Ring has two table rows`; `one table row per dot` |
| worn items fill their dots and rows | `the sword fills Main hand`; `one ring: first place in use, second open`; `a carried rope fills no slot` |
| open vs in use differ not by colour: dot fill mode | `an in-use dot is filled`; `an open dot is hollow`; `the second ring place is hollow` |
| open vs in use: the table's text | `an in-use row names the item`; `an open row says Open` |
| both themes: theme colour variables, no fixed colours | `the figure uses only theme colour variables` |
| the figure scales | `one svg with a view box, so it scales with its box` |
| the Loadout tab shows it | `the Loadout tab shows the figure and the slot table`; `Pack and Stash do not` |
| dots readable | `dots <a> and <b> do not overlap` (at least 9 units apart, radius 4.2) |

## Choices made in this card

- **`needs-todd` (decided, may be overturned), comment on CODEX-58:** D-3 "the page does not scroll" needs
  `CharacterSheet.tsx`, which lane G may not write after E1.1; the Gear tab there has Money, Encumbrance and Market
  above the gear screen. Pick B: CODEX-106 for a card that holds `CharacterSheet.tsx`; this card sizes the figure box
  to the window so the whole figure fits and shrinks.
- Both hands has its own dot, in front of the body between the hands (CODEX-39's open question).
- The figure faces the reader: Main hand on the reader's left, Off hand on the right.
- The model file is `loadoutSlots.ts`, not `loadoutFigure.ts`, so it does not differ from `LoadoutFigure.tsx` only by case.

## Audits (`workflow-instruction.md §6`)

1. Bundle-tag leaks (against `origin/develop`): no output.
2. No-stub (against `origin/develop`): no output.
3. Name guard: this card's diff (against `origin/tranche-49`): `name-terms: stdin 333 lines, 0 hits`, exit 0. Against
   `origin/develop`: 2 hits, the lane N receipts already filed as CODEX-103.
4. Wired integration (the four checks, base `origin/tranche-49`):
   ```
   1: OK_NO_TOKENS
   2: OK_NO_NOOP_HANDLERS
   3: OK_NO_MOCK_LEAKS
   4: OK_NO_WOULD_STRINGS
   ```
5. Write scope (`git diff --name-only origin/tranche-49...`): `GearScreen.tsx`, `LoadoutFigure.tsx`,
   `gearScreenModel.test.ts`, `loadoutSlots.test.ts`, `loadoutSlots.ts` (lane G), `docs/testing/test-inventory.md`,
   `.tsv`, `progress.md`, the retro event file, and this receipt.

## Does not cover

- **Whether the figure looks right.** E6.1 looks at it; the operator sees it in the alpha build.
- **No page scroll.** Not held: CODEX-106. The figure box's height is a CSS expression; no test measures it in a real
  window (E6.2's smoke rows do).
- **A real window, real theme switch, real saved character:** static renders of fixtures only.
- **A worn row of several copies in a one-place slot** fills only that slot's one dot; a ring stack of two fills both.
- **Worn slotless items** (no dot): E2.2.
