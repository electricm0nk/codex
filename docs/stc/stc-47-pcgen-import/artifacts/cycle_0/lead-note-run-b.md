# The lead's note for Run B (2026-12-07)

Every stage of every Run B card reads this file first. It wins over older card text.

- Read decisions.md §3 rulings D-26 to D-32 before you start; they were made in Run A and they win over older card text.
- D-30: a guest holds no apps/desktop/node_modules; run npm tests as `scripts/run_tests.sh -- bash -c 'cd apps/desktop && npm ci && npm test'`.
- D-26: commit no raw test log.
- D-32: the name gate reads the net diff (`git diff origin/develop...origin/tranche-47 | python3 scripts/name_term_guard.py --scan-stdin --token-shapes`).
- GUEST DISK: guest test-01 filled twice in Run A (preflight-disk FAIL). If a guest run fails on disk, do not reset the guest; run the test on the door's next lane (the other guest, then local) and say so in the receipt.
- FIX STAGE: list a point in `declined` only when a ruling by the lead or operator is needed, and write the exact ruling you need; a point you can fix, you fix.
- REFUTERS: refute only on a point that makes the acceptance false or damages another surface.
- CLOSE STAGE: in the kanban row change only the Status column and the last column, never the Plan column; follow workflow-instruction.md §6 close text exactly (union merge for a test-inventory, kanban or progress conflict; board read must exit 0 before the commit).
