# Cycle receipt: E2.3 Wear and take off

- **Card ID:** CODEX-60 (E2.3)
- **Status:** complete
- **Base:** `origin/tranche-49` at `b862bebcd3`; branch `stc49/E2.3`, worktree `.worktrees/stc49-E2.3`
  (`git merge-base --is-ancestor origin/tranche-49 HEAD` exit 0).
- **Code commit:** `aa3a7b859a` on the branch before the rebase; the landed SHA is the one the push to `tranche-49`
  reports (named in the card's Done comment).
- **Build scope:** AGENTS.md rule 10 as the dispatch states it: the unit tests of the files this card changes, plus
  the type check, through `scripts/run_tests.sh` (guest `test-02`), at `b862bebcd3` plus this card's tree. Not the whole
  `npm test` and not the full check: the pull request check runs them.
- **YouTrack:** `Done` at the end step (read back in the agent's answer); comments by this card: 3 (start, RED, Done).
- **Found cards:** none made. The name guard's 2 hits against `origin/develop` are in
  `artifacts/epic_4/CODEX-65_cycle_receipt.md` (lane N), already CODEX-103.
- **Smoke rows this change breaks or needs (for E6.2):** needs (1) **wear by button**: select a stashed helmet on the
  Loadout tab, press `data-testid="gear-wear"`, the helmet's slot row in `loadout-slot-table` names it; (2) **swap**:
  with a helmet worn, wear a second helmet from a container; the first is now in that container and
  `data-testid="gear-wear-note"` names it; (3) **the ring question**: with two rings worn, wear a third;
  `data-testid="gear-ring-question"` names both; `gear-ring-off-<row id>` takes that ring off. Optional: a drag onto
  `data-testid="loadout-figure-drop"` wears the item. Breaks: a row that expects a double-click on a stashed or carried
  item with a full slot to send the occupant to Carried (it now goes where the incoming item came from);
  `grep -c "dblclick\|swapOut" apps/desktop/scripts/ui-smoke/spec.json` → 0 today, so none known.

## What changed

| File | Change |
|---|---|
| `apps/desktop/src/characterHub/gearWear.ts` (new) | `wearItem(model, row, calls, takeOff?)`: E1.3's `wearPlan`, made one move call at a time. Each move finds the row in the held list read again after the last call (same item, bonus, name and expected place; its own copy key when still there), so no copy key is reused. A refused, thrown or lost call stops the wear: `putBack` moves the already-moved items back, last first, and the result carries the backend's message; if a put-back fails too, the message adds that failure and "Now: <item>: <where>" for each item involved. A ring question comes back as `ask` with both rings; slotless comes back with the reason. Success: a note "Took off A, B; moved to <where the item came from>." |
| `apps/desktop/src/characterHub/GearScreen.tsx` | `GearPanels`: new `onWear` and `notice` props. A drop anywhere on the figure (`loadout-figure-drop`) wears the dragged item; a **Wear** button on the selected row that can be worn; Enter or a double-click on a row that is not worn wears it (a worn row still goes to Carried, as before). The ring question is a small dialog naming both rings, one button each, and Cancel. The note shows under the refusal line. `GearScreen` wires `onWear` to `wearItem` with the move command through the sheet's `onChange` (backend message word for word) and `load` as the re-read. The old `swapOut` path (occupant to Carried in one write) is gone from `onMove`. |
| `GearDetail.test.ts`, `gearKind.test.ts`, `gearScreenModel.test.ts`, `loadoutList.test.ts`, `loadoutSlots.test.ts` | the `GearPanels` renders pass the new required `onWear` (11 call sites, `onWear: noop` beside `onMove: noop`) |
| `apps/desktop/src/characterHub/gearWear.test.ts` (new) | 9 cases, below |
| `docs/testing/test-inventory.tsv`, `.md` | new row for `gearWear.test.ts` |

## Tests: red, then green

RED (the card's named one: the action sends the occupant to Carried). The first `gearWear.ts` was today's screen
action moved out of the screen as it was (`doubleClickTarget` with `swapOut` to Carried).
`scripts/run_tests.sh -- bash -c 'cd apps/desktop && (test -d node_modules || npm ci --silent) && npm test -- characterHub/gearWear'`
on guest `test-02`:

```
Error: swap: occupant out (to where the incoming item came from), then incoming in: expected Iron Helm -> inside:item:backpack; Silver Helm -> slot:head, got Iron Helm -> carried; Silver Helm -> slot:head
0/1 test files passed.
```

GREEN: `scripts/run_tests.sh -- bash -c 'cd apps/desktop && npm test -- characterHub/gear characterHub/loadout characterHub/Loadout characterHub/GearDetail; echo TEST=$?; npm run typecheck ...; echo TC=$?'`
on guest `test-02` → `9/9 test files passed.` (GearDetail, gearKind 6, gearMoves, gearPlaces 6, gearScreenModel 25,
gearSellHoldsUnderCashless, gearWear 9, loadoutList 5, loadoutSlots 5), `TEST=0`; `tsc --noEmit` `TC=0`.

| Acceptance (`epic-breakdown.md` E2.3) | Assertion in `gearWear.test.ts` |
|---|---|
| a wear with a swap: calls in the order "occupant out, incoming in" | `swap: occupant out (to where the incoming item came from), then incoming in` |
| a blocked second call makes the put-back calls and returns the message | `blocked: the put-back calls follow the refused call, last moved first`; `blocked: the backend message comes back`; `blocked: the longsword is back in the main hand`; `blocked: the shield is back` |
| (technical-design §2.3) a failed put-back says what is where | `put-back fails: one try each`; `put-back fails: the put-back's own message is there`; `put-back fails: each item and where it is now` |
| the ring answer takes off the chosen ring | `ring: the question names both rings`; `ring: no call before the answer`; `ring: the answer takes off the chosen ring`; `ring: the note names only the ring that came off` |
| the note text names each pushed-out item | `hands: the note names each pushed-out item`; `swap: the note names the item that came off` |
| nothing fails silently | `slotless: the reason is said`; `first refused: the message comes back`; `throws: the error is the message`; `throws: the occupant is back on` |
| a Wear button; the drop on the figure | `screen: the selected stashed helmet has a Wear button`; `screen: a worn row has no Wear button`; `screen: the figure is a drop zone`; `screen: the wear note shows` |

## Choices made in this card

- Each move is its own saved write through the sheet's `onChange` (one `savedAt` each, the sheet re-read after each),
  as `technical-design.md §2.3` says ("the held list is read again after every call"). The cost: a wear with a swap is
  two saves and two sheet re-reads.
- A put-back is tried once per item; a failed one does not stop the other put-backs.
- The Wear button shows on the selected row on every tab, not only Loadout: the same action, and a row on the Pack or
  Stash tab can be worn too.
- A ring question that the backend's newer held list makes stale (rare: the list changed between the click and the
  write) shows "Both ring places are in use now; pick the ring again." instead of wearing a guess.
- `doubleClickTarget` keeps its `swapOut` field (its own tests pin it); the screen no longer uses it for a wear.

## Audits (`workflow-instruction.md §6`)

1. Bundle-tag leaks (against `origin/develop`): no output.
2. No-stub (against `origin/develop`): no output.
3. Name guard: this card's diff against `origin/tranche-49`: `name-terms: stdin 641 lines, 0 hits`, exit 0. Against
   `origin/develop`: 2 hits, both in `artifacts/epic_4/CODEX-65_cycle_receipt.md` (lane N), already CODEX-103.
4. Wired integration (the four checks, base `origin/tranche-49`):
   ```
   1: OK_NO_TOKENS
   2: OK_NO_NOOP_HANDLERS
   3: OK_NO_MOCK_LEAKS
   4: OK_NO_WOULD_STRINGS
   ```
5. Write scope (`git diff --name-only origin/tranche-49...`): `GearScreen.tsx`, `gearWear.ts`, `gearWear.test.ts`,
   `GearDetail.test.ts`, `gearKind.test.ts`, `gearScreenModel.test.ts`, `loadoutList.test.ts`, `loadoutSlots.test.ts`
   (lane G), `docs/testing/test-inventory.md`, `.tsv`, this receipt and `docs/retro/events/stc49-e2.3.jsonl`.

## Does not cover

- **The real move command.** The tests replace it with a recorder that moves whole rows and never merges stacks; a
  stack that merges at its new place is matched by item, bonus and name there, and moves only the planned pieces —
  that path is reasoned, not run.
- **A real drag, a real dialog click, a real window.** Static renders show the button, the drop zone and the note;
  the drag, the ring dialog's clicks and Enter / double-click are E6.2's smoke rows.
- **The hands mirror's drift.** Pinned by `gearMoves.test.ts` (E1.3); here the backend's refusal path is what catches a
  drifted mirror, proven only with a recorder's refusal.
- **The whole desktop `npm test`** (rule 10): only the gear and loadout test files ran.
