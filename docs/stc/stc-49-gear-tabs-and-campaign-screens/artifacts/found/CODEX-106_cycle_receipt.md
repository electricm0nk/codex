# Cycle receipt: CODEX-106, the Gear tab is a column of the window's height (D-3)

- **Card ID:** CODEX-106 (found by E2.1, CODEX-58)
- **Status:** complete
- **Base:** `origin/tranche-49` at `2941b41952`; branch `stc49/CODEX-106`, worktree `.worktrees/stc49-CODEX-106`
  (`git merge-base --is-ancestor origin/tranche-49 HEAD` exit 0).
- **Code commit:** `b2307b7f2a` before the rebase; the landed SHA is the one the push to `tranche-49` reports (named in
  the card's Done comment).
- **Build scope:** the card's gate only (AGENTS.md rule 10): the 33 test files that read `CharacterSheet.tsx`,
  `GearScreen.tsx` or the gear models, plus `npm run typecheck`, through `scripts/run_tests.sh` (it ran on this machine:
  `test-01 held, test-02 held`). This was not the full `npm test` and not the full check, because the pull request
  check runs those.
- **YouTrack:** `Done` at the end step (read back in the lead's answer). Comments by this card: 4 (start, RED+GREEN,
  decision, Done). Tag `needs-todd` marks the decision below.
- **Found cards:** none.
- **Smoke rows this change breaks or needs (for E6.2):** needs E2.1's row (3), "no page scroll on the Gear tab at a
  normal and a small window height". It can now pass. Read `.sheet-mid` `scrollHeight <= clientHeight` with the
  Gear tab open. The lists box is `data-testid="gear-lists"`. Breaks: none known. A row that scrolled the sheet's
  centre column to reach a gear row, the caption or the detail must now scroll `gear-lists` (or the Gear tab box)
  instead. E6.2 checks this against `spec.json`.

## What changed

| File | Change |
|---|---|
| `apps/desktop/src/characterHub/gearLayout.ts` (new) | `GEAR_LAYOUT`: the style model of the column. `area` (the sheet's tab row and box on the Gear tab: `flex: 1 1 0`, `min-height: 0`), `tabBox` (fills it; scrolls only below the least heights), `topRow` (Money, Carried Weight, Market in one wrapping row), `link` (each box between: grows, never below its content), `board` (the figure and slot table: grows, `max-height: 34rem`, `min-height: 10rem`), `lists` (`flex: 1 1 0`, `min-height: 6rem`, `overflow-y: auto`) |
| `apps/desktop/src/characterHub/CharacterSheet.tsx` | on the Gear tab, the tab area and tab box use `GEAR_LAYOUT.area` / `tabBox` (other tabs unchanged); `GearTab` is a column: the top row, then the gear screen taking the rest |
| `apps/desktop/src/characterHub/GearScreen.tsx` | the section and tab panel are growing columns; the Loadout board drops `height: min(34rem, calc(100vh - 14rem))` for `GEAR_LAYOUT.board`; the rows, Pack/Stash tables, caption, detail and dialogs sit in one scrolling box `data-testid="gear-lists"` below the board |
| `apps/desktop/src/characterHub/gearLayout.test.ts` (new) | 5 cases, below |
| `docs/testing/test-inventory.tsv`, `.md` | new row for `gearLayout.test.ts` (`python3 scripts/test_inventory.py check` → `ok: 1434 units = 1434 inventory rows`) |
| `progress.md` | `## DISCOVERED` line for the decision |

Why the page now has nothing to scroll: the sheet's centre column (`SheetFrame`, `overflow-y: auto`) scrolls only
when its children are taller than it. On the Gear tab the last child is `flex: 1 1 0; min-height: 0`, so it takes
exactly the height left under the name, stat block and tab row. Every box inside it grows into that height. The
lists box takes what the board leaves.

## Tests: red, then green

RED 1 (the layout model does not exist):
`scripts/run_tests.sh -- bash -c 'cd apps/desktop && (test -d node_modules || npm ci --silent) && npm test -- gearLayout'`

```
Error [ERR_MODULE_NOT_FOUND]: Cannot find module '.../apps/desktop/src/characterHub/gearLayout' imported from .../gearLayout.test.ts
FAIL src/characterHub/gearLayout.test.ts
0/1 test files passed.
```

RED 2 (the model exists, the screen does not use it): `npm test -- gearLayout` →
`Error: loadout: the gear screen is a growing column`. After `GearScreen.tsx` was wired: `Error: the sheet reads the
gear layout` (the sheet's assertions, before `CharacterSheet.tsx` was changed).

GREEN / gate: `scripts/run_tests.sh -- bash -c 'cd apps/desktop && npm test -- MarketButton gearSellHoldsUnderCashless gearIcons sheetLayout SystemMarketDialog gearPack skillsModel MarketDialog SheetFrame gearWear statLine RestText GearDetail featsTabModel loadoutList gearLayout PrintDialog loadoutSlots gearKind ProgressionDrawer classFeaturesModel gearScreenModel gearStash starfinderSheet CustomizeCopyDialog sellNamesTheCopy AppMenu customItemsExchangeModel squareBlock textBoxesUseMarkdownField gearMoves gearPlaces gearOneTimeMove; npm run typecheck'`
→ `33/33 test files passed.`. The first typecheck found 2 `TS2339` errors in the new test (`board.height` on the
narrow type). I typed the two locals as `CSSProperties`, and the re-run gave `gearLayout` `1/1 test files passed.`
and `tsc --noEmit` exit 0. The list of files is
`grep -rlE "CharacterSheet\.tsx|GearScreen" apps/desktop/src --include=*.test.ts` (30 files) plus `gearMoves`,
`gearPlaces` and `gearOneTimeMove`.

| Acceptance (CODEX-106) | Assertion in `gearLayout.test.ts` |
|---|---|
| Gear tab: a column of the window's height, so the page does not scroll | `the Gear tab area is a column that takes the rest of the centre column`; `the area may shrink to the window, so the centre column never overflows`; `on the Gear tab the tab area takes the rest of the centre column` |
| the gear screen takes what is left | `the Gear tab is a column: money, weight and Market in one row on top`; `the gear screen takes the rest`; `<tab>: the gear screen is a growing column`; `<tab>: its tab panel is a growing column` |
| the lists scroll in their own boxes | `the lists scroll inside their own box`; `<tab>: the lists sit in their own scrolling box`; `loadout: the wearables list scrolls in the lists box`; `pack/stash: the table scrolls in the lists box` |
| the whole figure in view, shrinking with the window | `loadout: the figure sits above the lists box, not in it`; `the figure board grows into the height left`; `up to the figure's full size`; `its height comes from the column, not from a guess at the window` |

## Audits (on this card's diff, `origin/tranche-49...HEAD`; the diff against `origin/develop` also holds the whole tranche)

1. Bundle-tag leaks (against `origin/develop`, `':!docs/stc'`): no output.
2. No-stub grep: no output.
3. Name guard: `name-terms: stdin 287 lines, 0 hits`, exit 0.
4. Wired integration, four checks: `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
5. Write scope: `CharacterSheet.tsx`, `GearScreen.tsx`, `gearLayout.ts`, `gearLayout.test.ts`,
   `test-inventory.tsv/.md`, plus this receipt, `progress.md` and the retro event file. These are the files the
   dispatch granted (`CharacterSheet.tsx` and the gear screen layout files). `CharacterHubPage.tsx` and
   `PackBuildScreen.tsx` are not touched.

## Choices made in this card

- **`needs-todd` (decided, may be overturned), comment on CODEX-106:** D-3's "no page scroll" and "no minimum
  window size" meet at a short window. Pick A: below the least heights (board 10rem, lists 6rem), the Gear tab's own
  box scrolls, never the sheet's centre column. B (the centre scrolls again) and C (clip) were rejected.
- Money, Carried Weight and the Market sit in one wrapping row on the Gear tab. Stacked, they took the height the
  figure needs.
- The style model is a new lane-G file (`gearLayout.ts`) so a node test can read it without loading the whole sheet.

## Does not cover

- No browser ran. The proof covers the style model, the server-rendered markup and the sheet's source. It does not
  measure real pixel heights. Whether the centre column has nothing to scroll at a given window size, and at which
  height the Gear tab box starts to scroll, are untested here. E6.2's smoke row (3) measures them in the app.
- `flex: 1 1 0` with `min-height: auto` on the links depends on the webview's flexbox. The standard behaviour is
  assumed and was not checked on WebKitGTK or WebView2.
- The print path is not checked: `renderTabContent` also feeds the printed tab sections, and the gear screen is
  `no-print`. The top row's flex wrap in print is not checked either.
- The other sheet tabs are unchanged and still scroll the centre column, as before.
