# Cycle receipt: CODEX-107, a worn item comes off into a container or the Stash, never to "Carried" (D-4, D-9)

- **Card ID:** CODEX-107 (found by E6.1, CODEX-72). Lane G.
- **Status:** complete
- **Base:** `origin/tranche-49` at `665a7aa0ef`; branch `stc49/CODEX-107`, worktree `.worktrees/stc49-CODEX-107`
  (`git merge-base --is-ancestor origin/tranche-49 HEAD` exit 0).
- **Code commit:** `03265d18cb` before the rebase; the landed SHA is named in the card's Done comment.
- **Build scope:** the card's gate only (AGENTS.md rule 10): the 10 gear test files and `npm run typecheck`, through
  `scripts/run_tests.sh` on guest `test-02` (`test-01` held), result id `20261214T043948Z-941858`, 21 s, exit 0. Not
  the full `npm test`, not the full check: the pull request check runs those.
- **YouTrack:** `Done` at the end step (read back in the lead's answer). Comments by this card: 4 (start, RED/GREEN
  plus decision, Done). Tag `needs-todd` marks the decision below.
- **Found cards:** none.
- **Smoke rows this change breaks or needs (for E6.2):** breaks `sheet-gear-move-to-carried` (`spec.json` line 6116:
  "Move Buckler to" then "Carried"; the menu no longer offers Carried for a buckler). Command:
  `grep -n '"target": "Carried"' apps/desktop/scripts/ui-smoke/spec.json`. Needs: a row that double-clicks a worn item
  and expects it "In <container>" (or in the Stash with no carried container).
- **Does not cover:** the drag-and-drop path is checked through `dropTarget` only, not a real drag in the app; the
  screen's wiring of `slotlessWearable` into the Move to menu and drop zones is checked by `tsc` and by reading, not
  by a render test (the catalog-driven rule is absent in static renders); no in-app run.

## Decision (`needs-todd`, decided and continued)

"Carried" stays in Move to (and as a drop target) **only for a slotless wearable** (`isSlotlessWearable`, the same data
rule as the place rule and the one-time move): under D-10 a belt pouch or backpack carried in no container is worn,
and Move to "Carried" is the way to take one out of a container and wear it. Every other row loses "Carried" (D-4).
Options A/B/C and the pick are on CODEX-107.

## What changed

| File | Change |
|---|---|
| `apps/desktop/src/characterHub/gearScreenModel.ts` | `moveTargets(model, row, slotlessWearable = () => false)`: the Carried section is skipped unless the row has slot `none` and is a slotless wearable. `dropTarget` passes the rule through. `doubleClickTarget` worn branch: `mostRoom` (the pack icon's rule, D-9) gives `Into <container>`; with no carried container, `notCarried` labelled `Stash` (D-10). |
| `apps/desktop/src/characterHub/GearScreen.tsx` | `MoveToMenu`, both `dropTarget` calls and the drop's label lookup get `props.slotlessWearable`; the activate comment no longer says "goes to Carried". |
| `apps/desktop/src/characterHub/gearScreenModel.test.ts` | line 495 changed (worn ring, no container -> Stash); new: worn sword -> the `mostRoom` container; belt pouch offered Carried only with the rule; worn sword and stashed shield offered no Carried; a worn sword dropped on Carried -> null. |

No new test file, so no inventory row (the `gearScreenModel.test.ts` row still reads true: 25 cases).

## Tests: red, then green

RED: `scripts/run_tests.sh -- bash -c 'cd apps/desktop && (test -d node_modules || npm ci --silent --no-audit --no-fund) && npm test -- gearScreenModel'`

```
Error: targets: no "Carried" without the slotless-wearable rule: nothing is carried in no container (D-4)
    at .../gearScreenModel.test.ts:121:1
FAIL src/characterHub/gearScreenModel.test.ts
0/1 test files passed.
```

GREEN / gate: `scripts/run_tests.sh -- bash -c 'cd apps/desktop && ... && npm test -- gearScreenModel gearIcons gearMoves gearOneTimeMove gearPlaces gearWear gearPack gearStash gearLayout gearKind && npm run typecheck'`
-> `10/10 test files passed.`, `tsc --noEmit` exit 0 (test-02).

| Acceptance (CODEX-107) | Assertion in `gearScreenModel.test.ts` |
|---|---|
| Enter / double-click on a worn item does what the pack icon does (most room) | `double-click: a worn item goes into the carried container with the most room, as the pack icon does (D-9)` |
| ... else the Stash | `double-click: a worn item with no carried container goes to the Stash (D-9, D-10)` (was line 495, "goes to Carried") |
| no "Carried" target in `moveTargets` | `targets: no "Carried" without the slotless-wearable rule ...`; `targets: a worn sword is offered no "Carried" (D-4, D-9)`; `targets: a stashed shield is offered no "Carried" (D-4)`; `drop: a worn sword dropped on Carried moves nowhere (D-4)` |
| (decision) a slotless wearable can still be worn out of a container | `targets: a slotless wearable goes out of the container to Carried, worn (D-10)` |

## Audits (on this card's diff, `origin/tranche-49...HEAD`)

1. Bundle-tag leaks: no output.
2. No-stub grep: no output.
3. Name guard: `name-terms: stdin 169 lines, 0 hits`, exit 0.
4. Wired integration four checks: `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
5. Write scope: `GearScreen.tsx`, `gearScreenModel.test.ts`, `gearScreenModel.ts` (lane G), plus this receipt,
   `progress.md` and the retro event file.
