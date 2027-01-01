# Cycle receipt: CODEX-148, Enter on a worn Longsword "moves nothing unless the market chain ran first"

- **Card ID:** CODEX-148 (found by E6.2, CODEX-73). Relates to CODEX-73 and CODEX-107.
- **Status:** complete. The cause is named and measured. It is the row's timing on a freshly started app, not
  the gear screen. The row now waits long enough to pass with nothing run before it. It is green run alone on a guest.
- **Base:** `origin/tranche-49` at `5cd3f0b0f0`; branch `stc49/CODEX-148`, worktree `.worktrees/stc49-CODEX-148`.
  Landed by fetch, rebase, push.
- **Build scope:** no product code changed, so there was no cargo run, no typecheck and no `npm test` of a product
  module. Spec gate: `scripts/run_tests.sh -- bash -c 'cd apps/desktop && npm test -- uiSmokeSpecSchema uiSmokeProbe'`
  on `test-01`: `2/2 test files passed`.
- **YouTrack:** `Done`, read back after the change. Comments by this card: 3 (start; the "Decided without the
  operator" decision; Done). Tag `todd-review`, with the TODD REVIEW block at the top of the description.
- **Found cards:** CODEX-150 (Feature, tag `next-package-intake`, no parent, relates to CODEX-148 and CODEX-139). It
  is for a later package and does not block STC-49.
- **Smoke rows this change breaks or needs:** `sheet-gear-enter-on-worn-item` (re-pinned: waits only). No other row changed.
- **STC-48 overlap:** none. This card wrote no Rust or data file.

## The cause

The card's claim does not hold: Enter does move the worn Longsword into the bought Backpack on a fresh character
with nothing run before the row. The move is **slow** on a freshly started app. The row waited a fixed 0.8 s after
the click and 4 s after the Enter. Late in a long run the app is warm and the move ends within 4 s.

Measured with a diagnostic copy of the row (spec edit, never committed; same steps except the last waits). Each
run came through `scripts/run_tests.sh -- bash -c 'cd apps/desktop && ... RUN_DESKTOP_AGENT=c148dN node
scripts/ui-smoke/run.mjs --only <diag row> --out $HOME/smoke-c148-dN; ...'` at `5cd3f0b0f0` plus the spec edit.
Each result is the row's screen text (`<row>.txt`), streamed back in `~/smoke-c148-d{1,2,3,4}.log` on the dev box.

| Run | Guest | Wait after click | Enter, then wait | Detail panel | Slot table line 1 |
|---|---|---|---|---|---|
| d1 | test-02 | 0.8 s | no Enter | absent | `1	Main hand	Longsword` |
| d2 | test-02 | 0.8 s | 120 s | shown | `1	Main hand	Open`, Longsword `In Backpack` |
| d3 | test-01 | 20 s | 20 s | shown | `1	Main hand	Open`, Longsword `In Backpack` |
| d4 | test-01 | 20 s | 4 s | shown | `1	Main hand	Longsword` (not moved yet) |

So the first detail panel takes more than 0.8 s and less than 20 s (d1, d3). The move, started after the panel,
takes more than 4 s and less than 20 s (d4, d3). These are bounds from four runs on two guests, not a timing.

Why it is slow, by reading: every gear write goes through `handleGearChange` (`CharacterSheet.tsx`). That is the write
itself (`move_equipment_copy`, which recomputes and saves the sheet), then `republishFromDisk` and
`refreshEngineRecords`, each another sheet compute. CODEX-139 measured one sheet load at 3-4 s in a release build,
and seeding the starters at first launch at 21 s release / 160 s debug. The smoke runs a dev build. `move_equipment_copy` is a
sync `#[tauri::command]`, so it runs on the main thread.

The gear screen code is right: `activate` (GearScreen.tsx) acts on Enter when `busy` is false, and
`doubleClickTarget` picks the Backpack (`mostRoom`). No unit test can go red for this: the fault is time, not logic.

## Does a player meet it

Yes, as slowness: on a fresh app a player who presses Enter waits 4 to 20 s for the item to move (dev build on a guest;
a release build is faster, not measured here). The result is right. The speed work is in `character_hub.rs` and the engine
compute. `character_hub.rs` is forbidden to every STC-49 lane (`workflow-instruction.md` §2.2 item 4), and it is the
same work CODEX-139 left for a later speed card. Filed as **CODEX-150**.

Decided without the operator (comment on CODEX-148, tag `todd-review`, block at the top of the description): fix
the row's timing here and file the speed work for a later package. If that is overturned, CODEX-150 comes into STC-49
with a write grant for `character_hub.rs`, and the row's waits go back to 0.8 s and 4 s once it lands.

## What changed

| File | Change |
|---|---|
| `apps/desktop/scripts/ui-smoke/spec.json` | `sheet-gear-enter-on-worn-item`: wait after the click 800 -> 20000 ms, after the Enter 4000 -> 30000 ms; the note says why (CODEX-148). |
| `docs/testing/ui-smoke-inventory.md` | rendered again: `node scripts/ui-smoke/render-inventory.mjs` -> `289 rows, 19 screens`. |
| `docs/stc/.../progress.md` | `## DISCOVERED` line for CODEX-150. |
| `docs/retro/events/stc49-codex-148.jsonl` | one `correction` event (the card's claim against the measured runs). |

## In the app

`scripts/run_tests.sh -- bash -c 'cd apps/desktop && (test -d node_modules || npm ci --silent) && O=$HOME/smoke-c148-g1; rm -rf $O; RUN_DESKTOP_AGENT=c148g1 node scripts/ui-smoke/run.mjs --only create-character-render,sheet-gear-enter-on-worn-item --out $O; echo SMOKE_EXIT=$?'`
on guest `test-02` at `5cd3f0b0f0` plus this change:

```
PASS  create-character-render
PASS  sheet-gear-enter-on-worn-item
2/2 green, 0 red, 0 blocked, 0 manual, 0 not-run (M = 2 rows)
```

The row ran with no gear or market row before it, which is the case that was red. No product file changed, so no
other row reads a changed screen, and no other row was run.

## Audits (`workflow-instruction.md` §6, on this card's diff against its base)

1. Bundle-tag leaks: nothing printed.
2. No-stub: nothing printed.
3. Name guard: `name-terms: stdin 641 lines, 0 hits`, exit 0.
4. Wired integration: no shipping code changed. The only change is a test row's waits.
5. Write scope: `spec.json` and `ui-smoke-inventory.md` (the E6.2 row files the task grants for a row-only fault),
   this receipt, `progress.md`, the retro event file.

## Does not cover

- The waits are bounds, not timings. Four diagnostic runs on two guests put the move between 4 s and 20 s. A slower
  guest could need more than 30 s. The row would then be red again for time, and the fix is CODEX-150, not a longer wait.
- The release build was not timed here. The claim that a player meets the delay rests on CODEX-139's release
  figure for one sheet load (3-4 s), times the three sheet computes of each write. That is an estimate.
- The full smoke was not run (AGENTS.md rule 10). The row's waits only grew, so its full-order result (green in
  a7f at `0994ace5c1`) is not expected to change. This was not run.
- Which earlier rows warm the app was not traced. The market slice warmed it and the gear chain did not, so warm-up
  is not just time since launch. Something the market rows do (a first-time build or cache) is the likely cause. Not proven.
