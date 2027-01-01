# Resume receipt — Run A closed (the lead, 2026-12-06)

- **Status:** Run A `complete`: 19 of 19 cards
  (`awk -F'|' '$10 ~ /^ A *$/ {n++; if ($5 ~ /^ complete *$/) c++} END{print c" of "n}' docs/stc/stc-46-rule-packs/kanban.md`).
  The package is not closed: 26 of 54 cards are complete (the same file, field 5).
- **Branch tip:** `origin/tranche-46` at `d3016afe29` plus this commit. No PR is open; Run A does not merge.
- **Runs:** `wf_da655485-642` (rA), `wf_5bd7cc8f-c60` (rA2), `wf_2483adb3-304` (rA3). None is resumed.
- **closure check:** E2.MC's row is `complete`; its receipt holds `closure check`, `RED`, `Does not cover`
  (`grep -c -i -E 'closure check|RED|Does not cover' artifacts/epic_2/E2.MC_cycle_receipt.md`); lane trees
  `stc46-main`, `stc46-rules`, `stc46-checker` print nothing for `git status --porcelain`; G-K's three ranges exit 0.
- **RED:** E2.MC's dispatch RED is in `progress.md ## Dispatch log` (exit 1 at `bad917cf3a`, exit 0 now:
  `test -s docs/stc/stc-46-rule-packs/artifacts/epic_2/E2.MC_cycle_receipt.md`).
- **Rules applied:** `artifacts/epic_0/run-plan.md §8`: no figure passes 1.5; the work left is 459 – 1359 min
  (0.94 days high), under 7 days. Dispatch may go on.
- **Next:** Run B in a new session, a new Workflow run, `START=E3.1`: lanes `engine` (E3.1) and `import` (E5.1)
  start; lane `packa` (E4.1) waits for Q-1 and Q-2 (`progress.md ## Operator questions`). **Update 2026-12-07:** Q-1 is yes; E4.1 starts with the other two lanes. Q-2 is open and holds E6.5 (Run C).
- **For the Run B dispatch notes:** E3.1 must refuse a `when` with no comparison; E4.1's list is 1,685 lines;
  run `python3 scripts/test_inventory.py check` after a rebase that joins two lanes' tests; count
  `pgrep -c -x cargo` before each local cargo command (STC-47 shares the limit of 3 and both guests); the
  pre-push hook is live on `tranche-46` and `stc46/*`; if `develop` holds 0.47 at E7.2, see `epic-breakdown.md §0`.
- **Lane trees:** `stc46-main`, `stc46-rules`, `stc46-checker` have no card left; they and their branches are kept
  for the operator and are swept at closure (E7.1). `$HOME/cargo-target/stc46-checker` is deleted (E2.MC).
- **Does not cover:** the full verify did not run green on the final tree (51 of 53 stages passed at
  `bad917cf3a`; the 2 failed stages and 2 more were re-run green after the fix; 49 of 53 were not re-run at
  `d3016afe29`). The Run B figure has no measured card of its own kinds (0 of 17).
