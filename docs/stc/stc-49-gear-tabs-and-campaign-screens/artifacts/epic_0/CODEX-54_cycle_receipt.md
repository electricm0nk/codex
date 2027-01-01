# Cycle receipt: E0.1 Launch preflight

- **Card ID:** CODEX-54 (E0.1)
- **Status:** complete
- **Base:** `origin/tranche-49` at `3a4a6a26cc`; branch `stc49/E0.1`, worktree `.worktrees/stc49-E0.1` (cut from `origin/tranche-49`; `git merge-base --is-ancestor origin/tranche-49 HEAD` exit 0)
- **Build scope:** doc-only commit; gates were run on the base SHA `3a4a6a26cc` through `scripts/run_tests.sh` on guest test-01.
- **Test names red then green:** none. Not a code card; the "red" is a preflight line that fails, and none did.

## workflow-instruction.md section 1 (printed output)

| # | Output | Expected | Holds |
|---|---|---|---|
| 1 | in the lead's tree: `git status --porcelain \| wc -l` = 0; branch `tranche-49`; `git merge-base --is-ancestor origin/develop HEAD` exit 0. The merge itself is the lead's go step (`77d26117ce` merged origin/develop); not repeated here | 0 / tranche-49 / 0 | yes |
| 2 | `grep -c 'Operator replies' progress.md` = 1; section holds the go (2026-12-12/13, Todd, quoted) and the lead's note taking it as given | a written go | yes |
| 3 | `git status --porcelain \| wc -l` = 0; `git worktree list \| grep -c stc49` = 1 (this card's own) | 0; none or known | yes |
| 4 | `git ls-remote --heads origin tranche-49` = `3a4a6a26cc...` | branch on origin | yes |
| 5 | overlap command: see below | the table, or the difference written | difference written |
| 6 | `ls scripts/run_tests.sh apps/desktop/scripts/ui-smoke/run.mjs` lists both | both exist | yes |
| 7 | `df -h --output=avail $HOME \| tail -1` = 1.1T | at least 40 GB | yes |
| 8 | YouTrack `tag: STC-49-intake` = 15; `subtask of: CODEX-53` = 27 | 15 and 27 | yes |
| 9 | board read `GET agiles/218-5` http 200; sprint 233-4 lists 43 cards, CODEX-53 once | 200, lists CODEX-53 | yes |
| 10 | `tag: needs-todd #Unresolved project: CODEX` = CODEX-83 only; it is an STC-48 card (E6.1 there), not in this package, blocks no STC-49 card | none blocking | yes |

## Overlap (risks-and-open-questions.md section 4)

Command (denominator in brackets):
`git diff --name-only origin/develop...origin/tranche-47 | grep -E "<section 4 pattern>"`
- `origin/tranche-47`: 0 of 0 changed files. The table said 4 of 365. Difference: STC-47 merged into `develop` (PR #450; `git merge-base --is-ancestor origin/tranche-47 origin/develop` exit 0), so its diff against `develop` is empty. The four files are now in `develop` and already inside this branch.
- `origin/tranche-48`: 20 changed files, 0 match the pattern. No backend file (`character_hub.rs`, `equipment_catalog.rs`, `spell_catalog.rs`) is in the 20.
- Local `stc47/mix` (a live STC-47 follow-up branch): matches `apps/desktop/scripts/ui-smoke/spec.json`, `docs/testing/test-inventory.md`, `docs/testing/test-inventory.tsv`. These three are already named in the table's shared-file rules (keep both sides, render again). No new shared file, so no new rule.
- `origin/stc47/mix` and `origin/stc45/main`: 0 matches.
- Not covered: branches not on origin or not under these names; a file a card creates that is not in the pattern.

## Gate commands from a fresh worktree (all through `scripts/run_tests.sh`, guest test-01, exit 0)

- `cd apps/desktop && npm ci && npm run typecheck`: exit 0.
- `cd apps/desktop && npm test`: `240/240 test files passed`, exit 0.
- E5.2/E5.3 backend commands as written:
  - `cargo test --locked -p codex --lib campaign::`: 66 passed, 0 failed.
  - `cargo test --locked -p codex --lib campaign::adventure_log`: 5 passed.
  - `cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml campaign_folder`: 18 passed in the `codex_desktop` unit-test target (other 5 targets filter to 0). The filter works, so E5.2/E5.3 can use it; its pass count is 18 today and must rise with their new tests.

## Audits (diff against origin/develop; this commit adds one receipt and a progress.md line, no code)

1 to 3 and 5 run on the diff below; 4 not applicable (no code path ships).

## Per-card rows

- **YouTrack:** CODEX-54 `Done` by the agent's own write (state read back at the end); comments: see the final comment.
- **Found cards:** none.
- **Smoke rows this change breaks or needs:** none.
- **Does not cover:** the lead's merge of `origin/develop` (check 1) was not re-run here; the overlap check sees only branches that exist now; `npm test` ran on a guest, not on the machine the operator uses; the full verify check was not run (AGENTS.md rule 10).
