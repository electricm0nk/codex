---
title: STC-48 — technical requirements
artifact_type: technical-requirements
bundle_id: STC-48
date: 2026-12-09
---

# STC-48 — technical requirements

## 1. Prerequisites (checked by E0.1)

1. STC-47 is merged to `develop`; `tranche-48` holds that `develop` (the pull of `workflow-instruction.md §0` step 1); the book tools exist
   (`scripts/book_onboarding_check.py`, `scripts/book_inventory_producer.py`).
2. The PCGen oracle is present and on the pin: `scripts/fetch-pcgen-oracle.sh`; `bash scripts/verify.sh --only preflight-oracle`.
   Figures that come from the oracle name `PCGEN_ORACLE_SHA` from `scripts/pcgen-oracle-pin.env` (`7f818006e371188e5717fd18d74d18a420747fc6` on 2026-12-09).
3. Disk: a full sweep needs about 24 GB; `bash scripts/verify.sh --only preflight-disk`. Each agent's
   `CARGO_TARGET_DIR=$HOME/cargo-target/stc48-<card>` is its own and is deleted when it finishes. Never under `/tmp`.
4. YouTrack reachable with write access, and the sprint add of `youtrack.md §6` returns 200.
5. At most 3 cargo lanes at once on this machine (`workflow-instruction.md §2.1`).
6. For E6: the pack code is in `develop` (`git merge-base --is-ancestor 9eb6b6cbec origin/develop` exits 0; `ls crates/codex-pack/src/lib.rs`),
   and the three operator answers of E6.1 are in `progress.md` before E6.2 starts.

## 2. Test lanes (operator-pinned 2026-12-04; overlay section 15)

- **Fast lanes, try first:** `test-01` (`ssh -p 2222 ubuntu@10.0.0.8`) and `test-02` (`ssh -p 2223 ubuntu@10.0.0.8`), from the
  Hermes box. Ubuntu 24.04, 4 vCPU, 16 GiB, 80 GB, gold image. Check before citing a figure:
  `ssh -p <port> ubuntu@10.0.0.8 'nproc; free -g; bash -lc "rustc --version; node --version"'`.
- **Local lanes, always valid:** this machine, under the 3-cargo limit. *"Fast lanes, both, not the only lanes."* A run never waits
  for a guest.
- **The door:** `scripts/run_tests.sh`. Every agent runs tests through it.
- **One holder per guest.** Guests are disposable: copy results back, keep nothing there; no LAN access and no lab credentials on a
  guest; never print a token, a URL or a Semaphore task object. Reset is by webhook only
  (`docs/runbooks/terminus-kvm-host.md` in the lab repo); `204` always comes back; an `X-Semaphore-Task-Id` header means it
  started. No reset during a `Deploy terminus KVM host` run.

## 3. Normative requirements

1. **Test first.** For each code change, a failing test, confirmed to fail for the intended reason, then the smallest change. A
   data-only change is proved by the gates of `acceptance-and-verification.md §3` and by the reach test (B6).
2. **No stubs.** The four-check audit (`docs/governance/no-stub-mvp-doctrine.md`, section "Per-cycle audit") runs on every
   code-bearing card's diff, and its output is in the receipt.
3. **One writer per tree.** Each card works in its own worktree (`.worktrees/stc48-<card>`, branch `stc48/<card>`) cut from
   `origin/tranche-48`. `git status --porcelain` before the first write; if it lists a file the agent did not change, stop.
   Never `git stash`.
4. **Write scope.** An E1 card writes only: its book's per-book files (`technical-design.md §2`), the shared files that §2 names
   for a book, its own receipt and `progress.md`. E3.1 writes only `artifacts/epic_3/`. E4.1 and E4.2 write only the files their
   criteria name. An E6 card writes only the files of `decisions.md` D-20, its receipt and `progress.md`; E6.1 writes only its
   receipt and `progress.md`. A needed write outside that is a `needs-todd` question.
5. **Every figure carries its command and its denominator** in the same construct. A figure written before the work that
   derives it has returned is marked "estimated" in the sentence (the per-book record counts in this package are estimates).
6. **Counts by two implementations.** Any number that moves a baseline is derived twice, once with `awk`, once with another tool;
   `grep -o` is not trusted on large files.
7. **Verify at the widest build scope**, `scripts/verify.sh` full, never `cargo build --lib`; the desktop crate
   (`apps/desktop/src-tauri`) is a separate workspace and a root sweep does not touch it.
8. **Names.** New tests and files are named by what they do. No `STC-48`, `tranche`, or package name in a test file name or in
   shipped code (`docs/governance`: code must not reference packages).
9. **Test inventory.** A new test file is a row of `docs/testing/test-inventory.tsv`; then `python3 scripts/test_inventory.py render`
   and `check`.
10. **Retro events** at the moment they happen: `scripts/retro.py correction --subject … --claimed … --actual … --verified-by …`;
    `incident`, `deferral`, `rework` as they occur. `RETRO_ACTOR` set per agent.

## 4. Out of scope

`scope-draft.md §3` and `§6`.

## 5. Requirements for E6 only

1. **No publisher file in the repo** (`decisions.md` D-17): not the PDF, its art, its font or its field names; tests included.
   Audit 6 of `workflow-instruction.md §6` is the check.
2. **"Pack A"** is the only name for the pack in code, tests, docs, commit messages, receipts and YouTrack.
3. **The checker is a trust boundary.** A rule of E6.3 is never dropped, weakened or turned into a warning to get a card green.
4. **A 1.0 pack stays valid.** Any change that makes an existing pack fail is a major version and is not E6's to make.
5. **No screen file** (`apps/desktop/src/`) changes (`decisions.md` D-20).
