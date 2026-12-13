# Scout E4.1 (Run B2), read-only
SHA read: 94396f2d42939e59c7be470f4dc393ab51e4f35a (origin/tranche-47); card branch origin/stc47/e4.1 @ 509f4f6197 (6 commits). Base check b7de7a56a5 ancestor of origin/tranche-47: OK.
Kanban at that SHA: E0.MC complete; E4.1 todo, deps met.
Card branch merge-base cadb95e2e1 (the B1 scout SHA) is an ancestor of origin/tranche-47: the branch needs a rebase, not a rebuild.
Command: git diff --name-only cadb95e2e1 origin/tranche-47 | grep -Fxf <(git diff --name-only origin/tranche-47...origin/stc47/e4.1)
Files changed on BOTH sides since the merge-base: docs/testing/test-inventory.md, docs/testing/test-inventory.tsv only (generated md + tsv rows: union merge, then `test_inventory.py render` and `check`). No data, src, golden_digests, pi-sweep, script overlap.
B1 scout (B1/e4.1/scout.md, SHA cadb95e2e1): 4 claims moved then; none of the tranche-47 commits since touch the E4.1 files, so those findings carry over unchanged. Claims moved at B2: 0.
Rebase plan: rebase stc47/e4.1 (unpushed to tranche-47, safe) on origin/tranche-47; resolve inventory by union; rerun census acceptance, the six-spell test, then one verify; fold, close.
RED: the lead's command, B1 reproduced `264 []` exit 1 on the pre-change tree; not re-run here (read-only; data file unchanged upstream: no diff in data/rules_tables since cadb95e2e1).
Open questions: none new; D-14 defaults Q1-Q5 as in the B1 scout.
Does not cover: no cargo or census run in this stage.
