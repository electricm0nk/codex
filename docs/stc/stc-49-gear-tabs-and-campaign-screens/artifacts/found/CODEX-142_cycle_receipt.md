# Cycle receipt: CODEX-142, a manifester's printed spell page printed per-level known caps from its class record

- **Card ID:** CODEX-142 (found by CODEX-141). Relates to CODEX-141.
- **Status:** complete.
- **Base:** `origin/tranche-49` at `5cd3f0b0f0`; branch `stc49/CODEX-142`, worktree `.worktrees/stc49-CODEX-142`.
- **Commits:** `3eb3e51d47` (the fix and its test, before the rebase), and this receipt's commit; landed on
  `tranche-49` by fetch, rebase, push.
- **Build scope:** the desktop crate's spell-page print tests (`print_pf_blocks_spell_page*`, 3 tests, slow tier
  included) through `scripts/run_tests.sh` on guests `test-02` (red) and `test-01` (green). Not the desktop or
  workspace suites, not the slow tier as a whole, no clippy: the pull request check runs those (AGENTS.md rule 10).
  The guests' build folder `~/cargo-target/stc49-CODEX-142` was removed on both guests at the end; none was made here.
- **YouTrack:** `Done`, read back after the change. Comments by this card: 3 (start; cause and red/green with the push;
  the end comment).
- **Found cards:** none.
- **Smoke rows this change breaks or needs:** none breaks. No smoke row prints a manifester's spell page
  (spec.json rows that name `print` and a psion or power: `sheet-progression-ledger-aldric` only, a non-psion), so the
  unit test on the print block is the proof for the Psion. No re-pin.
- **Does not cover:** see the end.

## Cause

`spells` (`apps/desktop/src-tauri/src/print/blocks/spells.rs`) fills `caster.known` from every
`class_chassis.<class>.spells_known.spell_level_N` row and prints a `Level N` line per known level with
`held of M / prepared`. For a Psion the engine emits those rows from the converted class record's `KNOWN:4,3` (the
same rows CODEX-141 found on the Spells tab), so a Psion 1 printed `Level 0 ... 0 of 4 / 0` and
`Level 1 ... 1 of 3 / 0` under its `Power points per day ... 1 of 3` line. The powers known is the one cap.

**Fix:** a caster with manifesting rows (`caster.powers` not empty) takes no per-level known row and no level from
the known table; its level lines are headed `Power level N`, as the Spells tab heads a level only powers reach since
CODEX-141. Other casters are unchanged. The engine rows stay (STC-48 measures them against PCGen).

tranche-48 does not touch this file: `git log --oneline origin/develop..origin/tranche-48 -- apps/desktop/src-tauri/src/print/blocks/spells.rs`
prints nothing. It does change `print_pf_blocks.rs` (monster casters, `d4d87085f7`, `e1d1fdb5c2`, `2e4b3f26ad`) in other
functions; this card's test edit is four lines inside the psion test, which tranche-48 does not change
(`git diff origin/develop...origin/tranche-48 -- apps/desktop/src-tauri/src/print/blocks/print_pf_blocks.rs | grep -c psions_power_points`
prints 0).

## What changed

| File | Change |
|---|---|
| `apps/desktop/src-tauri/src/print/blocks/spells.rs` | `spells`: a manifester's levels take no known row from the class table and read `Power level N`. |
| `apps/desktop/src-tauri/src/print/blocks/print_pf_blocks.rs` | `print_pf_blocks_spell_page_prints_a_psions_power_points_with_a_box_per_point` pins the level lines: one `Power level 1` with `1 / 0`. |

No new test file, so no inventory row.

## Tests: red, then green

`scripts/run_tests.sh -- bash -c 'cd apps/desktop/src-tauri && cargo test --locked -j 8 --bin codex-desktop print_pf_blocks_spell_page_prints_a_psions_power_points -- --ignored'`, guest `test-02`, at `5cd3f0b0f0` plus the test edit:

```
assertion `left == right` failed: one power level line, no per-level known cap
  left: [("Level 0", "0 of 4 / 0"), ("Level 1", "1 of 3 / 0")]
 right: [("Power level 1", "1 / 0")]
```
The derivation printed with it names `class_chassis.psion.spells_known.spell_level_0 = 4` and `_1 = 3`,
"from the class record's known table": the fault the card names.

GREEN: `... cargo test --locked -j 8 --bin codex-desktop print_pf_blocks_spell_page -- --include-ignored --test-threads=8`, guest `test-01`, with the fix:
`test result: ok. 3 passed; 0 failed` (the psion test, the archetype-granted caster, and the per-day / number-known / item-spell page; the last two prove a non-manifester's `Level N` and `N of M` lines are unchanged).

## Running app

`scripts/run_tests.sh -- bash -c 'cd apps/desktop && (test -d node_modules || npm ci --silent) && O=$HOME/smoke-c142; rm -rf $O; RUN_DESKTOP_AGENT=c142 node scripts/ui-smoke/run.mjs --only create-character-render,sheet-print-sections-spellbook-only,sheet-print-dialog-opens --out $O'`
on guest `test-01` at `3eb3e51d47`:

```
PASS  create-character-render
PASS  sheet-print-sections-spellbook-only
PASS  sheet-print-dialog-opens
3/3 green, 0 red, 0 blocked, 0 manual, 0 not-run (M = 3 rows)
```

How the rows were chosen: the spec.json rows whose steps open the Print dialog and touch the spell pages
(`python3` walk of `spec.json` for rows naming `Print` and `spell`: `sheet-print-dialog-opens`,
`sheet-print-sections-spellbook-only`, and the two Starfinder print rows, which do not use `print/blocks/spells.rs`).
Neither Pathfinder row prints a manifester; they prove the real print path still renders after the change.

## Audits (card diff against `origin/tranche-49`)

1. Bundle-tag leaks: 0 lines. 2. No-stub tokens: 0 lines. 3. Name guard: `name-terms: stdin 48 lines, 0 hits`, exit 0.
4. Wired integration: `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
5. Write scope: `spells.rs`, `print_pf_blocks.rs`, this receipt.

## Does not cover

- A Psion only, at level 1. Other manifesting classes (any `<class>_manifesting` row) take the same branch, but no
  test prints one.
- A multiclass manifester and spellcaster: the print groups by class, so each class keeps its own rule; not tested.
- The printed PDF text of the level line is not asserted (the block row is); no smoke row prints a manifester.
