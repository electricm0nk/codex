---
title: STC-51 — technical requirements
artifact_type: technical-requirements
bundle_id: STC-51
date: 2026-12-27
---

# STC-51 — technical requirements

## Prerequisites

Each is checked at go by the command beside it. A failed check stops the run.

| Prerequisite | Check |
|---|---|
| `tranche-51` pushed, the tree clean | `git fetch origin && git status -sb` shows no ahead or behind; `git status --porcelain` is empty |
| PCGen at the pin | `bash scripts/fetch-pcgen-oracle.sh` exits 0 (pin in `scripts/pcgen-oracle-pin.env`; data through `$PCGEN_CORPUS_ROOT`, repo through `$PCGEN_REPO_DIR`) |
| PCGen can run a batch export (E0.2, E0.3) | `command -v java`; the pinned checkout's gradle wrapper is executable (`scripts/pcgen-run-character.sh` names what it needs) |
| The operator samples on this host (E0.1 to E1.4) | `ls $HOME/workspace/outbox/codex/samples/*.pcg \| awk 'END{print NR}'` prints 2 at package build |
| Disk for a build: 24 G free per full build | `df -h $HOME` |
| Cargo at most 3 at once; one `CARGO_TARGET_DIR` per tree, never under `/tmp` | `grep -n 'MAX_CARGO=' scripts/run_tests.sh` |
| Screen tests can run here (E0.4, E7.6, E7.7, E8.1) | `command -v Xvfb xdotool node` |
| The YouTrack board `Codex STC-51` holds the Epic and every card | `youtrack.md` (written by the next author) |

### Test lanes

- **The door.** Every test run goes through `scripts/run_tests.sh`. It tries the test guests in its config first and
  runs here when none is free. The guest list is empty today
  (`grep -n '^RUN_TESTS_GUESTS' ~/.config/codex/test-guests.env`): the test broker owns the two test machines, and
  the door cannot lease from it (`grep -c lab_lease scripts/run_tests.sh` prints 0; CODEX-345, out by answer 5). So
  the door runs every test on this host, under its cargo limit.
- **The broker, by hand.** STC-50 D-17 used the broker's client through a wrapper outside the repo
  (`ls ~/.local/bin/stc50-lease`). A leased machine gets only the HEAD commit and has no operator samples. A card may
  use it for a cargo run that reads no operator sample; every operator run stays here (`RUN_TESTS_GUESTS=`, D-13).
- **The picker.** Each card starts its test step with `python3 scripts/affected_tests.py --base tranche-51`. It prints
  the tests for the changed files and runs nothing. Exit 3 names a file that most tests read: the full set then runs
  once with `RUN_TESTS_WIDE_REASON` set, and the receipt names the file.
- **The wide check.** GitHub, `.github/workflows/pr-tests.yml`, on the pull request into `develop`.
- **The screen tests.** Local only: no workflow runs them
  (`grep -n -E 'ui-smoke' .github/workflows/*.yml` prints nothing). Card E8.1 runs the whole set once on the final
  code.

## Normative requirements

- **R-1. Test first.** Every code card writes or changes a failing test before the code, sees it fail for the stated
  reason, then makes it pass. The receipt shows red and green.
- **R-2. Totals.** The totals check reads every operator sample and fails on a difference that its open-work list
  does not hold (`technical-design.md` §1). A row marked `fixable` is open work and never passes.
- **R-3. No number in TypeScript.** A value the player reads comes from an engine explanation row. Screen code joins
  and words it; it does not compute it (STC-27 §29.1: a magnitude is not wired until it moves on the twin the player
  reads).
- **R-4. One code path for a pack row on Load Character.** A pack row and a core row are one list. A pack action never
  reaches a core command (`technical-design.md` §4, the delete hazard).
- **R-5. Codex rules are named.** A rule that departs from a printed rule text is a numbered Codex rule in
  `decisions.md` with the operator ruling as its source (CR-1 in D-5).
- **R-6. The import stays true to the file** (D-6).
- **R-7. The samples stay out** (D-13). No sample, export, open-work list or character name enters the repo.
- **R-8. Names.** No package number or card id in code or test names (D-12). No third-party game brand other than
  Pathfinder, Starfinder and PCGen in new repo text; a pack is a "rule pack" ("Pack A" in tests).
- **R-9. Every new test file is a row** of `docs/testing/test-inventory.tsv`, in the same commit;
  `python3 scripts/test_inventory.py render && python3 scripts/test_inventory.py check`.
- **R-10. No stubs in shipping code** (`docs/governance/no-stub-mvp-doctrine.md`). Each code card runs its four-check
  audit before `complete`.
- **R-11. Figures carry commands.** Every figure in a receipt or doc carries the command that gives it, and its
  denominator. A cause not proven is written as a guess.
- **R-12. Proof size matches change size** (AGENTS.md rule 10). No local full suite, slow tier or `verify.sh --release`.
  The one long local run is the screen tests, once (E8.1).
- **R-13. Retro events as they happen**, with `RETRO_ACTOR` set per agent (`python3 scripts/retro.py help`).

## Out of scope

`forward-scope-register.md` "Candidates" and "Excluded", and `scope-draft.md` "Non-goals".
