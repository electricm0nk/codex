---
title: STC-50 — technical requirements
artifact_type: technical-requirements
bundle_id: STC-50
date: 2026-12-22
---

# STC-50 — technical requirements

## Prerequisites (checked by the preflight, `workflow-instruction.md §2`)

- `tranche-50` pushed; tree `.worktrees/stc50-package` clean.
- PCGen at the pin: `bash scripts/fetch-pcgen-oracle.sh` exits 0 (`scripts/pcgen-oracle-pin.env`).
- Disk: 24 G free per full build (`df -h $HOME`); cargo at most 3 lanes, one `CARGO_TARGET_DIR` per tree.
- Host: `nproc` and `free -g` read at go (intake: 24 cores, 122 GiB; may shrink, R-5).
- Test lanes: local, and GitHub for the wide check. The two test machines belong to the test broker (no direct ssh;
  client `lab_lease.py`, repo `electricm0nk/trantor.test-broker`, token `~/.config/codex/test-broker.token`, user
  `tester`, image `codex`). The door (`scripts/run_tests.sh`) cannot lease: todo T-1.
- YouTrack board `Codex STC-50` (`youtrack.md`).

## Requirements

- R1. A lane writes only the D-5 paths; its scope check proves it.
- R2. One shape, one code path for every book (D-6); no pack branch.
- R3. Track B is test first: a failing test before each code change, the door for every run, the picker's output in
  the receipt; every new test file is a row of `docs/testing/test-inventory.tsv`.
- R4. No long local run (AGENTS.md rule 10): no full suite, slow tier, `--quick` or `--release` locally.
- R5. Every figure in a receipt carries its command.
- R6. Code that ships does what it says (`docs/governance/no-stub-mvp-doctrine.md` four-check audit, per track B card).

## Out of scope

`forward-scope-register.md` "Excluded".
