---
canonical: true
owner: operator
bundle_id: STC-44
slug: test-and-package-hygiene
canonical_branch: tranche-44
board: codex-tranche-44
target_version: 0.44.0
artifact_type: scope-draft
date: 2026-11-30
status: planning — scope accepted by the operator 2026-11-30 ("i approve"; delete approval = option A). The author's remaining defaults are marked DEFAULT in §5 and listed in decisions.md §12.
---

# STC-44 Scope Draft — Test and Package Hygiene

## 1. The request (operator, 2026-11-29 to 2026-11-30; `./intake.md`)

STC-44 is **test work only** (operator, 2026-11-30). The objective is the intake: point the operator-sample
tests at the new folder (item 2); build a test inventory, name tests for their function, prune, and make the
release check faster (item 3); stop code from naming or reading packages, and move every package to `docs/stc/`
(item 4).

In this planning session the operator added four things:

- *"It's already fairly broad, so don't add anything extra related to new features or defects that have already
  been discussed."*
- *"The one increase in scope I'm interested in is finding ways to streamline our testing and release process
  while we are working on the scope that has already been defined."*
- On the test files: *"some of them might be obsolete. We need to do more than just rename them, we need to
  evaluate their utility as well."*
- On how it runs: *"Claude runs local."* On test VMs: *"let's defer the conversation about vms and focus on the
  software updates this time around."*

## 2. Measured baseline (2026-11-30, `origin/develop` `e301d33e69`)

Every count is re-run by Epic 0 before launch; this table is the planning figure, not the launch figure.

| Figure | Value | Command |
|---|---|---|
| Test files in `tests/` folders | 689 | `git ls-files \| awk '/(^\|\/)tests?\// && /\.(rs\|py\|ts\|tsx\|mjs)$/' \| awk 'END{print NR}'` |
| Of those, named for an SD | 309 of 689 | the same list, then `awk -F/ 'tolower($NF) ~ /(^\|[_-])sd[0-9]+/' \| awk 'END{print NR}'` |
| SD-named source files **outside** `tests/` folders | 11 | `git ls-files \| awk '!/(^\|\/)tests?\// && /\.(rs\|py\|ts\|tsx\|mjs)$/' \| awk -F/ 'tolower($NF) ~ /(^\|[_-])sd[0-9]+/' \| awk 'END{print NR}'` |
| Rust files outside `tests/` folders that hold `#[test]` | 422 | `git grep -l -E '#\[test\]' -- '*.rs' \| awk '!/(^\|\/)tests?\//' \| awk 'END{print NR}'` |
| Root-crate test files, each built as its own program | 292 | `ls tests/*.rs \| awk 'END{print NR}'` |
| Files that read `sample_pcg` (docs excluded) | 6 | `git grep -l sample_pcg -- ':!*.md' \| awk 'END{print NR}'` |
| Package folders under `docs/release/S[D]-*` | 34 | `ls -d docs/release/S[D]-* \| awk 'END{print NR}'` |
| Build parallelism | 6 of 24 CPUs | `awk '/^jobs/' .cargo/config.toml`; `nproc` |
| Local release check, root then desktop | 8,423 s + 6,808 s | SD-43 `artifacts/epic_7/E7.2_cycle_receipt.md` |
| The same two suites on GitHub's hosted runner | 2,290 s + 1,662 s | `gh api repos/{owner}/{repo}/actions/runs/46324317256/jobs` (PR test on `tranche-43`), step durations |

**The finding that shapes this package.** The local run is 3.7 times slower than GitHub's runner on the root
suite (8,423 / 2,290) and 4.1 times slower on the desktop suite (6,808 / 1,662), on a VM with 24 CPUs. **The
cause is not known.** Two candidates, neither measured: (a) each local sweep compiles from an empty build folder
while GitHub restores a cache; (b) GitHub skips tests that need the operator samples or the full corpus, so it is
fast because it checks less. The two runs also used different commands. Epic 0 finds the cause before Epic 1
changes anything.

Items 3 and 4 measured figures (`docs/release/` in 281 code files; `SD-<n>` in 1,764 source files; `sd<n>_` names
in 1,020 files) are in `./intake.md` item 4 with their commands. They were measured on `9c51a0fbb3` and are not
re-measured here.

## 3. Epics

| Epic | Job | From |
|---|---|---|
| **E0. Measure, and build the guards first** | (1) Timing baseline: build, link and run time, split, for root and desktop, local and CI; the cause of the local/CI gap; the list of tests CI skips. (2) The test census: every test file and every in-`src` test module, by script. (3) The package-name guard, counting only (item 4a). (4) Size E3 and E4 from these counts and write the run plan with dates (§6) | item 3 acceptance; item 4a; retro input 2 |
| **E1. A faster test and release process (software only)** | Shared compile cache (`sccache`); a faster linker (`mold`); a `cargo-nextest` trial, with doc tests kept; the PR check split into two jobs that run at the same time; a docs-only change skips the full sweep; a failure re-runs only the failed tests; long suites run as resumable shards; one permanent verify build folder so the release check does not start cold; the "Verify promotion evidence" check fixed or removed. Each change is kept only if E0's instrument shows it is faster | item 3d; the operator's scope increase; retro inputs 6 and 7 |
| **E2. Operator samples** | The 5 tests and 1 script read `$HOME/workspace/outbox/codex/samples/` through one shared helper; `$CODEX_SD42_PCG` becomes `$CODEX_OPERATOR_PCG` | item 2 |
| **E3. Evaluate, inventory, rename, merge and prune the tests** | (1) **Evaluate every test** and give it one verdict: KEEP, MERGE (into another test that checks the same thing), SLOW (move to a named opt-in tier), or DELETE (its job is done: one-off parity, migration, census or repro). Each verdict carries its evidence. (2) The operator approves the DELETE list once (gate E3.G, DEFAULT D-2). (3) Rename by function, by script. (4) Group the 292 root test programs into a few programs. (5) The inventory, one row per test file and per in-`src` test module, with purpose, verdict and run cost; `scripts/verify.sh` fails on a test that is not in it. (6) Census tests exit non-zero while any row prints | item 3a, 3b, 3c; the operator's "evaluate their utility" |
| **E4. Code does not name or read packages** | (1) Turn the guard into a ratchet: the count may only go down. (2) Rename and decouple what it finds; comments stay. (3) Move the 34 `SD-*` folders to `docs/stc/stc-NN-<description>/` with `git mv`; fix links; run the docs link check. (4) Remove the repo-local `stc-authoring` skill or make it defer to the global chassis and overlay | item 4 |
| **E5. Closure** | Final acceptance; the before/after timing table; retrospective; architecture docs; graphify last; PR `tranche-44` → `develop`, merged by the lead when green | chassis |
| **C (chores)** | C0: launch. C2: version `0.44.0` and the release pointer. C1: correct the SD-43 retrospective: run count (20, not 21), the board count, the dead `ls docs/stc/stc-44-*/` command, a note in §3 item 1 that points to the operator's later ruling, the missing "code must not name packages" ruling; emit resolution events for deferrals that are closed | review of 2026-11-30 |

Order: E0 → E1 → E3 → E4 → E5. E2 and C1 run beside E1. E1 comes before E3 and E4 so that the two large changes
verify on the faster suite.

## 4. Definition of Done

STC-44 is done when every row holds on `tranche-44` and every card is `complete`. Each row's exact command is
written in `acceptance-and-verification.md`.

| # | Row | Proof |
|---|---|---|
| 1 | The cause of the local/CI time gap is named, with the measurement that shows it | E0 receipt |
| 2 | Default suite wall time, root and desktop, is measured before and after with the same command on the same machine. **Target: set by E0 once the cause is known (DEFAULT D-3); a target written before the baseline would be a guess** | E0 and E1 timing files |
| 3 | A PR that changes only docs does not run the full sweep; the PR check runs root and desktop as separate jobs | a real PR's check list |
| 4 | A failed release check can re-run only its failed tests; no suite runs as one process longer than the shard limit E1 sets | E1 receipt |
| 5 | "Verify promotion evidence" is green on a real promotion PR, or it is removed | `gh pr checks` |
| 6 | With the samples present, each of the 5 operator-sample tests runs with no `SKIPPED` line and passes; `git grep -n sample_pcg -- ':!*.md'` prints nothing; `git grep -n CODEX_SD42_PCG -- ':!*.md'` prints nothing | E2 receipt |
| 7 | **Every** test file and in-`src` test module has a verdict with evidence; the count of verdicts equals the census count | E3 receipt |
| 8 | Every DELETE verdict the operator approved is deleted; every SLOW test is out of the default run and in the named tier; every MERGE is done | E3 receipt |
| 9 | The inventory check exits 0 and `scripts/verify.sh` runs it; a new test file that is not in the inventory makes it exit non-zero (shown by a test of the check) | `scripts/verify.sh --only <stage>` |
| 10 | 0 test or source files match the SD-name pattern, in `tests/` folders and outside them | the two awk commands in §2, both print 0 |
| 11 | The package-name guard exits 0 with a count of 0, in `scripts/verify.sh` and in CI. Comments and `*.md` are not counted | guard output |
| 12 | `ls docs/release \| awk '/^SD-/' \| awk 'END{print NR}'` prints 0; the docs link check passes; new packages are created under `docs/stc/` by the rule source | commands in the row |
| 13 | Full root and desktop suites green at the final commit, at the widest build scope | E5 receipt |
| 14 | The SD-43 retrospective corrections in C1 are made; `scripts/retro.py summary` no longer lists a deferral that is closed | C1 receipt |

## 5. Decisions and defaults that need the operator's eye

Ruled by the operator (2026-11-30): local run; VMs deferred; software speed-ups in; evaluate test utility; no new
features or already-discussed defects.

| ID | Question | DEFAULT (used unless the operator says otherwise) |
|---|---|---|
| D-1 | Item 4 forbids tools that read a package path, but the release tools must find the release notes | One exception: `current-release.json` is the single pointer to the current package's notes. Release tools read the pointer and nothing else. The guard allows that one file and no other. **Operator, 2026-11-30:** the pointer ends at `docs/stc/current-release.json`; E4 moves it there from `docs/release/` |
| D-2 | Who approves deleting a test | **Settled (operator, 2026-11-30: "1: a. i approve"):** the operator approves the DELETE list once, as one gate (E3.G), with the evidence for each row. KEEP, MERGE and SLOW need no approval |
| D-3 | The wall-time target for row 2 | Set at the end of E0, with a number and a date, and accepted by the operator before E1 starts |
| D-4 | `docs/release/` folders that are not `SD-*` | They stay. Only `SD-*` folders move |
| D-5 | `tranche-<n>` in branch names and in `.github/workflows` file names | The guard counts it in code, tests and names. A git branch name is not a file and is not counted. `tranche-3-ci.yml` is renamed by function |
| D-6 | The retrospective's five process changes | See `forward-scope-register.md §3` |

## 6. The 7-day run line

A run past about 7 days is "dirty" (operator, 2026-11-30). The operator's quota window is about 10 days from
2026-11-30. This package therefore plans **two back-to-back runs** unless E0's counts show one run fits:

- **Run A:** E0, E1, E2, C1, E3 (the test work).
- **Run B:** E4, E5 (package names and the folder move). Run B starts from a clean session.

E0 writes the projected length of each run from measured per-unit cost. If a projection passes 7 days, the lead
stops and re-plans with the operator before dispatch. If a ruling during a run multiplies a population, the same
rule applies.

How the work is kept fast: scripts make the mechanical changes (renames, moves, link fixes) and one agent checks
the result; agents are used for judgment (the test verdicts); verification runs once per wave, not once per card;
at most 3 cargo lanes run at one time on this host.

## 7. Non-goals

- New features, and defects already discussed (STC-45 holds SD-43's forwarded cards and feedback round).
- Test VMs, the operator's desktop, and host changes on Proxmox (`forward-scope-register.md §4`, DEF-1 to DEF-3).
- Cloud sessions and agent teams.
- Changing what any kept test checks. A renamed or merged test checks the same thing as before.
- Rewriting comments or docs that name a package. They are allowed (operator, 2026-11-30).
