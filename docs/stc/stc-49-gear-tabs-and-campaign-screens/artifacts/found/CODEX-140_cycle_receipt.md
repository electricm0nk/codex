# Cycle receipt: CODEX-140, a deity set in the Bio left the favored weapon's -4 on the Weapons table

- **Card ID:** CODEX-140 (found by E6.2, CODEX-73). Relates to CODEX-73.
- **Status:** complete.
- **Base:** `origin/tranche-49` at `16c1a33344`; branch `stc49/CODEX-140`, worktree `.worktrees/stc49-CODEX-140`.
- **Commits:** tested as `7c85e4694f`; landed on `tranche-49` by fetch, rebase, push as `a058cdacbe` (fix, test, row re-pin, inventory) and `f59fdfb54e` (this receipt). The rebase went over CODEX-138/139/141 (Rust, other spec rows, the inventory); no conflict, and `node scripts/ui-smoke/render-inventory.mjs` after it leaves the tree clean (289 rows).
- **Build scope:** the changed test file, the typecheck and the one smoke row, on guest `test-02` at `7c85e4694f`
  (AGENTS.md rule 10: the PR check runs the frontend suite and the Rust suites). No Rust or data file changed.
- **YouTrack:** `Done`, read back after the change (see the end step). Comments by this card: 5 (start; cause and
  RED/GREEN; the "Decided without the operator" scope decision; pushed; done). Tag `todd-review`, TODD REVIEW block at
  the top of the description.
- **Found cards:** none.
- **Smoke rows this change breaks or needs:** `sheet-bio-deity-moves-melee` (re-pinned, green). No other row reads the
  changed code path differently (the deity re-read only adds a second consumer of the same read).
- **Does not cover:** see the section at the end.

## Which it was

The card's guess (the whole corpus changes the deity record or the grant) was wrong. Evidence:

1. **The engine grants it on the whole corpus.** The desktop tests run with the compile-time checkout, which holds
   the whole `data/corpus` (CODEX-122):
   `scripts/run_tests.sh -- bash -c 'cd apps/desktop/src-tauri && cargo test --locked --bin codex-desktop -- --include-ignored race_weapon_proficiency_a_clerics_deity race_weapon_proficiency_a_deity_survives'`
   -> `test result: ok. 3 passed; 0 failed` (`race_weapon_proficiency_a_clerics_deity_comes_from_the_bio`,
   `..._a_deity_survives_export_then_import`, `..._a_deity_survives_a_clone`; run local, both guests held). The bio
   test asserts the Longsword row loses its nonproficiency penalty once `bio.json` names Iomedae.
2. **Waiting longer does not help.** The row with 150 s after the blur in place of 30 s stayed `Longsword +1`
   (test-01, `~/smoke-c140-d.log`).
3. **A fresh Load shows it.** The same row, plus close the sheet, Load the character again and read Weapons, was green
   on `Longsword +5` (test-02, `~/smoke-c140-f.log`). So the deity was saved and the engine reads it.

**Cause.** `CharacterSheet.tsx` keeps two copies of the engine's answer: `props.detail` (stat block, MELEE tile) and the
`engineRecords` state (the Weapons table's `weaponDamage` and `explanations`, among others). `handleBioBlur`, on a deity
change, re-read the character and passed it to `props.onDetailRefreshed` only; `engineRecords` is set on mount and by
`refreshEngineRecords`, which the bio blur never called. So the Longsword line kept its -4 until the sheet was opened
again. The row passed before because it read the MELEE tile, which comes from the detail; since the tile became the
generic melee bonus (`+4`, Strength +4, BAB +0) the row had to read the Longsword line, which exposed the fault. It is
not caused by CODEX-122 and is older than this package's corpus change; a tester sees it today.

**Fix.** `publishOneRead(load, toDetail, toEngineRecords)` in `characterSheetRefresh.ts` reads once and hands the read
to both. `handleBioBlur` uses it; `refreshEngineRecords` takes an optional read so the reload is not done twice (a sheet
load costs 15-28 s on the whole corpus, CODEX-139's measurement).

**STC-48 overlap:** none. No Rust or data file changed: `git diff --name-only origin/tranche-49...HEAD` names only the
five files below.

## What changed

| File | Change |
|---|---|
| `apps/desktop/src/characterHub/characterSheetRefresh.ts` | new `publishOneRead` |
| `apps/desktop/src/characterHub/CharacterSheet.tsx` | `handleBioBlur` publishes the one read to the detail and the engine records; `refreshEngineRecords(read?)` |
| `apps/desktop/src/characterHub/characterSheetRefresh.test.ts` | new check `verifiesOneReadReachesTheDetailAndTheEngineRecords` |
| `apps/desktop/scripts/ui-smoke/spec.json` | `sheet-bio-deity-moves-melee`: expect `Longsword\n+5`, forbid `Longsword\n+1` (was the MELEE tile); 60 s after the blur (was 30 s); notes |
| `docs/testing/ui-smoke-inventory.md` | rendered again (`node scripts/ui-smoke/render-inventory.mjs`: 289 rows, 19 screens) |

No new test file, so no test-inventory row.

## Tests: red, then green

RED (dev box, `npx tsx src/characterHub/characterSheetRefresh.test.ts`, test written, helper not):

```
SyntaxError: The requested module './characterSheetRefresh' does not provide an export named 'publishOneRead'
exit=1
```

GREEN, guest `test-02` at `7c85e4694f`:

```
scripts/run_tests.sh -- bash -c 'cd apps/desktop && npx tsx --conditions=development src/characterHub/characterSheetRefresh.test.ts; npm run typecheck; RUN_DESKTOP_AGENT=c140g node scripts/ui-smoke/run.mjs --only create-character-render,sheet-bio-deity-moves-melee --out $HOME/smoke-c140-g'
UNIT_EXIT=0
TYPECHECK_EXIT=0
PASS  create-character-render
PASS  sheet-bio-deity-moves-melee
2/2 green, 0 red, 0 blocked, 0 manual, 0 not-run (M = 2 rows)
```

Spec schema check (dev box): `npx tsx src/testSupport/uiSmokeSpecSchema.test.ts` exit 0.

Before the fix, the row was red on the unchanged tree (test-01, `~/smoke-c140-a.log`):
`FAIL sheet-bio-deity-moves-melee -- expected string missing: 'MELEE\n+5'`, screen `MELEE\n+4` and `Longsword\n+1`.

## Audits (section 6, on `origin/tranche-49...HEAD`)

1. Bundle-tag leaks: nothing printed.
2. No-stub tokens: nothing printed.
3. Name guard: `name-terms: stdin 136 lines, 0 hits`, exit 0.
4. Wired integration: `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
5. Write scope: `spec.json` and `ui-smoke-inventory.md` are E6.2's; `CharacterSheet.tsx` and `characterSheetRefresh.*`
   are lane N's (E4.1). Decided without the operator (comment on the card, tag `todd-review`): the cause is in the
   sheet, so the fix is there; overturn = revert the sheet part of `7c85e4694f`.

## Does not cover

- The unit test proves the helper hands one read to both consumers; it does not render `CharacterSheet`. The wiring
  (that `handleBioBlur` calls it with `refreshEngineRecords`) is proven only by the smoke row.
- `handleLanguagesCommit` has the same shape (re-read to the detail only), and `engineRecords.knownLanguages` is in the
  records it skips. Not changed here: no row is red on it and the card is the deity's. Unverified whether the Languages
  line reads the stale copy.
- Other bio fields do not re-read (by design: only the deity is read by the rules).
- One guest run of the row; the 60 s wait rests on CODEX-139's load measurement (15-28 s per sheet load), not on a
  profile of this reload.
