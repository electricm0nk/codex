# Cycle receipt: E2.2 Loadout list and sets

- **Card ID:** CODEX-59 (E2.2)
- **Status:** complete
- **Base:** `origin/tranche-49` at `0bbff83e2d`; branch `stc49/E2.2`, worktree `.worktrees/stc49-E2.2`
  (`git merge-base --is-ancestor origin/tranche-49 HEAD` exit 0).
- **Code commit:** the landed SHA is the one the push to `tranche-49` reports (named in the card's Done comment).
- **Build scope:** the card's gate (`epic-breakdown.md §3`, AGENTS.md rule 10): `cd apps/desktop && npm test` and
  `npm run typecheck`, through `scripts/run_tests.sh` (guest `test-01`), at `0bbff83e2d` plus this card's tree. Not the
  full check: the pull request check runs it.
- **YouTrack:** `Done` at the end step (read back in the agent's answer); comments by this card: 3 (start, RED, Done).
- **Found cards:** none made. The name guard's 2 hits against `origin/develop` are the lane N receipts, already
  CODEX-103.
- **Smoke rows this change breaks or needs (for E6.2):** needs (1) the Loadout list shows a stashed wearable with the
  tag "Stash" and leaves out a non-wearable (a rope); (2) a worn backpack is a "No slot" row at the end of the slot
  table (`data-testid="loadout-extra-<row id>"`); (3) set pick / new / rename / delete on the Loadout tab. Breaks: any
  row that reads `gear-location-slot-*` or `gear-location-equipped` on the Loadout tab (those sections are gone from
  Loadout; `grep -c "gear-location" apps/desktop/scripts/ui-smoke/spec.json` → 0 today, so none known).

## What changed

| File | Change |
|---|---|
| `apps/desktop/src/characterHub/loadoutList.ts` (new) | `loadoutList(model, slotlessWearable)`: rows that take a slot, are worn, or are slotless wearables (E1.2's `isSlotlessWearable`), from every place, sorted by `WORN_SLOTS` index of the row's slot (`none` is last there), ties in held order; each with a where-tag: "Worn" (slot, equipped), the container's name (inside), "Stash" (not carried), "Carried, not worn" (carried). `wornSlotless(model)`: rows whose location is `equipped` |
| `apps/desktop/src/characterHub/LoadoutFigure.tsx` | `LoadoutSlotTable` takes `extra` rows: after the slot rows, one row each, no number, slot "No slot", the item's name |
| `apps/desktop/src/characterHub/GearScreen.tsx` | the Loadout tab renders the list (each row the same selectable, draggable row with its buttons, plus a `loadout-where` tag) instead of the location sections; `LoadoutBoard` passes `wornSlotless(model)` to the table; the set picker is unchanged on this tab |
| `apps/desktop/src/characterHub/gearScreenModel.test.ts` | case 3 (view) reads the slot table instead of the `gear-location-slot-ring` section; case 25: the stashed shield is on Stash **and** on the Loadout list (D-13: a second view, technical-design §2.1), and Loadout has no location sections |
| `apps/desktop/src/characterHub/loadoutList.test.ts` (new) | 5 cases, below |
| `docs/testing/test-inventory.tsv`, `.md` | new row for `loadoutList.test.ts` |

## Tests: red, then green

RED (the card's named one: the list function returns the rope). The first `loadoutList` returned every held row.
`scripts/run_tests.sh -- bash -c 'cd apps/desktop && npm ci; npm test -- loadoutList'`:

```
Error: the rope is not on the Loadout list: Rope, Potion of Cure Light Wounds, Ring of Swimming, Backpack, Ring of Protection, Helmet, Gauntlets
0/1 test files passed.
```

Second red after the first green run: `gearScreenModel.test.ts` "view: tree location testids" (the Loadout tab no
longer has slot sections) and then "tabs: item:cloak_of_resistance-1-0 shows on loadout only" — a worn slotless cloak
had no wearable rule in that fixture; fixed in code (a worn row is wearable), not in the test. My own fixture order for
two rings of one slot was wrong in the first draft of the test (held order, not name order); corrected in the test.

GREEN (gear files): `npm test -- characterHub/gear characterHub/loadout characterHub/Loadout characterHub/GearDetail`
→ `8/8 test files passed.` (gearScreenModel 25 cases, loadoutList 5, loadoutSlots 5, gearPlaces 6, gearKind 6,
gearMoves, GearDetail, gearSellHoldsUnderCashless); `tsc --noEmit` exit 0.

Gate (whole desktop `npm test` + typecheck): `scripts/run_tests.sh -- bash -c 'cd apps/desktop && npm test; npm run typecheck'`
on guest `test-01` at `0bbff83e2d` plus this card's tree (the code of `2232beb967`) → `248/248 test files passed.`,
`TEST=0`; `tsc --noEmit` `TC=0`.

| Acceptance (`epic-breakdown.md` E2.2) | Assertion in `loadoutList.test.ts` |
|---|---|
| rope and potion are not in the list | `the rope is not on the Loadout list`; `the potion is not on the Loadout list`; `the tab leaves out the rope and the potion` |
| the order is by slot | `order by slot` (Helmet, Gauntlets, Ring, Ring, Backpack); `the tab lists the rows in slot order` |
| each tag is right | `where-tags` (Stash, Carried not worn, Backpack, Worn, Worn); `every list row carries its where-tag` |
| the backpack is an extra slot table row | `worn slotless rows`; `one extra slot-table row`; `the extra row names the backpack and no slot`; `extra rows come after the slot rows` |
| the existing set tests pass | `gearScreenModel.test.ts` "view: the set picker lists the sets", "tabs: the set picker is on Loadout only"; `the set picker is on the Loadout tab` |
| no Carried / Not carried break | `no location sections on Loadout`; `tabs: Loadout is one list, no location sections` |

## Choices made in this card

- A worn row (slot or equipped) is on the list even when no data rule calls it wearable: it is worn, so it is wearable.
- Inside one slot the rows keep the held order (no sub-sort; the card did not ask for one).
- An item in a container nested in the Stash is tagged with its container's name, not "Stash" (the card lists the
  container's name as the tag of an item in a container).
- The list rows keep the `gear-row-<id>` testid, so the same item has that testid on Loadout and on its own tab.
- The Loadout tab's slot sections were drop targets; they are gone with the sections. Wearing still runs from Move to
  and from a double-click or Enter; the drop on the figure is E2.3.

## Audits (`workflow-instruction.md §6`)

1. Bundle-tag leaks (against `origin/develop`): no output.
2. No-stub (against `origin/develop`): no output.
3. Name guard: this card's diff against `origin/tranche-49`: `name-terms: stdin 349 lines, 0 hits`, exit 0. Against
   `origin/develop`: 2 hits, both in the E4.2 / E4.3 receipts (lane N), already CODEX-103.
4. Wired integration (the four checks, base `origin/tranche-49`):
   ```
   1: OK_NO_TOKENS
   2: OK_NO_NOOP_HANDLERS
   3: OK_NO_MOCK_LEAKS
   4: OK_NO_WOULD_STRINGS
   ```
5. Write scope (`git diff --name-only origin/tranche-49...`): `GearScreen.tsx`, `LoadoutFigure.tsx`,
   `gearScreenModel.test.ts`, `loadoutList.ts`, `loadoutList.test.ts` (lane G), `docs/testing/test-inventory.md`,
   `.tsv`, and this receipt.

## Does not cover

- **A real catalog.** The test uses the real `isSlotlessWearable` rule with an empty catalog (the backpack is wearable
  because the engine weighs it as a container). Catalog-tagged slotless wearables (clothing, tattoos) are covered by
  `gearKind.test.ts`, not here.
- **Any row whose slot is not in `WORN_SLOTS`** would sort first (index -1); `BodySlotDto` has no such value today.
- **The look of the tag and the extra rows,** a real window, a real saved character: static renders of fixtures only.
- **The set picker's writes:** unchanged code; covered by the existing tests, not re-proven here.
