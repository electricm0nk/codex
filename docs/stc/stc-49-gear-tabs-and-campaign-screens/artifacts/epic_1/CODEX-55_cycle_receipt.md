# Cycle receipt: E1.1 Three tabs and the place rule

- **Card ID:** CODEX-55 (E1.1)
- **Status:** complete
- **Base:** `origin/tranche-49` at `0896d585fd`; branch `stc49/E1.1`, worktree `.worktrees/stc49-E1.1`
  (`git merge-base --is-ancestor origin/tranche-49 HEAD` exit 0). Rebased on `06ba20718e` before the push.
- **Code commit:** `f1b99265aa` on `tranche-49` (first rebased as `5bcdfc8bc1`, rebased again on E4.3 `50e239b010` at push; `git diff --name-only 5bcdfc8bc1 f1b99265aa` names only E4.3's files and the two inventory files). Receipt `6dfbe1a61c`; the inventory render fix after it.
- **Build scope:** the card's gate only (`epic-breakdown.md §3`, AGENTS.md rule 10): the three touched test files
  plus `npm run typecheck`, through `scripts/run_tests.sh`, at `5bcdfc8bc1`. Not the full `npm test` and not the
  full check: the pull request check runs those.

## What changed

| File | Change |
|---|---|
| `apps/desktop/src/characterHub/gearPlaces.ts` (new) | `gearPlaces(rows, slotlessWearable?)`: one place per row (`worn`, `pack`, `stash`, `looseWearable`, `toMove`), per `technical-design.md §2.1`; `tabOfPlace`; `GEAR_TABS`; `tabKeyStep` (arrows wrap, Home, End) |
| `apps/desktop/src/characterHub/GearScreen.tsx` | `GearPanels` takes `tab` / `onTab`; renders a `role="tablist"` row (Loadout, Pack, Stash; `aria-selected`, roving `tabIndex`, arrow keys move and focus) and a `role="tabpanel"`; each section keeps only the top-level rows whose place names the open tab; an empty section shows only on its home tab (slots and Equipped on Loadout, Carried on Pack, Not Carried on Stash); the set picker shows on Loadout only. `GearScreen` holds the tab state (starts on Loadout). The rows are the screen's existing row component, unchanged |
| `apps/desktop/src/characterHub/gearPlaces.test.ts` (new) | the place test |
| `apps/desktop/src/characterHub/gearScreenModel.test.ts` | the five `GearPanels` renders now read all three tabs in order (`allTabs`), because the screen renders one tab at a time and the old assertions span locations now on different tabs; new case 25 for the tab row |
| `apps/desktop/src/characterHub/GearDetail.test.ts` | its two `GearPanels` renders pass `tab: 'pack'` (their rows are carried in no container and wear nowhere, so their place is Pack) |
| `docs/testing/test-inventory.tsv`, `.md` | new row for `gearPlaces.test.ts`; `gearScreenModel.test.ts` evidence 24 → 25 cases |

`CharacterSheet.tsx` was not touched: the tab state lives in `GearScreen`, so the mount needed no change.

## Test names, red then green

- **RED** (before `gearPlaces.ts` existed): `scripts/run_tests.sh -- bash -c 'cd apps/desktop && npm test -- characterHub/gearPlaces'`
  → `ERR_MODULE_NOT_FOUND ... src/characterHub/gearPlaces` / `FAIL src/characterHub/gearPlaces.test.ts` / `0/1 test files passed.`
  The test failed to import the place function: the reason the card names.
- **GREEN** at `5bcdfc8bc1`, run here (`run_tests.sh: running here (test-01 held, test-02 held)`):
  `npm test -- characterHub/gearPlaces characterHub/gearScreenModel characterHub/GearDetail` →
  `gearPlaces.test.ts: 6 cases passed`, `gearScreenModel.test.ts: 25 cases passed`, `GearDetail.test.ts: all assertions passed`,
  `3/3 test files passed.`, exit 0; `npm run typecheck` exit 0. (The same set was green on guest test-02 before the rebase.)
- `GearDetail.test.ts` went red once after the screen change (`aSelectedRowIsMarkedAndItsPanelMountsUnderTheTables`: its
  rows render on Pack, the default tab is Loadout); fixed in the same commit by passing `tab: 'pack'`.

## Acceptance

| Item | Holds | Evidence |
|---|---|---|
| A held list with one row of each `LocationDto` kind, a nested container under a carried one and under a not-carried one; the place of each is checked | yes | `gearPlaces.test.ts`: 16 rows; kinds `carried,equipped,inside,notCarried,slot` asserted; Belt Pouch (container) inside the carried Backpack, Trail Rations inside it → `pack`; Sack (container) inside the not-carried Chest, Torch inside it → `stash`; also a worn container (Bandolier → `pack`, its Flask → `pack`), a missing container and a two-row cycle (→ `toMove`, no loop) |
| Every row has exactly one place | yes | `places.size === model.rows.length` (a `Map` by row id holds one value per row); every row's expected place asserted by name |
| The existing gear model tests still pass, or are changed in the same commit with the reason | yes | changed in `5bcdfc8bc1`, reason above; 25 of 25 cases pass |
| Tab row keyboard-usable (`role="tablist"`) | yes | case 25 of `gearScreenModel.test.ts`; `tabKeyStep` cases in `gearPlaces.test.ts` |
| The set picker on the Loadout tab | yes | case 25: `gear-set-select` on Loadout, absent on Pack and Stash |

## Audits (`workflow-instruction.md §6`, diff against `origin/develop`)

1. Bundle-tag leaks: printed nothing.
2. No-stub grep: printed nothing.
3. Name guard: `name-terms: stdin 2275 lines, 0 hits`, exit 0.
4. Wired integration (`no-stub-mvp-doctrine.md` per-cycle audit, base `origin/develop`):
   ```
   1:
   OK_NO_TOKENS
   2:
   OK_NO_NOOP_HANDLERS
   3:
   OK_NO_MOCK_LEAKS
   4:
   OK_NO_WOULD_STRINGS
   ```
5. Write scope: `git diff --name-only origin/tranche-49...` before the receipt = the 7 files above, all lane G
   (`characterHub/GearScreen.tsx`, `gear*.ts` and tests, `GearDetail` test) plus the inventory rows.

## Package rows

- **YouTrack:** CODEX-55 `Done` (read back after the end step); comments: start, red, green, done.
- **Found cards:** none.
- **Smoke rows this change breaks or needs** (for E6.2): every gear row of `apps/desktop/scripts/ui-smoke/spec.json` that
  acts on a row whose place is Pack or Stash now needs a click on `gear-tab-pack` / `gear-tab-stash` first (the screen
  opens on Loadout and renders one tab). Rows that name `gear-` testids (command: a Python scan of `spec.json` for
  `gear-(row|location|set|container|filter|move|drop|sell|discard|over)`), 13: `sheet-gear-filter-equipped`,
  `sheet-gear-move-to-slot-ac`, `sheet-gear-move-to-carried`, `sheet-gear-set-create-activate`,
  `sheet-gear-container-nest`, `sheet-gear-container-tables`, `sheet-gear-container-table-discard`,
  `sheet-gear-discard-filled-container-asks-empty-first`, `sheet-gear-container-over-capacity`,
  `sheet-gear-drop-not-carried`, `sheet-gear-discard-confirm`, `sheet-gear-move-to-slot-kinds`, `sheet-gear-sell-window`.
  The smoke run was not made here (E6.2's), so which of the 13 actually break is not measured.
- **Does not cover:**
  - Slotless wearables: until E1.2 gives the data rule, `gearPlaces` is called with no `slotlessWearable` predicate, so a
    carried, slotless, non-container row (a bandolier that is not a container, a shirt) is `toMove` and shows on Pack,
    not `looseWearable` on Loadout. The predicate seam is tested (`withRule` case); E1.2 passes the rule in `GearPanels`.
  - `toMove` rows show on Pack inside the existing "Carried" section, not under a "Not packed" header; E3.4 moves them
    and owns the "Not packed" group (`technical-design.md §2.6`).
  - The Loadout *list* of every wearable with a where-tag (D-13) is E2.2; this card shows each row once, on its own tab.
  - Keyboard focus moving is `document.getElementById(...).focus()`; static render tests cannot run it; no DOM test.
  - Stacks: a row is placed by its location as the engine reports it for the whole stack; mixed-location stacks do not
    exist on the wire (`PlacedEquipmentCopyDto` has one `location`).
