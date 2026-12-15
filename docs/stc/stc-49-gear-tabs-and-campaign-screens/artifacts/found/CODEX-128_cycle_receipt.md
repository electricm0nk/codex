# Cycle receipt: CODEX-128 Gear tab tags an over-full container (over capacity) with Ignore container capacity limits on

- **Card ID:** CODEX-128 (found in E6.2 / CODEX-73; relates to CODEX-73, CODEX-63). Row: `sheet-gear-capacity-override`.
- **Status:** complete (attempt 2). Code, unit proof and in-app proof of the row all hold.
- **Criterion (the card text):** with the override on, the Gear tab must not show "(over capacity)" beside the Override tag. The print path already checks `load.over && !ignore_capacity`.
- **Base:** `origin/tranche-49`; branch `stc49/CODEX-128`. Landed commits: code `14ce20da87`, row-note re-pin `cfa7759d03`.

## Change
- `apps/desktop/src/characterHub/gearIcons.ts`: `overCapacity(model, copy, ignoreCapacity = false)` returns false when `ignoreCapacity`.
- `apps/desktop/src/characterHub/GearScreen.tsx`: the call passes `item.overrideTag` (the model's `ignore && load.over`, `gearScreenModel.ts`).
- `apps/desktop/src/characterHub/gearIcons.test.ts`: new assertion "not shown when the character ignores container capacity limits".
- `apps/desktop/scripts/ui-smoke/spec.json` and `docs/testing/ui-smoke-inventory.md`: the row note no longer says "red until CODEX-128". The row's forbid string was already pinned; no other text changes. No new test file, so no inventory row change.

## Red then green (test-01 via `scripts/run_tests.sh`)
- RED: new test file against the old `gearIcons.ts`: `Error: over capacity: not shown when the character ignores container capacity limits`, exit 1.
- GREEN: `npx tsx src/characterHub/gearIcons.test.ts` exit 0; `gearScreenModel.test.ts` 25 cases passed; `npx tsc --noEmit` exit 0 (run at the tree before the rebase).

## Smoke row (not proven)
- Alone, `--only sheet-gear-capacity-override` on test-01 (`411517a3e5` plus tree): FAIL marker not found; the starter has no Coin Purse (it is made by `sheet-gear-container-over-capacity`).
- Pair with `sheet-gear-container-over-capacity`: that row fails at "Move Buckler to" (the Buckler comes from `sheet-gear-move-to-slot-ac`); the override row then shows the purse at `0 of 2 lb`, so it is not over and proves nothing.
- Chain of 10 rows (`sheet-gear-move-to-slot-ac` .. `sheet-gear-container-over-capacity`, then the override row): run 1 stopped at step 3 of the first row (`no probe report acknowledged command ... within 2000ms`); run 2 was killed by the 3000 s `timeout` with no result. Cause not found (app or probe hang on test-01).
- Remainder: one green run of that 10-row chain (or the full smoke E6.2 runs once) showing the purse over its limit with the Override tag and without `lb(over capacity)Override`. Mechanism guess, unverified: the chain hangs in the probe on test-01.

## Smoke row proven (attempt 2)
- Command: `scripts/run_tests.sh -- bash -c "cd apps/desktop && RUN_DESKTOP_AGENT=c128h node scripts/ui-smoke/run.mjs --only sheet-gear-move-to-slot-ac,sheet-gear-container-over-capacity,sheet-gear-capacity-override --out ~/smoke-c128-h"` on test-02 at `e031377a7e` (code `14ce20da87` in it). Output: `~/smoke-c128-h.log`.
- Result: `sheet-gear-container-over-capacity` PASS, `sheet-gear-capacity-override` PASS (expects the purse row, forbids `lb(over capacity)Override`: the purse was over its limit with the Override tag and no "(over capacity)"). Real store untouched.
- The 3-row chain is enough (Buckler from slot-ac, purse, override); the 10-row chain is not needed.
- `sheet-gear-move-to-slot-ac` FAIL: `expected string missing: 'AC 18 · '` (the sheet read `AC 17 · 34 lb carried`). Not this card: another row, run here without the rows before it in its chain (the CODEX-73 receipt lists it among the chain-state reds). Left to E6.2's full run; not re-pinned here.
- No row text changed in attempt 2.

## Does not cover
Any state where the purse is over capacity on screen with the override on; the print path; other screens that tag over capacity (none found by `grep -rn overCapacity apps/desktop/src`: only GearScreen uses `gearIcons.overCapacity`).

**YouTrack:** CODEX-128 Done. **Found cards:** none.
