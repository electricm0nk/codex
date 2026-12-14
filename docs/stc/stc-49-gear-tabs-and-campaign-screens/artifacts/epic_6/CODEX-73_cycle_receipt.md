# Cycle receipt: E6.2 UI smoke rows and the check

- **Card ID:** CODEX-73 (E6.2)
- **Status:** partial. The 10 new gear rows have not run. Two found product defects hold rows red: CODEX-116 (lane G, the figure) and CODEX-122 (new; market-bought items fall outside the corpus, and this is red on `develop` too). The full smoke has not run yet; see "Remainder".
- **Base:** `origin/tranche-49` at `7ecd666a88`; branch `stc49/E6.2`. Code commits `2472e13d70`, `6b35129588`, `ceb36cd238`, `25e7276c5a`, `014f9e04cd`, all made before the landing rebase.
- **Build scope:**
  - Unit tests and the typecheck ran through `scripts/run_tests.sh`. Both guests were held by STC-48, so the door ran them here, at `014f9e04cd`'s content:
    `npm test -- uiSmokeProbe uiSmokeSpecSchema uiSmokeCommandChannel appDataIsolation resultsSkeleton rowSelection commandChannel folderPickGuard launchWindowWait` gave `9/9 test files passed` (the denominator is the test files whose path matches those names). `npm run typecheck` exited 0.
  - The full check did not run (AGENTS.md rule 10). The pull request check runs it.
- **Files:**
  - `apps/desktop/scripts/ui-smoke/spec.json`: 266 rows become 288.
  - `docs/testing/ui-smoke-inventory.md`: rendered by `render-inventory.mjs`.
  - `apps/desktop/src/testSupport/uiProbe.ts`: `boxes` and `scrolling` in the snapshot; a resize listener; `by:'testid'` clicks.
  - `apps/desktop/scripts/ui-smoke/run.mjs`: `resize` step; layout checks; `<row>.txt` and `<row>.testids.txt` written beside each screenshot, red rows included; first-probe wait 180 s becomes 900 s.
  - `lib/probe.mjs`: `layoutProblems`.
  - `render-inventory.mjs`.
  - `uiSmokeProbe.test.ts`, `uiSmokeSpecSchema.test.ts`.
  - `docs/retro/events/stc49-e6.2.jsonl`.
  - The harness files outside the listed lane are ruled on CODEX-73 (`needs-todd`, pick: write them).

## What it does

**Layout checks.** The probe now reports every `data-testid` box and whether it sits wholly inside the window and every box that clips it. It also reports which boxes scroll.
- A row may list `fullyVisible` and `noScroll`.
- A `resize` step sizes the window with xdotool. The window size is put back after each row.

**Screen text.** Each row writes the screen text to a file, so a re-pin reads the exact text and does not have to guess it.

**Rows added.**

| Area | Rows |
|---|---|
| Figure (D-3) | `sheet-gear-loadout-figure-whole`, `-1280`, `-small` |
| Stat line (E4.1) | `sheet-stat-block-collapse`, `-expand` |
| Adventure Log (E5.4) | `campaign-adventure-log-edit-done`, `-done-to-view`, `-pane`, `-delete`, `-date-column-off`, `-date-column-on` |
| Pack character (E4.4, CODEX-81) | `pack-load-character-opens-pack-character` |
| E3.3 | `sheet-gear-no-carried-container-reason`, `sheet-gear-icon-vault`, `sheet-gear-icon-pack` |
| E3.4 | `sheet-gear-one-time-move-note`, `-once` |
| E3.1 | `sheet-gear-pack-note-and-sort` |
| E2.3 | `sheet-gear-wear-by-button`, `-wear-ring-question`, `-wear-swap-into-container` |
| CODEX-107 | `sheet-gear-enter-on-worn-item` |

**Rows re-pinned.**
- 8 campaign rows now open by the Manager's "Open campaign" (E5.1). `campaign-manager-list` and `campaign-open-button` read the new bar.
- The gear and equipment rows read the Loadout list's row text, `<name><tag><weight> · <place>`, where the tag is Worn, Stash, "Carried, not worn" or a container. They also read the slot table (`1\tMain hand\tLongsword`), not the old slot headings.
- `sheet-gear-move-to-carried` moves to Not Carried, because "Carried" is gone (CODEX-107).

## Smoke runs (screen tests; evidence outside the repo)

1. **test-02, at `6b35129588`, 15 rows (campaign, stat line, figure, pack character): 10 green.** All 7 Adventure Log rows were green. The figure rows are red: "box 'loadout-figure' is cut off" (CODEX-116).
2. **test-02, at `ceb36cd238`, the 58 gear, market and equipment rows: 24 green, 31 red, 3 blocked.**
   - The reds come from the new Loadout list text (re-pinned in `25e7276c5a` and `014f9e04cd`) and from CODEX-122.
3. **`origin/develop` `6a9a084505`, in its own worktree with develop's own `run.mjs`:** `sheet-gear-container-nest` and `sheet-gear-container-tables` are red with the same reasons ("Into Backpack" / "Move Whetstone to" not found). The screenshot shows "2 items not shown (outside demo corpus): Backpack, Pouch (Belt)". So CODEX-122 is not caused by STC-49.
4. **Here (both guests held), at `014f9e04cd`, 68 rows (the 58 plus the 10 new gear rows): see "Last run" below.** The evidence is under `$HOME/smoke-e62-g2` on this machine; it is not committed.

The **3 blocked rows** (`sheet-market-starfinder-buy`, `-starfinder-cashless`, `sheet-market-cyberpunk-open`) were blocked in runs 2 and 4 with "could not reach the landing screen within 6 reset attempts". In both runs the next row passed after an auto-relaunch. The cause is not found yet (remainder 3).

## Audits (diff vs `origin/develop` `6a9a084505`, head `014f9e04cd`)

**Wired integration:** `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`. These are the four commands of `no-stub-mvp-doctrine.md` §"Per-cycle audit", run on `origin/develop...HEAD`.

**Rule 10 stage list:**
- Derived with `grep -n -E 'cargo test|slow_tier|npm test|npm run typecheck|verify\.sh' .github/workflows/*.yml` (34 lines). The pull request check runs the cargo suites, the slow tier, `npm test` and the typecheck.
- This card changes no file that a cargo or corpus stage reads (`git diff --name-only origin/tranche-49...HEAD`: 3 harness `.mjs` files, `spec.json`, 3 `.ts` files under `testSupport`, 2 docs and 1 retro file).
- So the stages to run are `doc-links`, `name-terms`, `package-name-guard` and `test-inventory`. Their results are under "Verify stages" below.

## Last run (run 4)

**Status:** stopped by this card at 43 of 68 rows, when the card landed. It ran here at about 6 minutes a row, which left about 2.5 hours for the 25 rows still to go. The 10 new gear rows were among those 25 and did not run.

**Result: 17 green, 23 red, 3 blocked.** The counts come from `awk '/^(PASS|FAIL|BLOCKED)/'` on the run's log; `grep -c` gave the same per kind. The 23 red rows fall into four groups:
- 15 wait on CODEX-122: containers, Arrows, helms and the import's corpus weights.
- 6 come from the chained state that broke after `sheet-market-sell`, the first row to go red (remainder 2): `sheet-market-sell`, `sheet-market-enhancement-ac`, `sheet-gear-filter-equipped`, `-move-to-slot-ac`, `-move-to-carried`, `-not-carried-weight`.
- `sheet-gear-set-create-activate` and `sheet-market-negotiate-buy` follow from the same chain.
- `sheet-gear-detail-panel` clicks at an offset from the "Customize" row. That offset no longer lands on the row in the new list layout, and the row was not re-pinned (remainder 2).

## Verify stages

`scripts/verify.sh --local --only doc-links --only name-terms --only package-name-guard --only test-inventory` ran at `014f9e04cd`, with this receipt and `progress.md` written. Every stage **passed (exit 0)**:
- `doc-links`
- `name-terms`: 110 files, 0 hits
- `package-name-guard`: no class rose above the baseline
- `test-inventory`: 1434 units = 1434 rows

- **YouTrack:** CODEX-73. The final state and the comment count are in the last comment on the card. The expected state is In Progress, tagged `needs-todd`, with the status partial.
- **Found cards:** CODEX-122 (Task, parent CODEX-53, Open, on the board, relates to CODEX-73). CODEX-116 was already open; it was found by CODEX-109, and its comment names the three figure rows.
- **Smoke rows:** all listed above. Rows that could not be written:
  - The CODEX-81 "Close, then confirm, then no" row and the CODEX-102 "Main menu, then no" row cannot be written. In this harness `window.confirm` answers yes at once (see the notes on `load-character-delete-clone`).
- **Does not cover:**
  - Most of the new E2.3 / E3.x rows buy a Backpack, helms or rings. Those items fall under CODEX-122, so the rows' text is written from the design (`decisions.md` D-5 to D-11) and from `gearIcons.ts` / `gearMoves.ts`. It has not been seen green on screen.
  - The chained market and gear rows (each row carries the store state on to the next) depend on when the one-time move runs. A row that buys an item loose, followed by a later Gear open, moves it to the Stash. In run 4 `sheet-market-sell` read "Sell +1 Chain Shirt (left behind)" and went red, and the rows after it went red in turn. These rows need their own clones before they are stable (remainder 2).
  - Light theme; Windows and macOS; any window size other than 1920x1200, 1280x1200 and 1024x600.

## Remainder (by sub-cause)

1. **CODEX-122** (market items outside the corpus): about 15 old rows and the new container, ring and helm rows wait on it. When it lands, run these rows on a guest and re-pin any text the screen shows differently.
2. **Chained rows and the one-time move:** `sheet-market-sell`, `sheet-market-enhancement-ac` and the `sheet-gear-*` chain after them need one clone each, so that state left by an earlier row cannot reach them.
3. **Reset after the Starfinder / Cyberpunk market rows:** 3 rows are blocked by the reset to landing. The harness cause is not yet found.
4. **CODEX-116:** the three figure rows.
5. **The one full smoke** (all 288 rows) runs once, after items 1 to 4, on the final code (AGENTS rule 10; retro deferral on CODEX-73).
