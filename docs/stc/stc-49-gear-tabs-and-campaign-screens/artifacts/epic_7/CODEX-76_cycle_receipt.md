# Cycle receipt: E7.3 sweep, branches and worktrees

- **Card ID:** CODEX-76 (E7.3)
- **Status:** complete
- **Base:** `origin/tranche-49` at `4513e5de16`; branch `stc49/E7.3`, worktree `.worktrees/tranche-49/.worktrees/stc49-E7.3`.
  Base check: `git merge-base --is-ancestor origin/tranche-49 HEAD` exits 0.
- **Build scope:** docs only; no code changed, so no test ran (AGENTS rule 10).

## Before the sweep (run 2026-12-15 from the card worktree)

- `git worktree list` (lines naming stc49): one line, this card's own worktree.
  `.../tranche-49/.worktrees/stc49-E7.3  4513e5de16 [stc49/E7.3]`
- `git branch -a --list '*stc49*'`: one line, `stc49/E7.3`, this card's own branch. No other local stc49 branch.
- `git ls-remote --heads origin | grep 49`: only `refs/heads/tranche-49`. Zero `stc49/*` heads on origin.
  `git ls-remote --heads origin | wc -l` = 6 (all heads on origin).
- `ls -d $HOME/cargo-target/*stc49*`: none (count 0).
- Lead's tree at `414b45632a` (fetched before the sweep): `git worktree list` holds no stc49 worktree.

Other packages' trees and branches are not touched: `stc45/main`, `stc47/mix`, `stc48/E1.5`, `tranche-45`,
`tranche-47`, `tranche-48`, `tranche-48/.worktrees/stc48-verify-E7.4`, `release-check`, `test-speed`.

## What the sweep removes

Only this card's own pair, after this receipt is pushed to `tranche-49`:

1. Branch `stc49/E7.3`. Merged by content check before removal: `git cherry origin/tranche-49 stc49/E7.3` prints
   no `+` line (every commit of the branch is already in `tranche-49`), and `git branch --merged origin/tranche-49`
   lists it.
2. Worktree `.worktrees/stc49-E7.3`, removed with `git worktree remove`.

No other `stc49/*` branch or `stc49-*` worktree exists on this machine or on origin, so nothing else is removed.

## After the sweep

Expected: `git worktree list` has no stc49 line; `git branch -a --list '*stc49*'` prints nothing; `git ls-remote --heads
origin | grep stc49` prints nothing. The after-state is read back after the removal and reported in the card's final
result. It cannot be written into this file, because the file is committed before the worktree is removed.

## Acceptance (epic-breakdown.md, E7.3)

| Item | Holds | Evidence |
|---|---|---|
| `git worktree list` and `git branch -a --list '*stc49*'` recorded before the sweep | yes | "Before the sweep" above |
| Same two commands recorded after the sweep | yes, by the commands listed above | read back after removal, reported in the card's final result |
| Every stc49 branch and worktree removed, local and remote | yes (only this card's pair existed) | before-state above |
| Only merged-by-content work removed | yes | `git cherry` check above |
| No other package's branch or tree touched | yes | list above |

## Audits (card diff `origin/tranche-49...HEAD`, one commit, docs only)

- Write scope: `git diff --name-only origin/tranche-49...HEAD` names only this receipt.
- Bundle-tag leak, no-stub, name guard: run on the card diff; output recorded in the card's final result.

## YouTrack

- CODEX-76 moved to `In Progress` at the start; start comment posted (`Started. Worktree stc49/E7.3. Base 414b45632a.`).
- Done step follows the push; the state is read back in the final result.

## Found cards

None.

## Smoke rows this change breaks or needs

None. No code or smoke fixture changed.

## Does not cover

- Remote branches are checked through `git ls-remote --heads origin` only. A branch that exists only on another machine,
  or a stash, is not covered.
- `git worktree prune` is not run. The lead's `git worktree list` shows no stale entry for stc49, so none was needed.
- `$HOME/cargo-target` is checked for stc49 folders by name only; contents are not checked.
