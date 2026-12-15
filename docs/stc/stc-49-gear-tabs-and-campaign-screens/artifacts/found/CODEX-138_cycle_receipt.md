# Cycle receipt: CODEX-138, the Couatl at character creation with the whole corpus

- **Card ID:** CODEX-138 (found by E6.2, CODEX-73). Relates to CODEX-73.
- **Status:** complete.
- **Base:** `origin/tranche-49` at `1957ad91bd`; branch `stc49/CODEX-138`, worktree `.worktrees/stc49-CODEX-138`.
- **Commits:** `fbe991a420` (unit test, row re-pin, inventory render; `1022c71efc` before the rebase over CODEX-141, the
  head the green smoke ran at) and `814d941a22` (this receipt); landed on `tranche-49` by fetch, rebase, push.
- **Build scope:** the one new unit test only (AGENTS.md rule 10), `cargo test --locked --bin codex-desktop --
  every_monster_table_creature_is_offered_or_withheld_by_name` through `scripts/run_tests.sh` (both guests held, so it
  ran here with `CARGO_TARGET_DIR=$HOME/cargo-target/stc49-CODEX-138`, deleted after): `1 passed; 0 failed; 1693
  filtered out`. No TypeScript changed: no `npm test`, no typecheck. Not the desktop or workspace suite (the PR check
  runs them).
- **YouTrack:** `Done`, read back after the change. Comments by this card: 3 (start; cause and fix; done).
- **Found cards:** none.
- **Smoke rows this change breaks or needs (for E6.2):** `create-character-race-picker-monster-group`, re-pinned and
  green on `test-01` (below). No other row changes.
- **Does not cover:** see the section of that name at the end.

## Cause: the row, not the product

The card read the row's failure as "the roster offers no Couatl". It does offer it.

1. **Unit test, whole corpus.** The unit test binary reads the compile-time checkout, which holds every book of
   `data/corpus` (the same root a dev build has used since CODEX-122, `b6a8f792e8`). The new test
   `character_hub::tests::every_monster_table_creature_is_offered_or_withheld_by_name` checks every row of every
   monster table: its key is offered (`race:<key>`) or named in a roster diagnostic (`<key>:`), and `race:couatl` is
   offered. It passed on its first run. So no creature is dropped without a reason, and the Couatl is offered.
2. **The running app.** The row at `1957ad91bd` on `test-01` (log `smoke-a`, not committed):
   `FAIL create-character-race-picker-monster-group -- target not found: 'Couatl ( (no option 'Couatl (' in 'Couatl (')' at row step 3/3`.
   The text `no option ... in ...` comes from `uiProbe.ts`'s `select` case *after* it found the `<select>` by the
   name `Couatl (`. A select's name is its options' text, so the Couatl option was there. The probe then
   compares `text` with each option's **whole** text (`candidate.text === wanted`); the option reads `Couatl (B1)`,
   so `Couatl (` never matches.
3. **The expect string could not pass either.** The body text is `innerText`, which leaves out a `<select>`'s option
   text: the same run's screen text holds `Dwarf racial modifiers: +2 CON, +2 WIS, -2 CHA` but no `Dwarf (CRB)`. That is
   also why the card's `grep -i couatl` over the screen text found nothing.

So the row was red on its own text. Commit `2a70a072c2` added it with that text. This card did not check whether it
was ever green before CODEX-122.

**Fix (the source is the row):** `select` `Couatl (B1)` (the option's whole text), and expect
`Couatl racial modifiers:`, the line the form prints for the race you pick (`CreateCharacterForm.tsx`, `{selectedRace.label} racial modifiers:`).
Notes updated. `docs/testing/ui-smoke-inventory.md` rendered again (`node scripts/ui-smoke/render-inventory.mjs`:
289 rows, 19 screens).

**STC-48 overlap:** none. `git diff --name-only origin/develop...origin/tranche-48` names `character_hub.rs`, but
`git diff origin/develop...origin/tranche-48 -- apps/desktop/src-tauri/src/character_hub.rs | grep -i 'monster_race\|race_creation_roster\|couatl'`
prints nothing. This card adds only one test function in that file, inside the tests module, next to
`no_class_picker_offers_a_monster_class`.

## What changed

| File | Change |
|---|---|
| `apps/desktop/src-tauri/src/character_hub.rs` | new test `every_monster_table_creature_is_offered_or_withheld_by_name` (no production change) |
| `apps/desktop/scripts/ui-smoke/spec.json` | row `create-character-race-picker-monster-group`: select text, expect, notes |
| `docs/testing/ui-smoke-inventory.md` | rendered again |
| `docs/retro/events/stc49-codex-138.jsonl` | one `correction` event (the card's premise) |

The test is in an existing file, so there is no new inventory row.

## Tests: red, then green

- **Red (the row):** `scripts/run_tests.sh -- bash -c 'cd apps/desktop && ... node scripts/ui-smoke/run.mjs --only create-character-render,create-character-race-picker-monster-group --out $HOME/smoke-c138-a'`
  on `test-01` at `1957ad91bd` plus the uncommitted test: `1/2 green, 1 red`; the reason is the one above (`no option 'Couatl ('`).
  It went red because the probe compares the option's whole text. A missing option was not the cause.
- **The unit test was never red.** It was written to make the product fail if the card were right, and the product
  passed. It now guards the card's criterion: a creature is offered or withheld with a named reason.
- **Green (the row):** the same command with `--out $HOME/smoke-c138-b`, on `test-01` at `1022c71efc`:
  `PASS create-character-render`, `PASS create-character-race-picker-monster-group`,
  `2/2 green, 0 red, 0 blocked, 0 manual, 0 not-run (M = 2 rows)`, `SMOKE_EXIT=0`; the row's screen text holds
  `Couatl racial modifiers: +10 STR, +6 DEX, +10 CON, +6 INT, +8 WIS, +6 CHA`.
- **Green (unit):** `test character_hub::tests::every_monster_table_creature_is_offered_or_withheld_by_name ... ok`.

## Audits (diff against `origin/tranche-49`; section 6)

1. Bundle-tag leaks: no output.
2. No-stub grep: no output.
3. Name guard: `name-terms: stdin 63 lines, 0 hits`, exit 0.
4. Wired integration: `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
5. Write scope: `spec.json`, `character_hub.rs` (test only), `ui-smoke-inventory.md`, this receipt, the retro event.
   `character_hub.rs` and the smoke spec are outside the lane rule of section 2.2. The dispatch for this card names
   them (it says to start in `character_hub.rs` and to re-pin the row).

## Does not cover

- The unit test matches a diagnostic by the substring `<key>:`. A diagnostic that names another creature whose
  name ends in the same key would also satisfy it. It does not prove that each reason is right. It proves only that
  a reason exists.
- It checks the roster the unit test binary builds from the compile-time checkout. A packaged tester build reads its
  generated `corpus_bundle`. This card did not run a tester build.
- One smoke row only, not the full smoke (as dispatched). The withheld-race reasons (82 monster lines on screen) were
  not reviewed for correctness.
