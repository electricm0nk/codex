# Cycle receipt: CODEX-129, an item made with the Market's Create never shows on the Gear tab

- **Card ID:** CODEX-129 (found by E6.2, CODEX-73). Relates to CODEX-73.
- **Status:** complete.
- **Base:** `origin/tranche-49` at `66e06f16b5`; branch `stc49/CODEX-129`, worktree `.worktrees/stc49-CODEX-129`.
- **Commits:** `c9f731fc17` (probe pass: the row reads the Pack tab, loose expect), `4347e39bf1` (the row pinned to
  the Pack tab's text, inventory rendered), and this receipt's commit. Landed on `tranche-49` by fetch, rebase, push.
- **Build scope:** no product code changed (`git diff --name-only origin/tranche-49...HEAD` lists `spec.json`,
  `docs/testing/ui-smoke-inventory.md` and this receipt), so no unit test and no typecheck apply. The spec schema
  test `npx tsx src/testSupport/uiSmokeSpecSchema.test.ts` ran through `scripts/run_tests.sh` on `test-01` at
  `4347e39bf1`: exit 0 (`SCHEMA_OK` in `~/smoke-c129-c.log`).
- **YouTrack:** `Done`, read back after the change. Comments by this card: 3 (start; cause and passes; the end
  comment). No tag: the re-pin follows `decisions.md` D-13 and the brief's "re-pin any row text"; no ruling was made.
- **Found cards:** none.
- **Smoke rows this change breaks or needs (for E6.2):** `sheet-market-create-item-carried` (re-pinned, green).
  No other row changed.
- **Does not cover:** see the section of that name at the end.

## Cause: the row, not the product, and not CODEX-122's

The created item is on the Gear screen. It lists on the **Pack** tab, and the row read the **Loadout** tab.

- `handleMarketCreate` (`CharacterSheet.tsx`) calls `create_custom_item`, which writes the record to `custom.json`;
  `held_copy_rows` (`character_hub.rs`) lists every custom equipment record as held ("Every custom equipment record
  is held", `decisions.md §25` (c)). Nothing drops it.
- A carried item that is not worn is not on the Loadout list (`loadoutList.ts`, `decisions.md` D-13, the same rule
  that moved CODEX-122's Whetstone and Arrows rows to `gear-tab-pack`). The Camping Kit has no slot, so it lists on
  Pack, under "Not packed" (Aldric's clone has no carried container).
- The Market's own Inventory panel lists only what the Market can buy back; a custom item has no price there
  (`sellableCopies` in `listHeldEquipment.ts`), so its absence there is by design.
- CODEX-122's cause (an empty dev-build `data/corpus`) does not touch a custom record: it has no corpus base, so it
  never lands in the "not shown (outside demo corpus)" note, which is what the card saw.

## Smoke rows

Every run: `scripts/run_tests.sh -- bash -c 'cd apps/desktop && (test -d node_modules || npm ci --silent) &&
RUN_DESKTOP_AGENT=<agent> node scripts/ui-smoke/run.mjs --only sheet-market-create-item-carried --out
$HOME/smoke-c129-<x>; echo SMOKE_EXIT=$?'`, all on guest `test-01`. Logs `~/smoke-c129-{a,b,c}.log` and row texts
`~/smoke-c129-{a,b,c}/` on the dev box (copied back from the guest; not committed). Counts from the runner's summary
line and `grep -E '^(PASS|FAIL|BLOCKED)'` on each log.

| Pass | SHA | Row | Result |
|---|---|---|---|
| a | `66e06f16b5` (base, old row) | `sheet-market-create-item-carried` | 0/1: `expected string missing: 'Camping KitCarried, not worn7 lb · Carried'`. The screen (Market open over Loadout) shows `Created Camping Kit (carried).`; the Loadout list holds only Longsword and Chain Shirt: the fault the card names, reproduced. |
| b | `c9f731fc17` (Escape, 15 s, `gear-tab-pack`; expect `Camping Kit`) | the same | 1/1. The Pack tab reads `Not packed` / `7 lbCustomCamping KitCarried`; `TOTAL WEIGHT 36 lb`; `AC 16 · 36 lb carried`. |
| c | `4347e39bf1` (pinned) | the same | 1/1 green |

**The re-pin** (`spec.json`, inventory rendered again: `node scripts/ui-smoke/render-inventory.mjs`, 289 rows,
19 screens): after `Create item` the row presses Escape (closes the Market), waits 15 s for the dev build's writes
and the one-time move (as CODEX-122's rows do), clicks `gear-tab-pack`, waits 1.5 s. Marker `Not packed`. Expect
`7 lbCustomCamping KitCarried` (the row: weight, kind, name, where) and `AC 16 · 36 lb carried` (the carried total:
Longsword 4 + Chain Shirt 25 = 29 lb worn, plus the kit's 7; the same screen shows `Worn in slots: 29 lb`). The old
marker `Created Camping Kit (carried).` is the Market's status line and is gone once the Market closes; the 36 lb
total stands for the create having taken effect.

## Audits (`origin/tranche-49...HEAD`)

1. Bundle-tag leaks: prints nothing.
2. No-stub: prints nothing.
3. Name guard: `name-terms: stdin 26 lines, 0 hits`, exit 0.
4. Wired integration (doctrine §"Per-cycle audit"): `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`,
   `OK_NO_WOULD_STRINGS` (no code file in the diff).
5. Write scope: `spec.json` and `ui-smoke-inventory.md` (E6.2's files; the brief allows re-pins), this receipt.
   STC-48 overlap: none (`git diff --name-only origin/develop...origin/tranche-48 | grep -E "spec.json|ui-smoke-inventory"`
   prints nothing).

## Does not cover

- One guest (`test-01`), one window size, one green run of the pinned row (pass c) plus the loose pass b.
- A created item with a slot (it would list on Loadout), with a price (the paid line), or a container; only the
  row's weight-only item.
- The full 289-row smoke: E6.2 runs it once after all fixes.
- The 15 s wait is timing-dependent (CODEX-122 attempt 2, key `smoke-click-on-disabled-control`); a slower guest
  could need longer.
