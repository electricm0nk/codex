---
title: STC-49 — technical requirements
artifact_type: technical-requirements
bundle_id: STC-49
date: 2026-12-10
---

# STC-49 — technical requirements

## 1. Prerequisites (checked by E0.1)

1. The operator's go is written in `progress.md ## Operator replies`.
2. `tranche-49` holds `origin/develop` (pulled by merge as the first step of the go, `workflow-instruction.md §1` check 1) and is pushed.
3. YouTrack is reachable with write access; the board read of `youtrack.md §6` returns 200.
4. Disk: the full check of E6.2 needs about 24 GB; `bash scripts/verify.sh --only preflight-disk`. A
   `CARGO_TARGET_DIR` is `$HOME/cargo-target/stc49-<card>`, one per worktree, deleted when the card finishes. Never
   under `/tmp`.
5. At most 3 cargo lanes at once on this machine. Most cards start no cargo (`workflow-instruction.md §2.1`).

## 2. Test lanes (operator-pinned 2026-12-04; overlay section 15)

- **Fast lanes, try first:** `test-01` (`ssh -p 2222 ubuntu@10.0.0.8`) and `test-02` (`ssh -p 2223 ubuntu@10.0.0.8`),
  from the Hermes box. Ubuntu 24.04, 4 vCPU, 16 GiB, 80 GB, gold image. Check before citing a figure:
  `ssh -p <port> ubuntu@10.0.0.8 'nproc; free -g; bash -lc "rustc --version; node --version"'`.
- **Local lanes, always valid:** this machine, under the 3-cargo limit. *"Fast lanes, both, not the only lanes."* A
  run never waits for a guest.
- **The door:** `scripts/run_tests.sh`. Every agent runs tests through it.
- **One holder per guest.** Guests are disposable: copy results back, keep nothing there; no LAN access and no lab
  credentials on a guest; never print a token, a URL or a Semaphore task object. Reset is by webhook only; `204`
  always comes back; an `X-Semaphore-Task-Id` header means it started. No reset during a `Deploy terminus KVM host` run.

## 3. Normative requirements

1. **Test first.** A failing test, confirmed to fail for the intended reason, then the smallest change. Screen logic
   goes in a pure model file with its test, as the gear screen already does (`gearScreenModel.ts`); the component
   stays thin.
2. **No stubs.** Every control a user can press does its work. The four-check audit
   (`docs/governance/no-stub-mvp-doctrine.md`, section "Per-cycle audit") runs on every card's diff; its output is in
   the receipt.
3. **The engine's numbers.** A weight, a load, a hit point total or an armor class on a screen is the value the engine
   gave. A screen adds engine weights for a note; it works no rule out. A needed number the engine does not give is a
   `needs-todd` question.
4. **No silent failure.** A blocked or failed move shows the backend's message. A two-call action that fails half way
   puts things back, or says exactly what is where (`technical-design.md §2.3`).
5. **Without a drag, without a mouse.** Every drag action has a button or key path. Tabs, the triangle, the icons and
   the three log buttons are real buttons with names a screen reader reads. Open and in use differ without colour.
6. **One writer per tree.** Each card works in its own worktree (`.worktrees/stc49-<card>`, branch `stc49/<card>`)
   cut from `origin/tranche-49`. `git status --porcelain` before the first write. Never `git stash`.
7. **Write scope.** `epic-breakdown.md §2`, file level. The only backend writes are E5.2 and E5.3, in the four files
   named there (`decisions.md` D-22).
8. **Old data opens.** A `campaign.json` written before this package opens with no error and with the date column
   hidden. No schema version change.
9. **A delete deletes one thing.** E5.3 refuses every path that is not an entry file of that campaign's Adventure Log.
10. **Every figure carries its command and its denominator.** A figure not yet derived is marked "estimated".
11. **Verify at the widest build scope**, once, in E6.2: `scripts/verify.sh` full. The desktop crate
    (`apps/desktop/src-tauri`) is a separate workspace and a root sweep does not touch it; the `desktop` stage does.
12. **Names.** New tests and files are named by what they do. No `STC-49`, `tranche`, or package name in a test file
    name or in shipped code. No third-party game name except PF and SF.
13. **Test inventory.** A new test file is a row of `docs/testing/test-inventory.tsv`; then
    `python3 scripts/test_inventory.py render` and `check`.
14. **Retro events** at the moment they happen; `RETRO_ACTOR` set per agent.

## 4. Out of scope

`scope-draft.md §3` and `§6`.
