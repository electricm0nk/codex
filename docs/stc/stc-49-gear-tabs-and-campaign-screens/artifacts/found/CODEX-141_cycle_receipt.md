# Cycle receipt: CODEX-141, a Psion's Spells tab printed "Level 0" / "Level 1" instead of "Power level 1"

- **Card ID:** CODEX-141 (found by E6.2, CODEX-73). Relates to CODEX-73.
- **Status:** complete.
- **Base:** `origin/tranche-49` at `16c1a33344`; branch `stc49/CODEX-141`, worktree `.worktrees/stc49-CODEX-141`.
- **Commits:** `eddf6e3836` (the fix and its test, before the rebase), and this receipt's commit; landed on
  `tranche-49` by fetch, rebase, push.
- **Build scope:** the frontend unit tests of the changed module and the type check, through `scripts/run_tests.sh` on
  guest `test-02`. No Rust changed, so no cargo ran and no `CARGO_TARGET_DIR` was made. Not the frontend full suite
  and not the desktop or workspace suites: the pull request check runs those (AGENTS.md rule 10).
- **YouTrack:** `Done`, read back after the change. Comments by this card: 4 (start; cause and red/green; pushed;
  the end comment).
- **Found cards:** CODEX-142 (Task, parent CODEX-53, Open, on sprint 233-4, relates to CODEX-141; read back): the printed spell page of a manifester has the same per-level known lines (`print/blocks/spells.rs`). It blocks nothing of this card (no smoke row pins it).
- **Smoke rows this change breaks or needs:** `sheet-spells-psion-powers-and-power-level-heading` now green; no re-pin
  (the row's text was right, the screen was wrong).
- **Does not cover:** see the end.

## Cause

The screen at `0344d7e6b3` (CODEX-73) printed `Level 0` / `Psion: known 0 of 4` and `Level 1` / `Psion: known 1 of 3`.

- The engine emits, for every casting class with no hand known table, its converted class record's `KNOWN:` columns
  as `class_chassis.<class>.spells_known.spell_level_<n>` (`explain_casting_blocks`,
  `src/rules_core/pilot_compute/spellcasting.rs`, through `converted_class_table`). The Psion record is
  `KNOWN:4,3` at level 1 (`up_classes.lst`, CLASS:Psion level 1; PCGen's bookkeeping, not the Ultimate Psionics
  rule). So a Psion 1 gets rows `spell_level_0 = 4` and `spell_level_1 = 3`.
- `spellLevelSections` (`apps/desktop/src/characterHub/spellsTabModel.ts`) read those rows through `knownQuotas` as
  per-level caps. A level with a quota is not "powers only", so it was headed `Level N`, and a cantrip section
  `Level 0` appeared. The function's own contract says a manifester's powers known is the Powers line, not a
  per-level line.
- These rows reach the screen only when the engine finds the sheet-rule package with the converted records, which
  the dev build does since CODEX-122 (`b6a8f792e8`) and a tester build does always. So testers have seen this; the
  fault predates this package.

**"highest power level 0" is right.** It is the engine row `psion_manifesting.max_power_level`,
`min(9, floor((level+1)/2), INT-10)` (`psion_max_power_level`, `src/rules_core/rules_catalog/ultimate_psionics/psion_features.rs`).
The smoke's Psion has Intelligence 10 (its power points read 2 = base 2 + (0 x 1)/2), so the highest power level is
0. Not changed.

**Fix:** `spellLevelSections` drops the known quotas of a class that has manifesting rows (`psionicClasses`). The
engine row stays: STC-48 (`origin/tranche-48`, `f8318155a7` E7.5 and the E7.2 receipt) measures
`psion spells.psion.0.known` against PCGen in its import comparison, and changes `converted_class_table` and
`spellDialogModel.ts`. An engine change would have collided with that work; this change touches neither file
(`git diff --name-only origin/develop...origin/tranche-48 | grep spellsTab` prints nothing).

## What changed

| File | Change |
|---|---|
| `apps/desktop/src/characterHub/spellsTabModel.ts` | `spellLevelSections`: the psionic class ids are read first; their known quotas are not per-level sections or lines. |
| `apps/desktop/src/characterHub/spellsTabModel.test.ts` | new `verifiesAManifesterIgnoresTheClassRecordsPerLevelKnownTable`. |

No new test file, so no inventory row.

## Tests: red, then green

`scripts/run_tests.sh -- bash -c "cd apps/desktop && (test -d node_modules || npm ci --silent) && npm test -- spellsTabModel"`, guest `test-02`:

- RED (test only): `Error: the known power's level is a power level; no section from the per-level known table: expected Power level 1, got Level 0|Level 1`; `0/1 test files passed`. The same headings the screen showed.
- GREEN (after the fix), with `spellDialogModel` too and `npm run typecheck`: `2/2 test files passed`; `tsc --noEmit` exit 0.

## Running app

`scripts/run_tests.sh -- bash -c 'cd apps/desktop && (test -d node_modules || npm ci --silent) && O=$HOME/smoke-c141; rm -rf $O; RUN_DESKTOP_AGENT=c141 node scripts/ui-smoke/run.mjs --only create-character-render,sheet-spells-psion-powers-and-power-level-heading --out $O; echo SMOKE_EXIT=$?'`
on guest `test-02` at `eddf6e3836`. Log `~/smoke-c141.log` on the dev box (not committed):

```
PASS  create-character-render
PASS  sheet-spells-psion-powers-and-power-level-heading
2/2 green, 0 red, 0 blocked, 0 manual, 0 not-run (M = 2 rows)
SMOKE_EXIT=0
```

Real store untouched (count and sha256 equal). No re-pin of `spec.json` or `ui-smoke-inventory.md`.

## Audits (card diff against `origin/tranche-49`)

1. Bundle-tag leaks: 0 lines. 2. No-stub tokens: 0 lines. 3. Name guard: `name-terms: stdin 73 lines, 0 hits`, exit 0.
4. Wired integration: `OK_NO_TOKENS`, `OK_NO_NOOP_HANDLERS`, `OK_NO_MOCK_LEAKS`, `OK_NO_WOULD_STRINGS`.
5. Write scope: `spellsTabModel.ts`, `spellsTabModel.test.ts`, this receipt.

## Does not cover

- The Add Spell window (`spellDialogModel.ts`) still reads the same per-level known rows for a Psion; it is a file
  STC-48 changes and the row did not show a fault there (Astral Traveler was offered and added). Not checked for a
  wrong "known" line in that window.
- The printed spell page (`print/blocks/spells.rs`) has the same per-level known lines by reading; not fixed here, card CODEX-142.
- Other manifesters (Wilder, Vitalist, ...) are covered by the same rule (any class with manifesting rows) but only
  the Psion was run on screen.
- The engine still emits PCGen's per-level known rows for manifesters; whether they are a rule is STC-48's call.
