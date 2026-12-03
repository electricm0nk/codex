---
canonical: true
owner: operator
bundle_id: STC-44
slug: test-and-package-hygiene
canonical_branch: tranche-44
target_version: 0.44.0
artifact_type: decisions
date: 2026-11-30
status: planning — every operator ruling is quoted; the author's defaults are marked DEFAULT and listed in §12
---

# STC-44 Decisions

Each section says who decided: **OPERATOR** (quoted, dated), **STANDING** (a rule already in force), or
**DEFAULT** (the author's choice, used unless the operator overrules it; §12 lists every one).

## §1 — Package location, branch, board, version (STANDING; DEFAULT on the board)

- Folder: `docs/stc/stc-44-test-and-package-hygiene/` (chassis naming; `intake.md` "Folder").
- Branch: `tranche-44`, cut from `origin/develop` `e301d33e69`.
- Board: the local file `./kanban.md`. DEFAULT: no Hermes board (SD-43 precedent: "The Hermes board is retired").
- Version: `0.44.0` in the repo; the publish stamps `0.44.<run>` (minor follows the package number, SD-43 item 23).

## §2 — Scope (OPERATOR, 2026-11-30)

- *"SD-44 should be test work only. The other cards that we had kicked to SD-44 should be moved to SD-45."*
- *"It's already fairly broad, so don't add anything extra related to new features or defects that have already
  been discussed."*
- *"The one increase in scope I'm interested in is finding ways to streamline our testing and release process
  while we are working on the scope that has already been defined."*

## §3 — Run model (OPERATOR, 2026-11-30)

*"Claude runs local."* One `Workflow` script, invoked from a live session on this VM. No cloud sessions. No agent
team.

## §4 — Test VMs, the operator's desktop, host changes (OPERATOR, 2026-11-30: deferred)

*"let's defer the conversation about vms and focus on the software updates this time around."* And: *"my personal
desktop is probably significantly faster than the proxmox host. I would want to make sure that we sandbox
whatever we do there if we went that direction."* Recorded as planned deferrals DEF-1 to DEF-3
(`forward-scope-register.md §4`). No card in STC-44 changes the Proxmox host, creates a VM, or touches the
desktop. `jobs = 6` in `.cargo/config.toml` does not change.

## §5 — Measure before changing (DEFAULT; `AGENTS.md` rules 7 and 9)

No speed change lands before E0.1's baseline. Each E1 change is kept only if E0.1's instrument shows the suite is
faster with it; a change that is not faster is reverted and the receipt says so. The cause of the local/CI gap
(`scope-draft.md §2`) is found before E1 starts.

## §6 — Every test gets a verdict (OPERATOR, 2026-11-30; STANDING memory 2026-11-29)

*"some of them might be obsolete. We need to do more than just rename them, we need to evaluate their utility as
well."* Standing rule: a test is named for its role; a test with no job is deleted.

Verdicts, one per test unit (`content-unit-inventory.md §1` defines the unit):

| Verdict | Meaning | Evidence the row must carry |
|---|---|---|
| KEEP | It checks a behaviour the product must keep | The behaviour, in one sentence, by function |
| MERGE | It checks the same thing as another kept test | The other test's path and name, and the assertion they share |
| SLOW | KEEP, but too slow for the default run | Its measured run time and the command |
| DELETE | Its job is done or it cannot fail | One of: (a) a one-off parity, migration, census or repro whose result is recorded elsewhere — name where; (b) it always prints `SKIPPED` and the input cannot return; (c) it cannot fail — shown by reasoning on the assertion or by a mutation; (d) what it checks no longer exists |

A verdict never changes what a kept test checks.

## §7 — Who approves a delete (OPERATOR, 2026-11-30)

Asked: the operator approves the DELETE list once, or the lead deletes without approval. Answer: *"1: a. i
approve."* Gate **E3.G**: the lead presents `artifacts/epic_3/delete-list.md`; the operator replies; only approved
rows are deleted. KEEP, MERGE and SLOW need no approval.

## §8 — The release-notes pointer is the one exception to "tools do not read a package" (DEFAULT D-1; OPERATOR on where the pointer lives, 2026-11-30)

Item 4 forbids scripts and workflows that read a file under `docs/release/` or `docs/stc/`. The release tools must
find the current release notes. DEFAULT: `docs/release/current-release.json` is the single pointer; it holds the
notes path as data. Release tools read the pointer and the one file it names. The guard allows that one pointer
file and no other package path.

OPERATOR, 2026-11-30: *"i believe the ultimate goal is to have the current-release.json file landing in the
docs/stc folder though instead of release. I understand though that this is the last epic in the list."* So the
pointer **ends at `docs/stc/current-release.json`**. Until E4.4 it stays at `docs/release/current-release.json`
(C2 updates it there). E4.4 moves it with `git mv` in the same commit as the tools and workflows that read it.
After E4.4 the guard's one allowed file is `docs/stc/current-release.json`.

## §9 — What the guard counts (OPERATOR, 2026-11-30, `intake.md` item 4; DEFAULT on the edges)

OPERATOR: *"I do NOT want tests, function names, or anything beyond comments and documentation to use this."*

- Counted: a package name (`SD-<n>`, `sd<n>_`, `sd<n>-`, `stc-<n>`, `tranche-<n>`, `tranche<n>`) or a package path
  (`docs/release/`, `docs/stc/`) in a file name, folder name, test name, function, type or module name, string
  literal, fixture, data file, script or workflow.
- Not counted: comments; `*.md`; everything under `docs/`; `docs/release/current-release.json` (§8).
- DEFAULT (D-5): a git branch name is not a file and is not counted. A workflow that names the branch pattern
  `tranche-*` to trigger on it is counted and is rewritten to a pattern that holds no number. `tranche-3-ci.yml` is
  renamed by function.
- DEFAULT: retro event files (`docs/retro/events/*.jsonl`) are under `docs/` and are not counted; `RETRO_ACTOR`
  values in this package's dispatch prefix are run-time values, not code.

## §10 — Which folders move (DEFAULT D-4)

Only `docs/release/S[D]-*` moves (34 folders, `ls -d docs/release/S[D]-* | awk 'END{print NR}'`). The new name is
`docs/stc/stc-<NN>-<the old slug>`. Two folders carry number 43 (`SD-43-intake`,
`SD-43-market-inventory-and-abilities`); both move under their own slug. `GE-*`, `tranche-17-ui`, `v0.6`, `v0.7`,
`v0.8`, `template`, `README.md`, `corpus-work-channels.md` and `update-signing-key-runbook.md` stay in `docs/release/`.
`current-release.json` moves to `docs/stc/` (§8, operator).

## §11 — The 7-day line and the two runs (OPERATOR, 2026-11-30; DEFAULT on the split)

OPERATOR: *"I generally draw the line at a 7 day run."* DEFAULT: Run A = C, E0, E1, E2, E3; Run B = E4, E5, from
a clean session. E0.4 projects each run's length from measured per-unit cost. A projection past 7 days stops
dispatch and goes to the operator (gate E0.G). A ruling during a run that multiplies a population triggers the
same stop.

## §12 — Defaults, each with what settles it

| ID | Default | The alternative not taken | Settled by |
|---|---|---|---|
| D-1 | §8: one pointer file is the exception | Move release notes out of the package folders | the operator, any time before E4.1. **Where the pointer lives is settled** (operator, 2026-11-30): `docs/stc/current-release.json`, moved by E4.4 |
| D-2 | §7: operator approves the DELETE list | — | **settled** (operator, 2026-11-30) |
| D-3 | The wall-time target is set at E0.4 and accepted at E0.G | A target written now, before the baseline | the operator at E0.G |
| D-4 | §10: only `SD-*` folders move | Move every folder in `docs/release/` | the operator, before E4.4 |
| D-5 | §9: branch names are not counted | Rename the branch scheme | the operator, before E4.1 |
| D-6 | The SD-43 retrospective's process changes: shards, census exit code, the re-plan rule and the `FILES YOU OWN` script are in; the release-build look is not applicable (no screen card) | Leave all five to a later package | the operator, before launch |
| D-7 | A docs link checker is **built** in E4.4: the intake asks to "run the docs link check", and no such check exists (`git grep -l -i 'link.check\|linkcheck\|check_links\|check-links' -- scripts tools .github` prints nothing) | Fix links without a checker | the operator, before E4.4 |
| D-8 | The persistent verify build folder (E1.3) is the one named exception to `AGENTS.md` "delete your `CARGO_TARGET_DIR` when you finish"; E1.3 writes the exception into `AGENTS.md` | Keep cold builds | the operator, before E1.3 |
| D-9 | Graphify runs last at closure, never with `--force` (standing memory) | Skip it, as SD-43 did by ruling | the operator, before E5.3 |

## §13 — Standing rules that bind every card

`AGENTS.md` (all of it); TDD with the failing line quoted; one writer per tree; at most 3 cargo processes on the
box; never `git stash`; every figure with its command and denominator; the PCGen oracle only through
`scripts/fetch-pcgen-oracle.sh`; the lead merges `tranche-44 → develop` when green and the operator gates `test`
and `main`.

## §14 — Corrections to the intake from repo evidence (2026-11-30, tree `e301d33e69`)

| Intake said | Repo shows | Command | Effect |
|---|---|---|---|
| 5 tests read `sample_pcg` | 6 files: 5 tests and `scripts/oracle_harness/pcg_import_parity/run.sh` | `git grep -l sample_pcg -- ':!*.md'` | E2.1 owns all 6; intake corrected |
| keep `$CODEX_SD42_PCG` | the name breaks item 4 | `git grep -l CODEX_SD42_PCG -- ':!*.md'` | renamed `$CODEX_OPERATOR_PCG`; intake corrected |
| acceptance: `git grep -n sample_pcg` prints nothing | the intake itself holds the word | `git grep -l sample_pcg` | the check excludes `*.md`; intake corrected |
| 35 package folders | 34 | `ls -d docs/release/S[D]-* \| awk 'END{print NR}'` | intake corrected |
| 689 test files is the test population | It is only files under `tests/` folders. 1,041 Rust files hold a test attribute (619 in `tests/` folders, 422 outside); 232 frontend `*.test.*` files are all outside `tests/` folders | `content-unit-inventory.md §1` | the test unit is redefined; E0.2 measures it |
| "run the docs link check" | no docs link check exists | D-7's command | E4.4 builds one |
| retro input 7 → "item 3d" | item 3d does not name the promotion check | `intake.md` item 3 | E1.7 owns it |

## §15 — Clean-up before speed work (OPERATOR, 2026-12-01, at E0.G)

*"i accept the plan with one caviet. i think the cleanup work should come first. there is not point optimizing
tests that we will end up retiring."*

Order of Run A from this ruling: E3.1 → E3.2 → E3.G → E3.3 → … → E3.MC, then E1.1 → … → E1.5 → E1.MC.
E1.MC now closes Run A and writes the Run A report (was E3.MC). E4.1 waits for both MCs.

**Lead's reading (DEFAULT D-10, the operator may overrule):** E1.9 and E1.10 stay before E3.3. They change one
build setting and one build script; they change no test. They run after E3.1, while E3.2 and the E3.G wait hold
no cargo slot, so they do not delay the clean-up. With them every clean-up sweep costs 1.54 h, not 4.69 h
(`artifacts/epic_0/run-plan.md §2`). The `ci` lane (E1.6 – E1.8) changes the PR check, not tests, and runs beside.

## §16 — Archive, do not delete (OPERATOR, 2026-12-01)

*"instead of deleting, i would prefer to archive them. let's keep an inventory of our archived tests that we can
refer back to. We can go back after the dust settles and prune the archive at some point in the future. By
archive, i mean - create a new archived-tests folder and just move them over there where they can be ignored."*

This replaces the delete in §6 and §7. The verdict name `DELETE` stays in `verdicts.tsv` and `delete-list.md`
(they are already being written); its action is now **archive**:

- E3.3 moves each approved row to `archived-tests/<original path>` at the repo root with `git mv`. A test that
  lives inside a source file (a `#[cfg(test)]` block) is cut out and saved as a file at the same mirrored path.
- `archived-tests/INVENTORY.tsv`, one row per archived unit: original path, archive path, what it checked, why it
  was archived, what still covers the behaviour (or "nothing"), date, the commit that moved it.
- Ignored means: no build, no test runner (cargo, the frontend runner, Python discovery), no census, and no
  package-name guard reads `archived-tests/`. Archived files keep their old names and text.
- Pruning the archive is planned deferral DEF-4: not in STC-44; the operator opens it later.

**Lead's reading (DEFAULT D-11):** gate E3.G stays. The operator still sees the list once before the tests leave
the default run. MERGE and SLOW do not change.

## §17 — SLOW moves single tests, and CI still runs them (DEFAULT D-12, lead, 2026-12-01)

E3.1 gave SLOW to 91 units (`awk -F'\t' '$3=="SLOW"' artifacts/epic_3/verdicts.tsv | awk 'END{print NR}'`). Twelve
are whole source files with tests inside, among them `apps/desktop/src-tauri/src/print/blocks/print_pf_blocks.rs`,
`src/rules_core/ability_budget.rs`, `print_golden.rs` and `print_smoke.rs`. Moving a whole unit would take the
printed sheet's and the ability budget's checks out of the default run. So:

1. E3.3 moves **single test functions**, not units: only a test whose measured time in E0.1's per-test timings
   (`artifacts/epic_0/E0.1/local-*-cold.tsv.gz`, column 4) is 60 s or more. Every other test of the unit stays.
2. The `slow` tier is skipped only in the **local default run**. The PR check and the release check
   (`scripts/verify.sh` full) run it. No test stops running before a merge.
3. The receipt lists each moved test with its seconds, and the count of tests that stay per unit.

The operator may overrule this.

## §18 — The test guest is used from Run B on, for green-or-red sweeps only (OPERATOR, 2026-12-01)

The operator built a sandboxed test guest on his workstation (`test-01`: 4 vCPU, 16 GiB, 80 GB; no lab network;
reached by `ssh -p 2222 ubuntu@10.0.0.8` from this VM only; reset through Semaphore template
`reset-terminus-guest-test-01`; tools from a gold image). This lifts planned deferral DEF-2 in part.

Trial, one run, commit `c76ea9da33`, cold, 4 build jobs, 2026-12-01 23:50 – 2026-12-02 00:39 UTC: root 216.8 s
build + 1,470.9 s tests (8,890 ok / 70 ignored / 0 failed); desktop 346.6 s + 918.6 s (1,791 ok / 4 ignored /
0 failed); together 2,953 s against 6,484 s on this VM (E1.9 receipt). Peak memory 5,140 MB. Raw files:
`/home/ubuntu/cargo-target/stc44-guest-trial/` (`*.json`, `*.tsv`, `mem.log`, `time-*.txt`). Indicative only: the
guest gives way to the owner's own work.

Asked: (1) finish Run A here and use the guest from Run B on for sweeps that only check "all green", (2) keep it
out of this package, (3) change Run 4 now. Answer: *"1"*.

Rules that follow:
- Run A does not change. Every **timing** figure of this package (E0.1, E1.x, E1.MC, DoD row 2) is measured on
  this VM only.
- From Run B on, a sweep whose result is only green or red may run on the guest: reset, public clone of the
  pushed commit, root and desktop suites, results copied out, every `test result: FAILED` attributed by name.
- No secret, token or private data goes into the guest. The frontend tests were not run there in the trial.
- The lead adds the guest steps to the dispatch prefix before Run B starts; not before.

**Update 2026-12-02 (lead default D-13; the operator may overrule).** The lead runs the guest sweeps, not a dispatched agent: one after Run A (commit `5b7a75f9cd`: root, desktop and the `slow` tier), and one at E4.MC and at E5.1. Reason: after Run A a warm sweep on this VM takes 977.0 s (`artifacts/epic_1/timing-after.md`), so the guest is a clean-clone check, not a speed aid; and the reset reads a lab credential that no agent prompt should carry. The guest needs `ld.mold` (E1.2); the lead's driver script installs it from the public release, sha256 checked. The scripts are outside the repo (`/home/ubuntu/stc44-guest/`), because they name lab hosts.

## §19 — No full timing runs for the remaining speed cards (OPERATOR, 2026-12-01)

*"why do we care about the timing runs? We've found a solution that works on what we've tested and could
extrapolate it would probably carry forward. It sounds like we are burning time and tokens for science that is
of no use to us in practical terms going forward."* Asked: (1) keep the cards, cut the measuring; (2) drop
sccache, mold and nextest; (3) keep the plan. Answer: *"1"*.

- E1.1, E1.2, E1.3 measure the build step only (`cargo test --locked --no-run`, before and after). No full suite
  run. They hold one cargo slot, not all three.
- E1.4 does one nextest run of each suite and compares with the newest full `cargo test` run on record.
- E1.MC does the one full run that proves green and gives the final figure.
- Why: the build is 1,270 s of a 6,484 s run on this VM (E1.9 receipt: 541.2 + 728.8 of 541.2 + 4,164.6 + 728.8
  + 1,049.8), so the three build cards can save minutes; measuring each with two full runs costs hours.

## §20 — E4.2 rulings: the update file's notes label, and checkers of closed packages (OPERATOR, 2026-12-02)

**R1.** *"checkers: archive the checkers of closed packages"*. The checkers and tests whose subject is a closed
package's documents (`scripts/denominator_gate.py` and its verify stages `denominator-gate` and `figure-provenance`,
`scripts/tests/test_denominator_gate.py`, `scripts/box_ledger.py` and its test) go to `archived-tests/` or, for a
script that is not a test, `archived-tests/scripts/`, each with an `INVENTORY.tsv` row (`§16`). The two version-bump
checklist tests read one checklist document outside the packages. No second exception to `§8`.

**R2.** *"change the rule on the release notes."* and *"let's update the logic so the reliance is gone. Then make a
note for requirements ingress that in version .46 we will retire the old label/path. I'll make sure our test
community all gets up to .45"*.

Facts (lead, read from the code): the app never opens `release_notes_path`; it fetches the notes from
`release_notes_url` and checks `release_notes_hash` (`apps/desktop/src/update/fetch.ts`, `fetchReleaseNotesBody`).
The field is a label. But each installed app validates the update file with the schema compiled into it
(`apps/desktop/src/update/parseUpdateManifest.ts`, `manifestAjv.compile`), and that schema requires the label with the
pattern `^docs/release/[^/]+/release-notes\.md$`.

So:
1. In 0.44.0 the schema makes `release_notes_path` optional and drops its pattern; the app's parser, types and
   tests follow. Nothing in the app, the release tools or the workflows depends on the label's value or on a file at
   that path. The tools find the notes through the pointer (`§8`) only.
2. The update files of 0.44 and 0.45 still carry the label in the old form, as a fixed legacy string that no tool
   reads back, so that installed apps (0.43 and older) accept them. The guard lists that one string as a named
   legacy wire value with its retirement version.
3. In 0.46 the release tool stops writing the label and the legacy string leaves the guard's list. This is `DEF-5`
   in `forward-scope-register.md` and `docs/stc/stc-46-intake.md`. The operator brings the test community to 0.45
   first.
4. The channel-index input `docs/stc/stc-16/tranche-2.5/manifest.yaml` (R2 b): the release tools read its path
   from the pointer file, not from a path in code (lead default D-14; the operator may overrule).

## §21 — E4.3 remainder: lead defaults D-15 to D-20 (LEAD, 2026-12-02; the operator may overrule each)

The operator's standing rules decide these: code, tests, names and data do not name a package; comments and docs
may (`intake.md` item 4); a wire value that installed apps check is kept through 0.45 and retired in 0.46 (`§20`).
Counts: `awk -F'\t' '{c[$NF]++} END{for(k in c) print c[k], k}' artifacts/epic_4/E4.3/remainder.tsv`.

- **D-15 (R8, 1707: prose in code strings 899, `data/` notes 301, fixture `provenance=` 261, ui-smoke 231, other
  fixture data 15).** Drop the package token and the card id from the sentence; keep the rest of the sentence. Drop
  a provenance value that only points at a package document; keep one that names a book, a source file or an oracle
  path. `data/` is edited in place by script, never regenerated (regeneration destroys the post-hoc licence fields).
  A user-visible message keeps its meaning. By script from a committed map; no hand edits above 20 files.
- **D-16 (R3, 45: `tranche_id` const `STC-CODEX-SD-16`).** Same as `§20` R2: in 0.44 the schemas drop the `const`
  (any string), parser and tests follow; the writer keeps the legacy value through 0.45; the guard lists it by name,
  "retire in 0.46"; a test proves the written files still pass the schemas of `origin/develop`. Joins `DEF-5`.
- **D-17 (R5, 47: generated rule schemas).** The Rust `///` doc comments that the schema generator copies ARE
  edited (these comments become data); regenerate the schemas by their generator. No guard exception.
- **D-18 (R7, 27: detector tests).** The guard skips a named list of files whose test inputs are package names by
  design (the guard's own selftests and the like); the list is in the guard, each row with its reason; the selftest
  proves a file outside the list is still counted.
- **D-19 (R6, 43 + 3 file names).** Ruleset JSON files for closed tranche branches move to
  `docs/governance/branch-rulesets-archive/` (records; nothing on GitHub changes; `test`, `main`, `develop` and
  `update-index` rulesets stay). `tranche-3-ci.yml` is renamed by function and its triggers for closed branches are
  removed; job names do not change (required checks are named by job). Every reference to the old file name is fixed.
- **D-20 (R4, 29: `codex-tranche-2-5` evidence id; GitHub labels `tranche-2.5`, `sd-16-e8`).** Named legacy wire
  values, as D-16: installed apps and published evidence carry them. Nothing on GitHub is renamed in this package.
  The guard lists them, "retire in 0.46". Joins `DEF-5`.
- **Guard (6).** The lexer stops counting JSDoc and JSX comment lines as identifiers (test first).

## §22 — E4.3 wave 3: lead defaults D-21 to D-24 (LEAD, 2026-12-02; the operator may overrule each)

Run 8 left 675 hits (`python3 scripts/package_name_guard.py`), by sub-cause in
`artifacts/epic_4/E4.3/wave2/remainder.tsv`. These defaults follow §20 and §21; they need no new operator ruling.

- **D-21 (S1, 250 value literals).** For each distinct value, find every reader and writer. A value that a user's
  saved file, an exported file, or a wire file can hold stays unchanged and goes to the guard's legacy list
  ("retire in 0.46", `forward-scope-register.md` DEF-5b). Every other value (temp-folder names, log tags, test
  case ids, dashboard-internal ids, source-slice tags that only tests and tools read) is renamed by function
  from a committed value map, writer and readers in the same commit.
- **D-22 (D1, 65 data fields whose whole value is a package or card id).** `classified_by_cycle`,
  `planned_resolution_bundle`, `bundle`: if no shipping code reads the field, remove it from the data and from
  its generator (`crates/codex-ingest/src/bin/gen_book_cache.rs`) in one commit, data edited in place by script.
  If a reader needs the field, keep it and replace the value by a function word. Never regenerate the corpus.
- **D-23 (G, 6; M, 2).** Workflow strings that name closed branches: remove the dead trigger or pattern; nothing
  on GitHub changes. User-visible text in `App.tsx`: rewrite without the package name.
- **D-24 (S2 263, D2 27, F 15, and wave 2's code strings).** These rows are edited by hand-reviewed map rows,
  not by a broad rule. The agent also reads the 334 code-string rows of wave 2 (`E4.3/prose-map.jsonl`,
  sub-cause S) and repairs any sentence the rule broke.
- **Pre-existing red:** `scripts/tests/test_derive_derived_evaluator_fixtures.py` (3 failures, found in Run 8) is
  fixed or archived with its cause named in this card; a red test is not carried forward.
