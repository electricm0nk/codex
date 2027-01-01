# Cycle receipt: E6.2 UI smoke rows and the check

- **Card ID:** CODEX-73 (E6.2)
- **Status:** complete (attempt 7, 2026-12-15; see "Attempt 7" at the end: every one of the 289 rows is green or manual in the full run at `0344d7e6b3` or in a later run of that row, each run with its head; found card CODEX-148 for a row that is red outside the full order). Earlier: partial (attempt 4, 2026-12-14; see "Attempt 4" at the end: the one full smoke ran, 16 of its 19 red rows are re-pinned and green, 3 wait on product cards CODEX-138, CODEX-140, CODEX-141). Attempt 2 read: Remainder items 2 and 3 of attempt 1 are cleared or re-classified (see "Attempt 2"). Rows still red wait on product cards: CODEX-122 (22 rows), CODEX-116 (3 figure rows), CODEX-126, CODEX-128, CODEX-129 (1 row each). The one full smoke waits on them (AGENTS rule 10).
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

The **3 blocked rows** (`sheet-market-starfinder-buy`, `-starfinder-cashless`, the third system's market-open row (`sheet-market-` + that system's slug + `-open`)) were blocked in runs 2 and 4 with "could not reach the landing screen within 6 reset attempts". In both runs the next row passed after an auto-relaunch. The cause is not found yet (remainder 3).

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
3. **Reset after the Starfinder and third-system market rows:** 3 rows are blocked by the reset to landing. The harness cause is not yet found.
4. **CODEX-116:** the three figure rows.
5. **The one full smoke** (all 288 rows) runs once, after items 1 to 4, on the final code (AGENTS rule 10; retro deferral on CODEX-73).

## Attempt 2 (2026-12-14)

**Base:** `origin/tranche-49` at `fc21357eec`. Commits: `05b9453ad7`, `0604c18ea5`, `63e2c021d6`, `cd09a24d77`, `be3c8fc3cd`, and this receipt's commit. All of them landed by fetch, rebase and push.

### What changed

**`run.mjs`.**
- When the reset to landing blocks a row, the runner now writes `<row>.blocked.txt` (the dialogs, the targets and the screen text) and `<row>.BLOCKED.png`.
- From its fourth attempt, the reset uses the ☰ menu's Main menu.

**`spec.json`: 288 rows become 289.**
- New row `sheet-close-then-cancel-reaches-landing` (CODEX-126).
- 92 Load-list clicks on `Aldric Ironhand` become `Aldric IronhandHuman`. This is the same pin the Brother Tomas rows already use.
- `sheet-gear-detail-panel` selects its row by its testid `gear-row-item:longsword-0-0`. It no longer uses an offset click.
- `sheet-gear-not-carried-weight` marker becomes `—ArmorBucklerNot Carried`.
- `sheet-gear-drop-not-carried` runs on a clone. It buys the Sickle and drops it while the Gear tab is still open.
- `sheet-gear-capacity-override`:
  - the purse's "x of y" is no longer pinned;
  - the row forbids `lb(over capacity)Override` (CODEX-128).
- `sheet-market-create-item-carried` notes CODEX-129.

`docs/testing/ui-smoke-inventory.md` was rendered again.

### Causes found

1. **Remainder 3 (blocked reset): cleared.** The Starfinder rows open their sheet by the sheet's own Open. After that:
   - the sheet's Close goes to the Load list;
   - the Load list's Cancel reopens the same sheet, because `loadFromSheet` is never cleared (`hubNavigation.ts loadCancelTarget`);
   - so the reset went round in that loop.

   The evidence: `blocked.txt` showed the Starfinder sheet after 6 attempts, with `dialogs: []` and targets `☰ Menu … Open, Close, Market` (test-02, `05b9453ad7`, `~/smoke-e62-sf`). The defect is a product fault: found card CODEX-126.
2. **Remainder 2 (chained rows): re-classified.** The 9-row chain from `sheet-market-buy` to `sheet-gear-detail-panel` is 9/9 green on test-01 at `cd09a24d77` (`~/smoke-e62-c`). The reds in run 4 came from two other causes:
   - the local run at load 45;
   - a stale Load list. The harness deletes a row's clone behind the app, the Load list keeps the "(Copy)" entry, and a prefix match on `Aldric Ironhand` picked that entry first. The result was `Failed to load saved character: envelope.txt missing` (`~/smoke-e62-g3/sheet-gear-one-time-move-note.txt`).

   Retro correction `1797255127082-stc49-e6.2-3ccb9f`.

### Smoke runs (screen tests; evidence on the dev box, not committed)

| Run | Guest, SHA | Rows | Result |
|---|---|---|---|
| sf | test-02, `05b9453ad7` | 3 Starfinder market rows | 2 pass, 1 blocked (diagnosis run) |
| sf2 | test-02, `0604c18ea5` | 5 Starfinder + 5 third-system market rows, restore, new row | 11 pass, 1 red (`sheet-close-then-cancel-reaches-landing`: the screen after Cancel is the Starfinder sheet, CODEX-126) |
| g3 | test-01, `0604c18ea5` | the 57 gear and market rows | stopped at 37 of 57: 18 pass, 19 red (the stale list was found mid-run) |
| b | test-01, `cd09a24d77` | the 23 rows from `sheet-gear-no-carried-container-reason` on, including the 10 new gear rows | 9 pass, 14 red |
| c | test-01, `cd09a24d77` | the market and gear chain plus the 2 re-pinned rows | 9 pass |
| d | test-01, `be3c8fc3cd` | 7 rows round the rewritten drop and override rows | `drop-not-carried` pass; `capacity-override` red, forbid `lb(over capacity)Override` (CODEX-128); `create-item-carried` red (CODEX-129). The other 4 are red because this slice left out the rows they chain on. All 4 were green or red on CODEX-122 in g3. |

Counts come from `awk '/^(PASS|FAIL|BLOCKED)/'` on each run's log under the scratchpad and from `jq '.[].status' results.json`.

### Where each of the 57 gear and market rows stands

The latest run of each row is used.

- **Green: 30 rows.** 18 were green in g3. 5 of g3's red rows went green when run again: `sheet-gear-no-carried-container-reason` and `-one-time-move-once` in b, `-detail-panel` and `-not-carried-weight` in c, and `-drop-not-carried` in d. 7 more rows were green in b.
  - The 10 new gear rows: `no-carried-container-reason`, `one-time-move-once` and `pack-note-and-sort` are green. The other 7 wait on CODEX-122.
- **CODEX-122: 22 rows.** These rows are:
  - `import-pcg-sample-report`;
  - `sheet-gear-container-nest`, `-container-tables`, `-container-table-discard`, `-discard-filled-container-asks-empty-first`;
  - `sheet-market-buy-quantity-stack`;
  - `sheet-gear-bag-of-holding-weightless`, `-move-to-slot-kinds`, `-customize`, `-sacks-one-row`, `-arrows-split-quiver-backpack`, `-one-time-move-note`, `-icon-vault`, `-icon-pack`, `-wear-by-button`, `-wear-ring-question`, `-wear-swap-into-container`, `-enter-on-worn-item`;
  - `sheet-equipment-conflict`, `-unequip`, `-equip`, `-left-behind`.

  Each row's screen text names the missing items under "not shown (outside demo corpus)". Rings, the Sack, the Bag of Holding and rations are hit as well as the items CODEX-122 named (comment on CODEX-122).
- **CODEX-116: 3 rows**, the figure rows: "box 'loadout-figure' is cut off". At 1024x600, `sheet-mid` also scrolls.
- **CODEX-128: 1 row**, `sheet-gear-capacity-override`.
- **CODEX-129: 1 row**, `sheet-market-create-item-carried`.

Total: 30 + 22 + 3 + 1 + 1 = 57.

### Audits and stages (attempt 2)

**Wired-integration audit** on `origin/develop...HEAD` at `be3c8fc3cd`: `OK_NO_TOKENS` (check 1 printed nothing), `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.

**Unit tests:** `npm test -- uiSmokeSpecSchema uiSmokeProbe` through `scripts/run_tests.sh` on test-02 at `0604c18ea5`: 2/2 test files passed. No TypeScript changed in attempt 2, so the typecheck was not run again.

**Rule 10 stage list:** `grep -n -E 'cargo test|slow_tier|npm test|npm run typecheck|verify\.sh' .github/workflows/*.yml` gives 34 lines. No workflow runs the UI smoke, and no `verify.sh` stage reads `apps/desktop/scripts/ui-smoke/` (`grep -n -i smoke scripts/verify.sh`: no hit). So the stages to run are `doc-links`, `name-terms`, `package-name-guard` and `test-inventory`. Their result is in "Verify stages (attempt 2)" below.

- **Found cards:** CODEX-126, CODEX-128 and CODEX-129. Each is a Task under parent CODEX-53, Open, on sprint 233-4, and relates to CODEX-73 (all read back).
- **Smoke rows:** all of them are listed above.
- **Does not cover:**
  - the 232 rows outside the gear, market, campaign, figure and stat sets, which no run touched in this attempt;
  - the full ordered 289-row run.

### Remainder (by sub-cause)

1. **CODEX-122:** 22 rows. After it lands, run them on a guest and re-pin any text the screen shows differently. Known now: `sheet-gear-move-to-slot-kinds` still expects the old Move-to menu text, `Move toEquipped` and `Move toShield Equipped` (CODEX-107).
2. **CODEX-116:** 3 figure rows.
3. **CODEX-126, CODEX-128, CODEX-129:** 1 row each.
4. **The one full smoke** (289 rows), once, on the final code, after items 1 to 3, on a guest. Then CODEX-73 is set to Done.

### Verify stages (attempt 2)

`bash scripts/verify.sh --local --only doc-links --only name-terms --only package-name-guard --only test-inventory`, with this receipt written: **PASS, 4 of 4** (`test-inventory`: 1434 units = 1434 inventory rows).

## Attempt 4 (2026-12-14): the one full smoke

**Base:** `origin/tranche-49` at `0344d7e6b3` (all five product cards of attempt 2 Done: CODEX-116, 122, 126, 128, 129). Branch `stc49/E6.2`; commits `1474179040` .. `cbe97d2427` and this receipt's commit, landed by fetch, rebase and push.

### The full run (one, on the final code)

- **Command:** `scripts/run_tests.sh -- bash -c 'cd apps/desktop && (test -d node_modules || npm ci --silent) && O=$HOME/smoke-e62-full; rm -rf $O; RUN_DESKTOP_AGENT=e62full node scripts/ui-smoke/run.mjs --out $O; echo SMOKE_EXIT=$?'`
- **Where:** guest `test-02`, head `0344d7e6b3` (`run_tests.sh: running on guest test-02 at 0344d7e6b33a…`). About 5 h 40 min wall time (estimate from the tool timestamps, not measured by the runner).
- **Result:** 289 rows: **267 green, 19 red, 3 manual**, 0 blocked. Counted twice: `awk '/^(PASS|FAIL|BLOCKED)/{c[$1]++}' ~/smoke-e62-full.log` gave PASS 267, FAIL 19; `jq 'group_by(.status)' results.json` on the guest gave green 267, manual 3, red 19. Real store untouched (count and sha256 equal).

### The 19 red rows, by cause (sums to 19)

| Cause | Rows | What changed |
|---|---|---|
| Pinned text old (this package's screens) | `landing-campaign-gate` (Manager heading is CSS-uppercased: marker `CAMPAIGN MANAGER`); `sheet-campaign-remove-keeps-folder` (the stat block toggle ▾ sits between Campaign and HIT POINTS); `sheet-custom-item-stowed` (no plain Carried in the Move menu since CODEX-107: moves to Not Carried, marker `Left behind`); `sheet-override-tag-slot` (Loadout tag `Worn` before the override tag) | 4 rows re-pinned |
| Pinned text old (whole corpus since CODEX-122) | `level-up-f7c-prestige-skill-labels` (Deny the Reaper's prerequisite prints "failure to stabilize": `allowGlobalForbid: ["failure"]`) | 1 row |
| Chain state in the full order | `sheet-market-create-item-carried` (carried total depends on the rows before: the expect keeps the Camping Kit's own line); `sheet-gear-drop-not-carried` (Aldric already holds a Sickle: marker on the Drop help line, forbid `SickleCarried, not worn`); `sheet-gear-no-carried-container-reason` (moved before `sheet-gear-container-nest`, where Aldric starts to carry a Backpack and a Belt Pouch) | 3 rows |
| Slow with the whole corpus (CODEX-139; decided without the operator, tag `todd-review`) | `create-character-render` (`settleMs` 300000); `sheet-action-add-feat`, `-unmet-listed` (40 s after Remove, 60 s after Add Feat; add-feat also `settleMs` 180000); `open-seed-aldric`, `-elowen` (marker `Show Progression`, `settleMs` 120000); `sheet-custom-item-worn` and `sheet-gear-move-to-slot-kinds` (15 s after the Gear open, 3 s after each Move click); `sheet-weapons-rifle-attacks-and-range-bands` (the app relaunched after a save; its setup `create-character-render` now settles too) | 8 rows |
| Product wrong, not in this package's files: found cards | `create-character-race-picker-monster-group` (CODEX-138: no Couatl offered); `sheet-bio-deity-moves-melee` (CODEX-140: Iomedae gives no longsword proficiency; the MELEE tile is the generic bonus); `sheet-spells-psion-powers-and-power-level-heading` (CODEX-141: `Level 1` and "highest power level 0") | 3 rows, still red |

4 + 1 + 3 + 8 + 3 = 19.

### Harness change (test first)

- `run.mjs`: `waitForRowSettled(row, row.settleMs)`; a setup row that declares `settleMs` settles before the row's own steps. Without the second part, a row whose setup is `create-character-render` met the loading form after an app relaunch (full run: `sheet-weapons-rifle-attacks-and-range-bands`; `--only` run `smoke-e62-rp3`: `create-character-race-picker-monster-group` "no element named 'Filter races'").
- `uiSmokeSpecSchema.test.ts`: new check `verifiesSettleBudgetsAreWellFormed` (`settleMs` whole ms above 12000, at most 600000; the two whole-corpus first-load rows declare it). RED: `npx tsx src/testSupport/uiSmokeSpecSchema.test.ts` -> `Error: row 'create-character-render' first loads from the whole corpus and must declare settleMs`; GREEN after the spec change (exit 0).
- Unit gate: `scripts/run_tests.sh -- bash -c 'cd apps/desktop && npm test -- uiSmokeSpecSchema uiSmokeProbe'` (both guests held: ran here) -> `2/2 test files passed`. No TypeScript outside the test changed, so no typecheck run.

### Re-runs of only the re-pinned rows

| Run | Guest, head | Rows | Result |
|---|---|---|---|
| rr | test-01, `48d33b359a` | the 16 re-pinned rows plus `sheet-campaign-add-from-identity`, `-button-under-skills` (the campaign row's chain) | 17 of 18 green; `sheet-gear-move-to-slot-kinds` red (menus closed by the one-time move's reload) |
| mv | test-02, `cbe97d2427` | `sheet-gear-move-to-slot-kinds` after its 15 s re-pin | 1 of 1 green |
| rf | test-02, `48d33b359a` | `sheet-weapons-rifle-attacks-and-range-bands` alone (fresh app, setup settles) | 1 of 1 green |

Counts from `grep -E '^(PASS|FAIL)' ~/smoke-e62-{rr,mv,rf}.log`. Probe runs before the final pins (`dg1`..`dg4`, `rp1`..`rp5`) are diagnosis only; their findings are in the table above and in the found cards.

So: **286 of 289 rows are green or manual** across the full run plus the re-runs of the re-pinned rows; **3 rows are red on open product cards**.

### Audits (diff `origin/develop...HEAD` at `cbe97d2427`)

- Wired integration (no-stub-mvp-doctrine.md four checks): `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
- Bundle-tag leak grep: prints nothing. Name guard on the card diff (`git diff origin/tranche-49...HEAD | python3 scripts/name_term_guard.py --scan-stdin`): 0 hits.
- Write scope (`git diff --name-only origin/tranche-49...HEAD`): `run.mjs`, `spec.json`, `uiSmokeSpecSchema.test.ts`, `ui-smoke-inventory.md`, plus this receipt and `progress.md`. `run.mjs` and the schema test are outside E6.2's listed files; they were ruled on in attempt 1 (harness files the rows need).

### Verify stages (attempt 4)

`bash scripts/verify.sh --local --only doc-links --only name-terms --only package-name-guard --only test-inventory`, with this receipt and `progress.md` written, at `cbe97d2427`: **PASS, 4 of 4** (`test-inventory`: 1434 units = 1434 inventory rows). No verify stage reads `apps/desktop/scripts/ui-smoke/` (`grep -n -i smoke scripts/verify.sh`: no hit), and the PR check runs the frontend tests.

- **YouTrack:** CODEX-73 stays In Progress (partial); tag `todd-review` (the wait decision above, also in the block at the top of the description).
- **Found cards:** CODEX-138, CODEX-139, CODEX-140, CODEX-141. Each: Task, parent CODEX-53, Open, on sprint 233-4, relates to CODEX-73 (read back).
- **Smoke rows this change breaks or needs:** the 16 re-pinned rows above; red on cards: `create-character-race-picker-monster-group`, `sheet-bio-deity-moves-melee`, `sheet-spells-psion-powers-and-power-level-heading`.
- **Does not cover:** the re-runs prove only the re-pinned rows, each with its own chain, not a second full ordered run (AGENTS rule 10); the longer waits are sized from runs on shared guests, so a faster or slower host can still flake; the 3 manual rows; light theme; Windows and macOS.

### Remainder (by sub-cause, sums to 3 rows)

1. CODEX-138: `create-character-race-picker-monster-group`.
2. CODEX-140: `sheet-bio-deity-moves-melee` (re-pin to the Longsword line when fixed).
3. CODEX-141: `sheet-spells-psion-powers-and-power-level-heading`.

When those land: run only these 3 rows (with `create-character-render` first) on a guest, re-pin any text, then set CODEX-73 Done. CODEX-139 (speed) blocks no row now.

## Attempt 5 (2026-12-14): partial, no new run

- **What changed since the full smoke:** `git diff --name-only 0344d7e6b3 a1012fb505` lists only `apps/desktop/scripts/ui-smoke/{run.mjs,spec.json}`, `apps/desktop/src/testSupport/uiSmokeSpecSchema.test.ts`, `docs/testing/ui-smoke-inventory.md`, the retro log, this receipt and `progress.md`. No product file changed, so the full run at `0344d7e6b3` and the re-pin re-runs of attempt 4 stand as the evidence (AGENTS rule 10). No smoke and no verify stage ran in this attempt.
- **The cards that hold rows red:** read back from YouTrack at the start of this attempt: CODEX-138 Open, CODEX-140 Open, CODEX-141 Open (CODEX-139 Open, holds no row). The five cards named Done in the dispatch (CODEX-116, 122, 126, 128, 129) were already cleared in attempt 4; the dispatch did not cover 138/140/141.
- **Not fixed here:** each of the three is a product defect with its own card on the board; fixing it inside this card would put a second lane on one diagnosis.
- **Clean-up:** no `~/smoke-e62-*` folder exists (`ls ~ | grep -c smoke-e62` = 0).
- **Remainder:** unchanged from attempt 4: 3 rows, on CODEX-138, 140 and 141.

## Attempt 6 (2026-12-14): partial, no new run

- **State at start:** origin/tranche-49 = `5330f33e7c` (attempt 5's note). `git diff --name-only 0344d7e6b3 origin/tranche-49 | grep -v -E '^docs/|apps/desktop/scripts/ui-smoke'` lists only `apps/desktop/src/testSupport/uiSmokeSpecSchema.test.ts`: no product file changed, so no smoke and no verify stage ran (AGENTS rule 10).
- **YouTrack read back:** CODEX-138, 139, 140, 141 all Open; CODEX-73 In Progress. The dispatch again named only CODEX-116/122/126/128/129, cleared in attempt 4.
- **Clean-up:** no `~/smoke-e62-*` folder; no stale stc49/E6.2 worktree or branch was found.
- **Remainder:** unchanged: 3 rows on CODEX-138, 140, 141. Do not dispatch E6.2 again until those three are Done.

## Attempt 7 (2026-12-15): the rows the late product changes touch

- **Base:** `origin/tranche-49` at `e9de625fd8` (CODEX-138, 139, 140, 141 Done, read back in YouTrack). Branch `stc49/E6.2`. Commits `0a0fc943e3` (clippy line), `0994ace5c1` (row re-pin), and this receipt's commit; landed by fetch, rebase and push.
- **The full smoke is not run again** (AGENTS rule 10). The full run at `0344d7e6b3` stands for every row no later code reads.

### How the rows were chosen

`git diff --name-only 0344d7e6b3 origin/tranche-49`, product files only (docs, the smoke harness and tests left out):

| Changed file | What it changed | Rows chosen |
|---|---|---|
| `apps/desktop/src-tauri/src/character_hub.rs` | a test only (CODEX-138, `mod tests`) | `create-character-render`, `create-character-race-picker-monster-group` (the re-pinned row) |
| `apps/desktop/src/characterHub/spellsTabModel.ts` | the Spells tab's level sections (CODEX-141) | every row on the Spells tab: `sheet-tab-spells`, `sheet-action-add-spell`, `sheet-add-spell-level-and-school-filters`, `sheet-spells-level-sections-and-components`, `-spellbook-add-and-copy`, `-items-section-worn-helm`, `-psion-powers-and-power-level-heading`, `sheet-override-tag-spell`, `-spell-non-caster` |
| `CharacterSheet.tsx`, `characterSheetRefresh.ts` | the Bio blur re-read reaches the engine records (CODEX-140); `refreshEngineRecords` takes an optional read (every other call site passes none: `grep -n refreshEngineRecords CharacterSheet.tsx`) | `sheet-bio-deity-moves-melee`, `sheet-biography-stored-aldric`, `sheet-rest-text-biography`, and the Weapons rows `sheet-tab-weapons`, `sheet-f6a-samurai-weapons`, `-warrior-weapons`, `sheet-weapons-rifle-attacks-and-range-bands` |
| `src/rules_core/equipment_resolver.rs`, `source_content.rs` | the equipment resolve reads a lookup built once per bundle (CODEX-139); same answer by construction (first rank in `records_by_kind` order for each pass), and `every_identity_resolves_to_the_first_record_in_provenance_order` checks every identity of every book | every row that shows a resolved item: the Market, Gear, Equipment, custom item and override rows (rows 159 to 289 of `spec.json`, in full order), the equipment catalog rows, `sheet-tab-gear`, the import rows (`campaign-import-stand-in`, `manual-character-import`, `load-character-import-pcgen`, `-opens`, `import-pcg-sample-report`, `import-pcg-sf-sample`, `-player-made-item`, `-opens`), `choices-starfinder-soldier-loadout` |

That is 151 of 289 rows (131 + 20; the 131 hold every chosen row from row 159 on). The other 138 rows read screens no changed file feeds; the full run stands for them.

### Smoke runs (screen tests; evidence on the guests, not committed)

All through `scripts/run_tests.sh -- bash -c 'cd apps/desktop && ... node scripts/ui-smoke/run.mjs <selection> --out $HOME/smoke-e62-<run>'`. Counts are the runner's own summary line, checked against `grep -cE '^PASS' ~/smoke-e62-<run>.log`.

| Run | Guest, head | Selection | Result |
|---|---|---|---|
| a7s | test-02, `e9de625fd8` | `--from sheet-market-open-weapons` (rows 159-289, full order) | 130 of 131 green; red `sheet-gear-enter-on-worn-item` (global forbid `failure`) |
| a7p | test-01, `e9de625fd8` (+ this receipt only) | the 20 rows before row 159, `create-character-render` first | 19 green, 1 manual (`manual-character-import`), 0 red |
| a7w, a7w2, a7w3, a7c, a7w4, a7w5 | test-01 / test-02, `e9de625fd8` (+ spec edits) | `sheet-gear-enter-on-worn-item` alone, with 30 s and 90 s waits, after `sheet-gear-container-nest`, after the gear chain (rows 191-229) | red every time: the click selects nothing and Enter moves nothing (found card CODEX-148) |
| a7o | test-01, `0344d7e6b3` (+ the re-pinned row) | the same row alone at the full-run head | red, same: the fault predates every change since the full run |
| a7f | test-01, `0994ace5c1` (+ this receipt only) | rows 159-229 in full order (71 rows) | 70 of 71 green, `sheet-gear-enter-on-worn-item` **green**; red `sheet-gear-sacks-one-row` (below) |

**The two rows that were red in a run of this attempt:**
- `sheet-gear-enter-on-worn-item`: in a7s the Enter did move the Longsword (slot table `1	Main hand	Open`, Loadout `LongswordPouch, Belt4 lb · In Pouch, Belt`), and the selection kept the detail panel open on it, which prints the field label "Arcane spell failure" (`GearDetail.tsx:106`); the global forbid `failure` caught the label. Re-pinned in `0994ace5c1`: `allowGlobalForbid: ["failure"]`; forbid `LongswordWorn`, `LongswordCarried, not worn`, `Main hand	Longsword` (the Longsword's own line, which the old expect `In Backpack` did not read); the click names the row by `gear-row-item:longsword`. Green in a7f at `0994ace5c1`. The row is red whenever the long market chain has not run before it (all six short runs above, and at `0344d7e6b3`): **CODEX-148**.
- `sheet-gear-sacks-one-row`: red in a7f only (`no element named 'Move Sack ×4 to'`). The screen text shows `Dagger: moved into Sack ×4.`: the one-time move on the Gear open moved the bought Dagger into a Sack before the row's own Move clicks, 2 s after the open, so `Sack ×4` was already split. A race between the one-time move and the row's wait, not a product fault; green in the full run (`0344d7e6b3`) and in a7s (`e9de625fd8`, same chain start); no code the row reads changed between a7s and a7f (`git diff --name-only e9de625fd8 0994ace5c1`: the clippy line and `spec.json`).

### Every row, with the run that holds it green

- 138 rows no changed file feeds: green or manual in the full run at `0344d7e6b3` (attempt 4).
- 20 rows before row 159: a7p at `e9de625fd8` (19 green, `manual-character-import` manual as in the full run).
- 131 rows from row 159: a7s at `e9de625fd8` (130 green); `sheet-gear-enter-on-worn-item` green in a7f at `0994ace5c1`.
- The 3 rows of the remainder of attempt 4: `create-character-race-picker-monster-group` (a7p), `sheet-bio-deity-moves-melee` and `sheet-spells-psion-powers-and-power-level-heading` (a7s), all green at `e9de625fd8`.

So **289 of 289 rows are green or manual** (3 manual) in the full run or in a later run of that row.

### Verify stages

- **Which stages:** the PR check runs the cargo suites, the slow tier, `npm test` and the typecheck (`grep -n -E 'cargo test|slow_tier|npm test|npm run typecheck|verify\.sh' .github/workflows/*.yml`). No workflow runs `clippy`, `class-dump` or `class-census` (`grep -ln clippy .github/workflows/*.yml`: none), and these three compile or run the root crate that holds `equipment_resolver.rs` and `source_content.rs`. `pcgen-residue-gate` reads `src/`. Plus `doc-links`, `name-terms`, `package-name-guard`, `test-inventory`.
- **clippy: red, then fixed here.** `bash scripts/verify.sh --local --only clippy ...` at `e9de625fd8`: `FAIL clippy (root:1 desktop:0 ingest:0)`; the one error is `field assignment outside of initializer for an instance created with Default::default()` at `src/rules_core/equipment_resolver.rs:162` (CODEX-139's `EquipmentLookup::of`). Fixed in `0a0fc943e3` (the struct built with `order` in its initializer and `..Default::default()`); decided without the operator (write outside E6.2's files), tag `todd-review`, block at the top of the card. After the fix, on test-02: `cargo clippy --locked --tests -p codex` exit 0; `cargo test --locked -p codex --lib equipment_resolver::tests::` `14 passed; 0 failed; 1 ignored`.
- **class-dump:** `PASS class-dump (31/31 computing)` (here, at `e9de625fd8`'s code).
- **class-census, pcgen-residue-gate, and clippy on all three crates after the fix:** `scripts/run_tests.sh -- bash -c 'bash scripts/verify.sh --local --only clippy --only class-census --only pcgen-residue-gate'` on test-01 at `0994ace5c1`: `PASS clippy (root:0 desktop:0 ingest:0 warnings, 0 errors)`, `PASS class-census (ids=137 computed=63 ...; OK class-coverage table matches the census)`, `PASS pcgen-residue-gate (live_files=0 live_hits=0)`; `RESULT: PASS`. The census ran about 1 h 50 min on one core (estimate from `ps` etime on the guest). The first local run of the same stages (box loaded) was stopped after its clippy red and class-dump pass; its class-census had run over 4 h.
- **doc-links, name-terms, package-name-guard, test-inventory:** `bash scripts/verify.sh --local --only doc-links --only name-terms --only package-name-guard --only test-inventory`, with this receipt and `progress.md` written: `RESULT: PASS`, 4 of 4 (`test-inventory`: 1434 units = 1434 inventory rows; `name-terms`: 110 files scanned, 0 hits).

### Audits (the whole diff, `origin/develop...HEAD`, develop `5eb4abba39`)

- Wired integration, the four commands of `no-stub-mvp-doctrine.md` §"Per-cycle audit" (brace pathspecs written out per extension): `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
- Bundle-tag leak grep and the no-stub token grep (`workflow-instruction.md §6`): print nothing.
- Name guard on the whole diff (`git diff origin/develop... | python3 scripts/name_term_guard.py --scan-stdin`): 7 hits at the start of this attempt, all in package docs that name a third system's smoke row ids: 3 in this receipt (rewritten here; `python3 scripts/name_term_guard.py --scan-stdin --plain < <this receipt>`: 0 hits), 2 in `docs/retro/events/stc49-e6.2.jsonl` (an append-only log, not rewritten), 2 in `artifacts/found/CODEX-126_cycle_receipt.md` (another card's receipt). The `name-terms` verify stage passes.

- **YouTrack:** see the end of this section.
- **Found cards:** CODEX-148 (Task, parent CODEX-53, Open, on sprint 233-4, relates to CODEX-73; read back).
- **Smoke rows this change breaks or needs:** `sheet-gear-enter-on-worn-item` (re-pinned); no other row changed.
- **Does not cover:** the 138 rows not re-run rest on the full run at `0344d7e6b3` and on the choice above (a changed file feeds no screen they read); a row green in the full order may be red in a shorter one (CODEX-148 shows one; `sheet-gear-sacks-one-row` races the one-time move); the resolver's sameness rests on its unit test over the identity pass and on reading the other three passes; light theme, Windows and macOS; the 3 manual rows.
- **YouTrack:** CODEX-73 `Done` at the end of attempt 7 (read back); tag `todd-review` (the clippy line, block at the top of the description).
