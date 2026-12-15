# Cycle receipt: E1.3 Move rules

- **Card ID:** CODEX-57 (E1.3)
- **Status:** complete
- **Base:** `origin/tranche-49` at `9567fe934d`; branch `stc49/E1.3`, worktree `.worktrees/stc49-E1.3`
  (`git merge-base --is-ancestor origin/tranche-49 HEAD` exit 0).
- **Code commit:** `16a68b7668` before the rebase; the landed SHA is the one the push to `tranche-49` reports (named in
  the card's Done comment).
- **Build scope:** the card's gate only (`epic-breakdown.md §3`, AGENTS.md rule 10): the five gear test files and
  `npm run typecheck`, through `scripts/run_tests.sh` (it ran here: `test-01 held, test-02 held`), at `9567fe934d` plus
  the content of `16a68b7668`. Not the full `npm test` and not the full check: the pull request check runs those.
- **YouTrack:** `Done` at the end step (read back in the lead's answer); comments by this card: 3 (start, RED+GREEN,
  Done). No `needs-todd`: no ruling was needed.
- **Found cards:** none made. Audit 3 (name guard) on the tranche diff against `origin/develop` has 2 hits, both in
  `artifacts/epic_4/CODEX-65_cycle_receipt.md` and `CODEX-66_cycle_receipt.md` (lane N), already filed as CODEX-103.
  On this card's own diff it has 0 hits.
- **Smoke rows this change breaks or needs:** none. No screen calls the new functions yet: E2.3 (wear, swap, ring,
  hands, put back) and E3.3 (pack icon) wire them, and name their smoke rows for E6.2.

## What changed

| File | Change |
|---|---|
| `apps/desktop/src/characterHub/gearMoves.ts` (new) | `wearPlan(model, row, takeOff?)` → moves in order (occupants out, then the item on) and `cameOff`, or `ask` with the two rings, or `none` with why; `inTheWay(worn, slot)`, the mirror of the engine's `slot_conflict`; `mostRoom(model, row)` → the carried container with the most weight left, or `none` with the reason; `putBack(done)` → the moves that undo the occupants' moves, last first |
| `apps/desktop/src/characterHub/gearScreenModel.ts` | `placesOf` exported (the Ring holds two), so the mirror uses the screen's one capacity rule |
| `apps/desktop/src/characterHub/gearMoves.test.ts` (new) | 10 cases, below |
| `docs/testing/test-inventory.tsv`, `.md` | new row for `gearMoves.test.ts` |

`doubleClickTarget` is unchanged: the screen still uses it until E2.3 replaces the call (E2.3's RED is "the action
sends the occupant to Carried").

## Tests: red, then green

RED (the card's named one). `gearMoves.ts` first held today's behaviour: `wearPlan` built from `doubleClickTarget`,
the occupant to Carried, as `GearScreen.tsx` does with `swapOut`. Command:
`scripts/run_tests.sh -- bash -c 'cd apps/desktop && npm test -- gearMoves'`. Output:

```
Error: swap from a container: the occupant goes into that container first, then the incoming item on: expected Iron Helm -> inside:item:backpack; Silver Helm -> slot:head, got Iron Helm -> carried; Silver Helm -> slot:head
FAIL src/characterHub/gearMoves.test.ts
0/1 test files passed.
```

GREEN: same command, `PASS src/characterHub/gearMoves.test.ts`, `1/1 test files passed.`

Gate: `scripts/run_tests.sh -- bash -c 'cd apps/desktop && npm test -- gearMoves gearScreenModel gearPlaces gearKind GearDetail && npm run typecheck'`
exit 0; `5/5 test files passed` (gearScreenModel 25 cases, gearPlaces 6, gearKind 6, GearDetail, gearMoves); `tsc
--noEmit` no output.

Each acceptance item, by the assertion message in `gearMoves.test.ts`:

| Acceptance (`epic-breakdown.md` E1.3) | Assertion |
|---|---|
| empty slot | `empty slot: the item goes on, nothing else moves` |
| swap from a container | `swap from a container: the occupant goes into that container first, then the incoming item on` |
| swap from the Stash | `swap from the Stash: the occupant goes to the Stash` |
| ring with one place free | `ring: one place free → on, Ring A stays` |
| ring with both in use → ask, with the two rings | `ring: both in use → ask, with the two rings`; `ring: the answer takes off the chosen ring` |
| two-handed weapon over a sword and a shield | `hands: a two-handed weapon pushes out the sword and the shield, then goes on`; `hands: both are named` |
| shield over an off-hand item | `hands: a shield pushes out only the off-hand item` |
| the mirror pinned to each case of the Rust rule | `mirror of slot_conflict: …`, one per assertion of `slot_conflict_the_check_over_slots_alone` (`src/rules_core/body_slots.rs`): 14 cases |
| most room among three containers | `most room: among three carried containers the one with the most weight left …` |
| no limit beats a limit | `most room: no limit beats a limit` |
| no carried container → none, with the reason | `most room: no carried container → none, with the reason` |
| a failed second call → the moves that put the occupants back | `failed second call: the occupants go back, last moved first` |

"Each failing without its rule": a mutation pass (`/tmp/claude-1000/s/704223707039/scratchpad/mut.sh`, run through
`scripts/run_tests.sh`, each mutation applied to `gearMoves.ts`, the test run by `tsx`, the file restored):

```
swap-dest-carried => Error: swap from a container
no-swap => Error: swap from a container
ring-no-ask => Error: ring
ring-ignore-answer => Error: ring
shield-no-offhand => Error: hands
twohand-main-only => Error: hands
unlimited-zero => Error: most room
most-room-first => Error: most room
carried-only => Error: most room
putback-no-reverse => Error: failed second call
self-allowed => PASSED (mutation survived)
```

The one survivor was a redundant check (the item itself is already excluded by `moveTargets`); it was deleted, not
tested. 10 of 11 mutations killed; the 11th removed code that did nothing.

## Choices made in this card

- A container whose capacity is `unstated` counts as **no limit**, like `unlimited` (D-9 "a container with no weight
  limit counts as the most room"; an unstated limit is no stated limit).
- When every carried container is past capacity, the pick is still the one with the most weight left (the least
  over), and the move goes there (D-9: "it goes into that container anyway"); the tag is the engine's `over` flag after
  the move (E3.3).
- The pack icon's reason text: "No carried container to put it in. Wear or carry a container first."
- A one-handed weapon goes to the main hand when the engine would fill it, else the off hand (the engine's `occupy`).

## Audits (`workflow-instruction.md §6`)

1. Bundle-tag leaks (against `origin/develop`): no output.
2. No-stub (against `origin/develop`): no output.
3. Name guard: against `origin/develop` 2 hits, both in lane N's receipts (CODEX-103, above); against
   `origin/tranche-49` (this card's diff): `name-terms: stdin 364 lines, 0 hits`, exit 0.
4. Wired integration (the four checks, base `origin/tranche-49`):
   ```
   1: OK_NO_TOKENS
   2: OK_NO_NOOP_HANDLERS
   3: OK_NO_MOCK_LEAKS
   4: OK_NO_WOULD_STRINGS
   ```
5. Write scope (`git diff --name-only origin/tranche-49...`): `gearMoves.test.ts`, `gearMoves.ts`,
   `gearScreenModel.ts`, `docs/testing/test-inventory.md`, `.tsv`, and this receipt: lane G files plus the card's
   receipt and inventory row.

## Does not cover

- **No screen uses these functions yet.** Whether a real wear makes these calls is E2.3's proof; the pack icon is
  E3.3's.
- **The slot override** ("Ignore body slot limits"): `wearPlan` still swaps when it is on; the card's rules do not say
  what it should do then.
- **A worn row of several copies** in the way: the plan moves one piece of it, not every copy in the way.
- **An `equipped` row with a real slot** is counted in the way, as the engine counts every worn item by its own slot;
  no test has such a row.
- **The engine's hands rule past the 14 pinned cases**: the mirror is pinned to the Rust test's cases only; the final
  wear call still goes through the backend, which blocks what the mirror missed.
- **The message when a put-back also fails** ("what is where"): that is the screen's, E2.3.
- **A real saved or imported character**: fixtures only.
