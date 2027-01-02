---
title: STC-52 — technical requirements
artifact_type: technical-requirements
bundle_id: STC-52
date: 2027-01-01
---

# STC-52 — technical requirements

## Prerequisites

Each is checked at go by the command beside it. A failed check stops the run. "Checked at package build" means the
command was run on `tranche-52` at `88bceb19d6d` (`git rev-parse --short HEAD`) on 2027-01-02 UTC.

| Prerequisite | Check | At package build |
|---|---|---|
| `tranche-52` pushed, the tree clean | `git fetch origin && git status -sb` shows no ahead or behind; `git status --porcelain` is empty | clean |
| No other package branch is open | `git branch -r --list 'origin/tranche-*'` lists only `origin/tranche-52` | holds |
| PCGen at the pin (E2.1, E3.1, E3.2, E4.3) | `bash scripts/fetch-pcgen-oracle.sh --check` exits 0. The pin is in `scripts/pcgen-oracle-pin.env`; data through `$PCGEN_CORPUS_ROOT`, repo through `$PCGEN_REPO_DIR` | exits 0 |
| The druid sample is in the outbox (E2.3, E2.4) | `ls -t "$HOME"/workspace/outbox/codex/samples/*.pcg \| head -1` names a file, and `grep -a -c '^SPELLNAME:' <that file>` prints 3 | holds |
| The door | `scripts/run_tests.sh --usage` runs; `grep -n 'MAX_CARGO=' scripts/run_tests.sh` shows the limit of 3 | the limit is 3 |
| The picker | `python3 scripts/affected_tests.py --help` runs | runs |
| The name guard | `git diff -U0 origin/tranche-52... \| python3 scripts/name_term_guard.py --scan-stdin` exits 0 on an empty diff | not run on an empty diff; run on the package diff |
| Screen tests can run here (E4.1, E7.1, the hand checks of E2.3 and E2.4) | `command -v Xvfb xdotool node` prints three paths; `Xvfb -help 2>&1 \| grep displayfd` prints a line | three paths; the second command was run by the scout, not again |
| Disk for builds: about 24 G free per full build (`AGENTS.md`, "Concurrency and Measurement") | `df -h $HOME` | 657 G free |
| The third sample of the language count is on this host (E6.1) | the command in `artifacts/cycle_0/scout-language-count-and-run-record.md`, part A1, finds one checkout | the scout's; not run again |
| `gh` can read and write pull requests (E4.3, E5.4, E7.3) | `gh auth status` | not checked |
| The YouTrack board `Codex STC-52` holds the Epic and every card | `youtrack.md`, the read-back | not made at this step |

### Test lanes

- **Fast lanes, tried first:** the test guests `test-01` and `test-02`. Since 2026-12-20 the test broker owns both,
  and the door's own guest list is empty on this host
  (`awk -F= '/^RUN_TESTS_GUESTS/{print ($2=="\"\"")?"empty":"set"}' ~/.config/codex/test-guests.env` prints `empty`;
  checked 2027-01-02). So the door runs on the host, and a guest is reached only through the broker's wrapper:
  `LEASE_WAIT=60 ~/.local/bin/stc50-lease <the cargo command>` (`LEASE_TARGET=desktop` for the desktop crate). Only a
  cargo run that reads no operator sample goes there: a leased machine gets the HEAD commit only and holds no
  samples. A run never waits for a guest: exit 75 (no machine, nothing ran) or exit 255 (the connection dropped,
  CODEX-473) means the same command runs at once through the door on the host. The 60 seconds are the lead's pick
  (the wrapper's own default is 600). The state of the guests was not checked at package build.
- **The host is always a valid lane**, under the limit of 3 cargo runs at one time
  (`grep -n 'MAX_CARGO=' scripts/run_tests.sh`). The door counts every cargo start.
- **The door.** Every test run goes through `scripts/run_tests.sh -- <command>`. It refuses a wide run (the slow
  tier, the full `verify.sh` set, a `cargo test` of a whole workspace) with exit 77 unless the picker says FULL or
  `RUN_TESTS_WIDE_REASON` states a reason.
- **The front end installs first.** A new worktree has no `apps/desktop/node_modules`. Before its first npm
  command a card runs `(cd apps/desktop && (test -d node_modules || npm ci --silent))`. A front-end test that fails
  before that install is not a red test.
- **The picker.** Each card starts its test step with `python3 scripts/affected_tests.py --base origin/tranche-52`.
  It prints the tests for the changed files and runs nothing. It searches by name and can miss a test; the card adds
  the tests it knows read its change. Exit 3 names a file that most tests read: the PR check is that full run, and
  the receipt names the file.
- **A run that reads the druid sample runs on the host,** through the door: a leased machine has no samples, and
  such a test would pass there as skipped. So does every screen run and every run that is not cargo.
- **Screen runs are host runs.** No workflow runs the screen tests
  (`grep -n -E 'ui-smoke' .github/workflows/*.yml` prints nothing). Each agent sets its own `RUN_DESKTOP_AGENT`
  name. Until E4.1 is Done, two screen runs never run at one time on this host, and a cold run sets
  `RUN_DESKTOP_LAUNCH_TIMEOUT=3600`.
- **The wide check** is GitHub's: `.github/workflows/pr-tests.yml`, on the pull request into `develop`.
- **A guest is disposable.** Nothing is kept there. No lab credential goes on a guest. A card never resets a
  guest; the broker owns them. No token, URL or task object is printed.

## Normative requirements

The run rules (R-1 to R-12) are the operator's frame and the standing rules of `AGENTS.md`. They are written out in
`workflow-instruction.md` and in its dispatch prefix; `decisions.md` D-36 lists them.

- **R-1. One card, one agent, one tree, one build folder.** Each card is one dispatched agent with its own git
  worktree under the repo's `.worktrees/` folder, on branch `stc52/<key>`, cut from the newest
  `origin/tranche-52` (`<key>` is the card id in lower case with `-` for `.`; `workflow-instruction.md`, section 2.2). It has its own `CARGO_TARGET_DIR` under `$HOME/cargo-target/`, never under `/tmp`, and deletes
  it at the end. At most 3 cargo runs at one time on this host. The lead session never edits shipping code.
- **R-2. The model is set by name on every dispatch:** opus for code and review, sonnet for mechanical work, haiku
  for housekeeping. The tier per card is in `epic-breakdown.md`, section 1.
- **R-3. Test first.** A failing test first, failing for the right reason, then the smallest fix. The receipt shows
  red and green.
- **R-4. Tests by the picker, through the door.** As "Test lanes" says. No slow tier, no full set and no
  `verify.sh --release` in a card. The test guests are never a reason to wait.
- **R-5. Land by a merge.** A card lands on `tranche-52` by a merge: fetch, merge, push, up to 5 tries. Never a
  rebase, never a force push. Never a push to `develop`, `test` or `main`. Never `git stash`, `git add -A` or
  `git add .`; files are added by path.
- **R-6. A new test adds its inventory row.** The card adds its row to `docs/testing/test-inventory.tsv` and runs
  `python3 scripts/test_inventory.py render` and `python3 scripts/test_inventory.py check`. The file collides
  between cards and is shared by merge, not by turn. The card that adds the row merges it, at its own merge, after a fetch. On a conflict it takes the
  branch's file, adds its row again and renders again (`decisions.md` D-22). The rendered page is never edited by
  hand.
- **R-7. Retro events at the moment they happen,** with `scripts/retro.py`; `RETRO_ACTOR` is set per agent. A
  correction carries `--verified-by`.
- **R-8. The name guard on every diff:**
  `git diff -U0 origin/tranche-52... | python3 scripts/name_term_guard.py --scan-stdin`. No brand name of another
  publisher in new repo text; Pathfinder and Starfinder are allowed. The name of the druid sample never enters the
  repo: it is "the druid sample". No key or token is printed.
- **R-9. YouTrack.** Project `CODEX`. The dispatched agent moves its card `Open`, then `In Progress`, then `Done`.
  `Verified` is the operator's. A card is set to `Open` when it is made.
- **R-10. Closure is short.** The board, the docs, the sweep, the pull request `tranche-52 -> develop`, the build
  watch. No long local run of what the PR check runs (`AGENTS.md` rule 10). The one long local run is the screen
  run of E7.1 (`decisions.md` D-39).
- **R-11. `character_hub.rs` has one holder at a time.** The order and the functions each card owns are in
  `epic-breakdown.md`, section 3. The same holds for every file of that table. A card that finds it must edit a file
  it does not own stops and asks the lead for the turn.
- **R-12. No package number and no card id in a code name or a test name.** A test file is named by its role.
- **R-13. The PCGen checkout is never cited by a literal local path.** Use `$PCGEN_REPO_DIR` and
  `$PCGEN_CORPUS_ROOT`. A figure from the PCGen data names the pin.
- **R-14. Converted data is written by the program, never by hand** (`decisions.md` D-13). Each converter card
  proves its diff: every changed data file is of the kind the card names, or is listed in the receipt with its
  reason.
- **R-15. One fact, one reader.** "This class knows its whole list" is answered by `knows_whole_list` alone. No
  screen file and no print file holds a list of class names (`decisions.md` D-8). At the end of E2.2,
  `grep -rn WHOLE_LIST_CASTERS apps/desktop/src` prints nothing.
- **R-16. The derived spell list is never saved.** It is not written into `spells_selected`, in the save or in the
  load answer (`decisions.md` D-9).
- **R-17. Nothing is marked for the day in the app** (ruling 13). No picker for the day.
- **R-18. No stand-in name reaches a player.** No shown or printed spell name starts with `Codex-Named Unit`
  (`decisions.md` D-10).
- **R-19. No number in TypeScript.** A value the player reads comes from an engine row or a converted line. Screen
  code joins and words it. No second place computes the same number (`decisions.md` D-14).
- **R-20. One writer for the screen-test spec.** `apps/desktop/scripts/ui-smoke/spec.json` is written by E7.1 only
  (`decisions.md` D-21).
- **R-21. The owner map and the run-record checker spell no guarded word** (`decisions.md` D-27, D-34). No entry is
  added to the name guard's allow list.
- **R-22. The third sample stays private.** Counts and function words only enter this repo; no record name
  (`decisions.md` D-32).
- **R-23. Nothing is written outside the repo without the operator's yes.** The skills and templates under
  `~/.claude/skills` are changed only after the answer to question O-13. The repo settings on GitHub are the
  operator's.
- **R-24. No stubs in shipping code** (`docs/governance/no-stub-mvp-doctrine.md`). Each code card runs the four-check
  audit before `complete`.
- **R-25. Figures carry commands.** Every figure in a receipt or a doc carries the command that gives it, and says
  what it counts. A figure with no command is marked an estimate in the text. Every receipt says what its proof does
  not cover (`AGENTS.md` rules 7 and 9).
- **R-26. Three statuses.** A card ends `complete`, `partial` (every remaining item named by cause) or
  `blocked-escalated` (it needs a ruling of the operator). Needing more time is `partial`.
- **R-27. A blocker is cleared or raised, never deferred** (`docs/governance/blocker-closure-doctrine.md`). The one
  planned exception is ruling 12: at a failed checkpoint, and at the planning cut-off when E7.1 is complete, the
  lead moves the open planning cards as one block (`decisions.md` D-3). A tool card that has not started moves with
  them; that part is the lead's widening of the ruling (question O-15). A card of the first goal never moves that way.
- **R-28. After E5.2 merges, every pull request into `develop` carries a `Write-scope:` line** (`decisions.md`
  D-28). This package's own pull request carries `Write-scope: lead <reason>`.

## Out of scope

`forward-scope-register.md`, "Candidates" and "Excluded", and `scope-draft.md`, "Non-goals". In short: no new game
system is wired in; no private-deal book; the installer stays unsigned; no paid service; no screen code for pack
sameness levels 2 and 3 or the engine split; no picker for the day; CODEX-473 has no card; no graph refresh, by
default, and the operator may change it.

## Does not cover

- The test guests were not reached at package build. Whether they are free, and which tools they hold, is not
  known here.
- `gh auth status` and the YouTrack board were not checked at this step.
- The disk figure is free space on the host on 2027-01-02. It says nothing about 8 build folders at one time; a
  card checks `df -h $HOME` before a cold build.
