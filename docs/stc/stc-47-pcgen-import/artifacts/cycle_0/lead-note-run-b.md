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

## Added 2026-12-09 (after run B2's stops)

- Read rulings D-33 to D-36 (decisions.md §3) and Q-6 (decisions.md §7.9). They change the tokens and file lists of E4.1, E4.7, E4.13n3 and E6.4a, and they rule the Sentinel's Fortitude save good (E4.2). Where the card text in epic-breakdown.md names other tokens for these cards, the board row and the ruling win.
- A PUSHED CARD BRANCH IS NEVER FORCE-PUSHED. To bring it up to date, merge origin/tranche-47 into it (a merge commit is fine), or rebase a local copy and push the result to tranche-47 fast-forward in the close step. "The rebase needs a force-push" is not a reason to stop.
- E4.1: the fold now runs (D-33). The close step needs 0 of the card's rows left in the committed lists after the fold; if rows are left, the fix stage closes them or names each by sub-cause.
- NAME GATE BEFORE EVERY COMMIT THAT REACHES tranche-47 (fold and close stages too): run `git diff origin/develop...HEAD | python3 -I scripts/name_term_guard.py --scan-stdin --token-shapes` after the commit and before the push; it must print 0 hits. On 2026-12-09 two copied refuter verdicts (E4.3, E6.5) put a guarded word on the branch; the lead reworded them. A third-party game is "Pack A" or "Pack B" in every file of this package, a verdict or a log line included.

## Added 2026-12-09 (2): cargo limit

- A cargo stage that ends with exit 75 ("cargo slot wait ran out") is a slot wait. It is not a test failure and it is not a pass. Run the stage again.
- Before a long local verify, count the cargo processes: `pgrep -c -x cargo`. If the count is 3 or more, wait or use a test guest.
- Do not edit `scripts/verify.sh`, `scripts/run_tests.sh`, `scripts/compile-cache.sh` or `scripts/cargo_shards.py`. STC-46 card E7.1 changes them (commit `c7cc90e417` on `origin/tranche-46`). The change reaches this branch through `develop`.

## Added 2026-12-09 (3): rulings D-37 to D-39, lock waits, verdict files

- D-37: E4.1 is complete. Its 2 rows left belong to E4.13h by the owner map.
- D-38: E4.13n2 holds `sheet`, `adapter` and `print` also. It finishes the Skills panel, the worn custom item and Show the math.
- D-39: E4.13n4 holds `map` and `hub` also, cargo `all`.
- Lock wait: if a token lock is held by a card of a live run, poll every 60 s for up to 240 min (not 90). Take no other lock while you wait, and free every lock you hold before you wait. Then return `declined` and name the holder.
- A refuter verdict file that goes into the repo: before the commit, run `python3 scripts/name_term_guard.py --scan-stdin --token-shapes < <file>`. It must print 0 hits. A file name or a short name of another pack's engine is a hit also; write "the Pack A adapter file" or "the Pack B adapter file". 3 cards failed this in runs B2 and B3.

## Added 2026-12-10: every lock waits 240 min

- The 240 min wait is for EVERY lock: a token, a lane and a build slot (`build-1` to `build-4`). If one build slot is held, try the other slots first. Two runs can be live at one time; a lock held by a card of another live run is not a reason to decline before the 240 min end.
