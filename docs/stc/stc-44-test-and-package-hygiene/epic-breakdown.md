---
canonical: true
owner: operator
bundle_id: STC-44
slug: test-and-package-hygiene
canonical_branch: tranche-44
artifact_type: epic-breakdown
date: 2026-11-30
status: planning — 37 cards (35 at authoring; E1.9 and E1.10 discovered by E0.4)
---

# STC-44 Epic Breakdown

## §0 Parallel / serial map (read this first)

38 cards (`awk -F'|' '$2 ~ /^ (C|E)[0-9]/' kanban.md | awk 'END{print NR}'`; 35 at authoring, E1.9 and E1.10 discovered by E0.4, E4.4a by E4.4). `kanban.md` carries the same
values per row and is what the script reads.

| Epic | Cards | Parallel? | Tier | Notes |
|---|---|---|---|---|
| **C — package and chores** | C0, C1, C2 | C0 first (lead); C1 and C2 yes-after-C0 | lead; sonnet; sonnet | C0 pushes the branch. C1 writes only the SD-43 retrospective and retro events. C2 writes the version files and the pointer |
| **E0 — measure, guards first** | E0.1, E0.2, E0.3, E0.4, E0.G | E0.1, E0.2, E0.3 yes-after-C0 (three lanes); E0.4 after all three; E0.G after E0.4 | opus; sonnet; opus; opus; operator | E0.1 holds **all three cargo slots** (a timing run needs a quiet box). E0.2 and E0.3 run no cargo. **E0.G is an operator wait** |
| **E1 — faster test and release process** | E1.1 – E1.10, E1.MC | Lane `speed` serial: E1.9 → E1.10 (after E3.1), then after E3.MC (`decisions.md §15`): E1.1 → E1.2 → E1.3 → E1.4 → E1.5 → E1.MC. Lane `ci` beside it: E1.6 → E1.7 → E1.8 | opus, except E1.8 sonnet; MC opus | yes-after-E0.G. Every `speed` card measures with E0.1's instrument and holds all three cargo slots while it measures. `scripts/verify.sh` and `.github/workflows/pr-tests.yml` each have one writer at a time (token `gate`) |
| **E2 — operator samples** | E2.1 | yes-after-C0, beside E0/E1 (lane `tests`) | opus | cargo: yes, 1 slot; never during a timing run (the semaphore enforces it) |
| **E3 — evaluate, prune, rename, inventory** | E3.1, E3.2, E3.G, E3.3, E3.4, E3.5, E3.6, E3.MC | **no** — serial, lane `tests`. Inside E3.1 the script fans out read-only shards | opus, except E3.5 sonnet; G operator | yes-after-E1.MC and E2.1. **E3.G is an operator wait.** From E3.3 on, no other lane writes: E3.3 and E3.4 touch test files across the whole repo |
| **E4 — code does not name packages** | E4.1 – E4.5, E4.4a, E4.MC | **no** — serial, lane `guard` | opus, except E4.4a and E4.5 sonnet | **Run B.** yes-after-E3.MC. E4.3 and E4.4 touch files across the whole repo: single writer |
| **E5 — closure** | E5.1, E5.2, E5.3 | no (lane `main`) | opus; opus; sonnet | yes-after-E4.MC. The order is binding (`workflow-instruction.md §11`) |

**Cross-bundle.** No other bundle is live (`git worktree list`; `ls docs/stc`). STC-45 has an intake only and
writes no code while STC-44 runs. If that changes, E3.3 – E4.4 need the whole repo to themselves and the other
bundle waits.

**Runs.** Run A = C, E0, E1, E2, E3. Run B = E4, E5. Planned stops: E0.G, E3.G, and the end of Run A.

---

## C — package and chores

### C0 — package launch (lead)
The lead runs the placeholder gate (`workflow-instruction.md §9`), pushes `tranche-44`, and writes the Workflow
script to `artifacts/cycle_0/workflow.js`.
**Acceptance:** `git ls-remote --heads origin tranche-44 | awk 'END{print NR}'` → 1; the placeholder gate's output
is in `artifacts/cycle_0/C0_cycle_receipt.md`.

### C1 — correct the SD-43 retrospective (sonnet)
In `docs/retro/sd43-market-inventory-and-abilities-retrospective.md`: one run count (20, by
`awk '/^- \*\*Run [0-9]*\*\*/' docs/stc/stc-43-market-inventory-and-abilities/progress.md | awk 'END{print NR}'`);
a board count that adds up to the 84 rows; replace the dead `ls docs/stc/stc-44-*/` command with one that
works; add a note under §3 item 1 that points to the operator's later ruling ("The scope growth was not the
problem"); add the operator's "code must not name packages" ruling, quoted from `intake.md` item 4, to the
"Operator conversation" section, and correct point 6 to "items 2, 3 and 4". For each deferral the log shows open
(`python3 scripts/retro.py summary --since 2026-11-22 --json`, `deferrals.open_items`): check it against the
SD-43 receipts; emit a `resolution` event for each one that is closed; list the ones that are truly open.
**Acceptance:** the five text corrections are present; `deferrals.open` equals the number the receipt proves are
truly open. **Does not touch** any other file.

### C2 — version and pointer (sonnet)
Version files read `0.44.0`; `docs/release/current-release.json` = tranche 44 and this package's
`release-notes.md`; an interim `release-notes.md` with the sentinel line `STC-44 INTERIM NOTES`.
**Acceptance:** `node -p "require('./apps/desktop/package.json').version"` → `0.44.0`;
`python3 tools/release/resolve_release_notes.py --repo-root .` prints this package's notes path;
`.github/workflows/release-tooling-tests.yml`'s test command passes locally.

## E0 — measure, and build the guards first

### E0.1 — timing baseline and the cause of the local/CI gap (opus; all cargo slots)
Build `scripts/test_timing.py` (test first): it runs a named suite and writes build time, link time and run time
separately, the slowest 50 tests, and the count of tests run, skipped and ignored, to JSON. Run it for root and
desktop, cold and warm, on a quiet box (`pgrep -x cargo | awk 'END{print NR}'` → 0 before start). Read the same
split from the CI run's logs. Name the cause of the gap with the measurement that shows it. List every test that
runs locally and is skipped or absent in CI, and the reverse.
**Acceptance:** `artifacts/epic_0/timing-baseline.json` and `.md` exist; the `.md` names the cause in one sentence
with its two numbers; the skip-difference list has a count and a command. **Does not cover:** it must say which
suites it did not time.

### E0.2 — the test census (sonnet; no cargo)
Build `scripts/test_inventory.py census` (test first, with a fixture tree): it prints one row per test unit
(`content-unit-inventory.md §1`). A second implementation (awk) agrees on the count per kind.
**Acceptance:** `python3 scripts/test_inventory.py census | awk 'END{print NR}'` equals the awk count; the
per-kind counts are in `artifacts/epic_0/test-census.tsv`; any kind the definition missed is named and
`content-unit-inventory.md §1` is corrected in the same commit.

### E0.3 — the package-name guard, count only (opus; no cargo)
Build `scripts/package_name_guard.py` (test first, with a fixture per language: a name in a comment is not
counted; the same name in an identifier, a string, a file name and a path read is counted) per `decisions.md §9`.
It prints the count by class (file or folder name; test or function name; other identifier; string literal or
data; package-path read) and by top folder. It does not fail the build yet.
**Acceptance:** the selftest passes and is a `scripts/verify.sh` stage; `artifacts/epic_0/guard-baseline.json`
holds the first count; a hand check of 30 random hits and 30 random comment lines agrees with the guard, and the
receipt lists the 60.

### E0.4 — size the work and write the run plan (opus; no cargo)
From E0.1 – E0.3: measure the cost of one unit of each large job (one verdict; one scripted rename wave and its
verify; one guard class) at n = 1 to 3, then project. Write `artifacts/epic_0/run-plan.md`: the population of
each of E3 and E4 with its command; hours per unit; projected days for Run A and Run B; the proposed wall-time
target for DoD row 2, as a number.
**Acceptance:** each projection shows its arithmetic; a projection past 7 days is flagged in the first line.

### E0.G — the operator accepts the target and the dates (operator)
The lead writes the question block into `progress.md`. The operator replies in `## Operator replies`.
**Acceptance:** a reply line exists with its date. Until then no E1 card is dispatched.

## E1 — a faster test and release process (software only)

Every card: measure before and after with `scripts/test_timing.py`, same command, quiet box. **Keep the change
only if it is faster; else revert it and say so.** No card changes `jobs = 6`, the Proxmox host, or creates a VM.

### E1.9 — local tests build with CI's test profile (opus; all cargo slots; discovered by E0.4)
E0.1's cause of the local/CI gap: CI builds tests at opt-level 1 with debuginfo off (`CARGO_PROFILE_TEST_OPT_LEVEL`,
`CARGO_PROFILE_TEST_DEBUG`, `CARGO_PROFILE_DEV_DEBUG` in `.github/workflows/pr-tests.yml`); locally the same root run
took 11,813 s at the default profile and 3,458 s with those three set (`artifacts/epic_0/timing-baseline.md`). Set
the same three values for local builds in a checked-in file (`.cargo/config.toml` `[profile.*]`, both workspaces).
`jobs = 6` does not change. First in the `speed` lane: every later sweep is then about a third as long
(`artifacts/epic_0/run-plan.md §6`).
**Acceptance:** root and desktop timed before (E0.1's JSON) and after with `scripts/test_timing.py`, same command,
quiet box; tests-run count equal (8,890 root, 1,789 desktop) or each missing test named; the desktop figure at the
new profile replaces the run plan's estimate.

### E1.10 — the desktop build script stops rebuilding in a worktree (opus; all cargo slots; discovered by E0.4)
`apps/desktop/src-tauri/build.rs` prints `cargo:rerun-if-changed=../../../.git/HEAD`. In a git worktree `.git` is a
file, so that path does not exist and cargo re-runs the build script on every `cargo test`: the warm desktop build
took 54.8 s with 14 link calls (E0.1). Make the watched path resolve in a worktree and in a plain checkout, with
the same rebuild trigger it has today in a plain checkout.
**Acceptance:** a second warm `cargo test --no-run` in `apps/desktop/src-tauri`, in a worktree, prints no
`Compiling codex-desktop` line (count before and after); the build script still re-runs when `HEAD` moves.

### E1.1 — shared compile cache (opus)
Install `sccache`; set it as the compiler wrapper for local builds, with a cache folder outside `/tmp` and a size
cap. Show that a second worktree with an empty build folder reuses the first one's compiles.
**Acceptance:** cold-build time in a second tree, before and after, in the receipt; `sccache --show-stats` output.
**Measure (`decisions.md §19`):** the build step only — `cargo test --locked --no-run`, before and after, same
tree, in both workspaces. Do NOT run a full suite to time this card. Green is proved once, by E1.MC.

### E1.2 — faster linker (opus)
Install `mold`; set it for the Linux targets in `.cargo/config.toml` and in the Linux CI jobs. macOS and Windows
builds are unchanged (`publish-tester-release.yml` still builds all three).
**Acceptance:** link time before and after from the build log; both workspaces build (`--no-run`) with exit 0.
**Measure (`decisions.md §19`):** the build step only — `cargo test --locked --no-run`, before and after, same
tree, in both workspaces. Do NOT run a full suite to time this card. Green is proved once, by E1.MC.

### E1.3 — the release check does not start cold (opus)
One permanent verify worktree and build folder, owned by the release check alone, written into
`scripts/verify.sh`. Write the exception into `AGENTS.md` "Concurrency and Measurement" (`decisions.md` D-8). A
wrong-tree guard: the check refuses to run if the build folder was last used by another source tree.
**Acceptance:** a second release check on an unchanged tree, before and after; the guard's test fails on a
foreign tree.
**Measure (`decisions.md §19`):** the build step only — the release check's build step (`--no-run`), before and after, same
tree, in both workspaces. Do NOT run a full suite to time this card. Green is proved once, by E1.MC.

### E1.4 — `cargo-nextest` trial (opus)
Run both suites with nextest. Compare time, the count of tests run, and failures against `cargo test`. Doc tests
still run (a separate `cargo test --doc` step). Adopt it in `scripts/verify.sh` and CI only if the count of tests
run is equal and it is faster; else record the rejection.
**Acceptance:** tests-run count equal in both runners (two numbers, two commands); the decision and its numbers.
**Measure (`decisions.md §19`):** ONE nextest run of each suite. The `cargo test` side of the comparison is the
newest full run already on record for this tree (E3.MC's); do not run `cargo test` again to time it.

### E1.5 — re-run only what failed; resumable shards (opus)
The release check writes a results skeleton first, runs each suite as shards, and can restart from the first
shard that did not finish. A failure re-runs only the failed tests. Built on E1.4's runner if adopted, else as a
wrapper.
**Acceptance:** a test of the wrapper kills a shard midway and resumes without re-running finished shards; a
seeded failing test is re-run alone.

### E1.6 — PR check: two jobs, and docs-only changes skip the sweep (opus; lane `ci`)
In `.github/workflows/pr-tests.yml`: root and desktop run as separate jobs at the same time. A PR that changes
only `docs/**` or `*.md` does not run the sweep, and the required check still reports (one always-run job that
reads the others' results, so a skipped job cannot block or silently pass a merge).
**Acceptance:** on a real docs-only PR and a real code PR, `gh pr checks` output in the receipt.

### E1.7 — "Verify promotion evidence" is fixed or removed (opus; lane `ci`)
Read why it failed on PR #425 and PR #428 (`gh pr checks 428`). Fix the check or the PR-body template so that a
correct promotion PR is green, or remove the check. Removing a gate on `test` needs the operator: if the answer
is "remove", return `blocked-escalated` naming that ruling.
**Acceptance:** the check's own tests pass against a fixture of a correct PR body and fail against an incorrect one.

### E1.8 — `FILES YOU OWN` by script (sonnet; lane `ci`)
`scripts/files_you_own.py <symbol or path>…` prints the callers, DTO producers, boundary types, command
registrations and ui-smoke spec rows of the named producers (test first, on a fixture).
**Acceptance:** on three producers from SD-43's `files-you-own-not-closed` incidents, the output contains the
file each incident named.

### E1.MC — Epic 1 merge check (opus; all cargo slots)
ONE full run of the root and desktop suites with every kept change, timed (the only full run of E1.1 – E1.MC
besides E1.4's nextest run; `decisions.md §19`). Write `artifacts/epic_1/timing-after.md`: before,
after, the command, per change. Compare with the target from E0.G. E1.MC closes Run A (`decisions.md §15`): it
writes the Run A report in `progress.md` and the projected length of Run B, re-measured.
**Acceptance:** both suites green; tests-run count is not lower than E0.1's (or each missing test is named);
the target is met, or the card is `partial` naming what is left by cause.

## E2 — operator samples

### E2.1 — one helper, the new folder, a neutral variable name (opus)
The 5 tests and `scripts/oracle_harness/pcg_import_parity/run.sh` read `$HOME/workspace/outbox/codex/samples/`
through one shared helper per workspace (the root workspace and `apps/desktop/src-tauri` are separate; the
helper lives where both can use it, or one per workspace if they cannot share — the receipt says which and why).
`$CODEX_SD42_PCG` becomes `$CODEX_OPERATOR_PCG`. Outputs stay beside the input. Doc comments updated.
**Acceptance:** with the samples present, each of the 5 tests prints no `SKIPPED` line and passes (quote the
`N passed` lines); `git grep -n sample_pcg -- ':!*.md'` and `git grep -n CODEX_SD42_PCG -- ':!*.md'` print nothing.

## E3 — evaluate, prune, rename, inventory

### E3.1 — a verdict for every test unit (opus; read-only shards)
For every row of E0.2's census: one verdict with its evidence (`decisions.md §6`), a purpose by function, a
proposed new name, and for SLOW a measured time. Output `artifacts/epic_3/verdicts.tsv`. The script splits the
census into shards by folder; each shard is one agent; no shard writes outside its own output file.
**Acceptance:** `awk 'END{print NR}'` of the verdict rows equals the census count; no row has an empty evidence
field; verdict totals by kind. A shortfall is `partial` with the remaining rows counted by folder.

### E3.2 — challenge the DELETE and MERGE verdicts (opus)
A second agent, given the rows and not the first agent's reasoning, tries to show each DELETE and MERGE is wrong
(what would stop being checked?). Rows it overturns become KEEP. It also samples 5% of KEEP rows for a missed
DELETE. Output `artifacts/epic_3/delete-list.md`: one row per DELETE with path, what it checked, why its job is
done, and what still covers the behaviour (or "nothing: the behaviour is gone").
**Acceptance:** every DELETE and MERGE row has a second-reader result; counts before and after the challenge.

### E3.G — the operator approves the delete list (operator)
**Acceptance:** a dated reply in `progress.md ## Operator replies`; rows the operator strikes become KEEP.

### E3.3 — apply DELETE, MERGE and SLOW (opus)
Archive the approved rows; do not delete them (`decisions.md §16`): move each to `archived-tests/<original path>`
and write its row in `archived-tests/INVENTORY.tsv`. No build, test runner, census or guard reads that folder.
Merge each MERGE pair so the shared assertion runs once. Move SLOW tests (single tests of 60 s or more; CI and the release check still run them: `decisions.md §17`) to the opt-in
tier `slow` (one name, one command to run it, written in the inventory and `scripts/verify.sh --list`).
**Acceptance:** INVENTORY rows = approved rows = files under `archived-tests/` (three counts, three commands);
`python3 scripts/package_name_guard.py` and the census give the same count with and without the folder present;
tests run before − tests archived − tests merged away − tests moved to `slow` = tests run after,
with the four numbers and their commands; the `slow` tier runs green on its own.

### E3.4 — rename by function and group the root test programs (opus; script)
From `verdicts.tsv`, write `artifacts/epic_3/rename-map.tsv` and apply it with a script (`git mv` plus the module
and path edits): test files, in-`src` test modules and test function names carry no SD, epic, card, tranche or
agent. Group the root-crate test files into a few programs by function area; the number and the areas come from
E0.1's link-time data.
**Acceptance:** both awk commands of `content-unit-inventory.md §2` rows 1 and 2 print 0; the count of tests run
is unchanged by this card; link time before and after.

### E3.5 — a census test fails while rows print (sonnet)
Each kept census-style test exits non-zero while any row of its population prints; none passes while printing.
**Acceptance:** for each such test, a seeded row makes it fail (the failing line quoted), and it passes at 0 rows.

### E3.6 — the inventory and its check (opus)
`docs/testing/test-inventory.md`, generated from `docs/testing/test-inventory.tsv` (the per-unit tuple of
`content-unit-inventory.md §1`). `python3 scripts/test_inventory.py check` exits non-zero on a test unit that is
not in the inventory, or an inventory row whose file is gone. It is a `scripts/verify.sh` stage, in the quick set,
and runs in CI.
**Acceptance:** the check exits 0; its own test adds an unlisted test file and sees a non-zero exit; a
contributor's rule ("a new test adds its inventory row") is in `AGENTS.md`.

### E3.MC — Epic 3 merge check (opus; all cargo slots)
Full root and desktop suites and the frontend tests. DoD rows 7 – 10 by their commands. Timing after Epic 3.
**Acceptance:** all green; every `test result: FAILED` attributed by name.

## E4 — code does not name or read packages (Run B)

### E4.1 — the guard becomes a ratchet (opus)
`scripts/package_name_guard.py --baseline <file>` fails when any class's count goes up; the baseline file is in
the repo; it is a `scripts/verify.sh` stage and a CI step.
**Acceptance:** its test adds one package name in code and sees a non-zero exit; a comment does not fail it.

### E4.2 — code and tests stop reading package files (opus)
Every hit of class "package-path read" (for example the test in `src/rules_core/ability_budget.rs` that reads
SD-43's `kanban.md`): the fact comes from a non-package source, or the check goes. The release-notes pointer is
the one exception (`decisions.md §8`).
**Acceptance:** the guard's "package-path read" class prints 0 outside the pointer; each removed check is listed
with why it had no job.

**Rulings for the 83 that were left (`decisions.md §20`, operator 2026-12-02) — apply them, do not escalate them
again:** R1: archive the closed packages' checkers and their tests (`§16` form, INVENTORY rows; remove their verify
stages), and give the two version-bump checklist tests one checklist document outside the packages. R2: the schema
makes `release_notes_path` optional with no pattern; parser, types, fixtures and tests follow (test first); no tool
or workflow reads a package path for the notes or the channel manifest, only the pointer; the release tool still
writes the old-form label as one fixed legacy string (0.44 and 0.45), which the guard lists by name with "retire in
0.46". Prove with a test that an update file WITH the old-form label and one WITHOUT the label both parse in the new
app, and that the update file the tool writes still passes the OLD schema (`git show origin/develop:schemas/update/update-manifest.schema.json`).

### E4.3 — rename what the guard finds (opus; script)
Identifiers, string literals, fixtures, data, script and workflow names by function, by script from a reviewed
map (`artifacts/epic_4/identifier-map.tsv`). Comments are not edited. Saved-file formats and wire names that
users' files already hold are **not** renamed: any such hit is listed and returned as `blocked-escalated` for a
ruling.
**Acceptance:** the guard prints 0 for every class except any listed for a ruling; both suites green.

**Wave 2 (`decisions.md §21`, lead defaults D-15 to D-20) — apply them, do not escalate them again.** Work from
`artifacts/epic_4/E4.3/remainder.tsv`, one sub-cause at a time, each by script from a committed map, with the guard
floor lowered in the same commit. Order: guard lexer fix, D-18, D-16, D-20, D-17, D-19, then D-15 (largest). After
each sub-cause run the targeted suites; at the end both suites, frontend, `verify.sh --quick`. If the turn must end
before all are done, return `partial` with the remainder by sub-cause; the lead re-dispatches.

**Wave 3 (`decisions.md §22`, lead defaults D-21 to D-24) — apply them, do not escalate them again.** Work from
`artifacts/epic_4/E4.3/wave2/remainder.tsv` (675 rows). Order: W2 (D-17: edit the `///` comments, regenerate
`schemas/rules/`), M and G (D-23), D1 with `gen_book_cache.rs` (D-22), S1 with a value map (D-21), then S2, D2, F
and the wave 2 code-string review (D-24), then the pre-existing red Python test. Rules from Run 8's discoveries:
run `cargo test --workspace` at the root (a plain `cargo test` skips `crates/*`); before you change a string,
`git grep` for tests, docs and generators that compare or write the same text; run both full suites after each
map shard; run `scripts/verify.sh --quick` under `nohup` and wait for it (it takes more than 10 minutes), and it
must end with every stage passed. **Acceptance:** the guard prints 0 for every class (legacy-list values are not
counted); root, desktop and frontend suites green; `verify.sh --quick` green end to end. If the turn must end
first, return `partial` with the remainder by sub-cause.

### E4.4 — move the 34 folders and check every link (opus; script)
`git mv docs/release/S[D]-NN-<slug> docs/stc/stc-NN-<slug>` from `artifacts/epic_4/folder-map.tsv`; fix every link
and path in docs, `AGENTS.md`, skills, `tools/release/`, `.github/workflows/` and this package. Move the pointer
`docs/release/current-release.json` to `docs/stc/current-release.json` (`decisions.md §8`, operator) in the same
commit as every tool and workflow that reads it (`git grep -l 'current-release.json'` lists them); set the guard's
one allowed file to the new path. Build
`scripts/check_doc_links.py` (test first): every relative link in `docs/**/*.md` resolves. Add it to
`scripts/verify.sh`.
**Acceptance:** `ls docs/release | awk '/^SD-/' | awk 'END{print NR}'` → 0; the link check exits 0; the overlay's
audit `grep -rn "docs/release/S[D]-" docs/stc/stc-44-test-and-package-hygiene/ | awk 'END{print NR}'` → 0;
`python3 tools/release/resolve_release_notes.py --repo-root .` still prints the notes path;
`test -f docs/stc/current-release.json && ! test -e docs/release/current-release.json && echo POINTER_MOVED` →
`POINTER_MOVED`; `git grep -n 'docs/release/current-release.json' -- ':!docs' ':!*.md' | awk 'END{print NR}'` → 0.

### E4.4a — code comments name the moved folders (sonnet; script; discovered by E4.4)
E4.4 repointed docs, `AGENTS.md`, the skill, `tools/release/`, the workflows and this package. Comments in code
outside those surfaces still name the old folders: 332 lines in 205 files (`git grep -n 'docs/release/S[D]-' --
':!docs' | grep -v 'S[D]-16/release-notes.md' | awk 'END{print NR}'`, at E4.4's commit). Repoint them by script with
E4.4's map (`artifacts/epic_4/folder-map.tsv`; `E4.4/move_folders.py` holds the rewrite). The update file's legacy
notes label (`decisions.md §20`) is a wire value and stays. Comment-only, but it touches `.rs` and `.ts` files, so
clippy, the root, desktop and frontend suites run once.
**Acceptance:** the command above → 0; guard 0; root, desktop and frontend green.

### E4.5 — fix the rule source (sonnet)
The repo-local `.claude/skills/stc-authoring/SKILL.md` defers to the global chassis and overlay, or is removed;
`docs/governance/` templates that say `docs/release/S[D]-NN` say `docs/stc/stc-NN-<description>`.
**Acceptance:** `git grep -n 'docs/release/S[D]-' -- .claude docs/governance | awk 'END{print NR}'` → 0, or each
remaining line is a dated historical note.

### E4.MC — Epic 4 merge check (opus; all cargo slots)
DoD rows 11 – 13 by their commands, at the widest build scope.
**Acceptance:** guard 0; folder count 0; link check 0; root, desktop and frontend green.

## E5 — closure

### E5.1 — final acceptance, retrospective, sweep (opus)
`workflow-instruction.md §11` steps 1 – 3. The retrospective includes the before/after timing table and the
numbers DEF-1 to DEF-3 wait for.
### E5.2 — release notes, pointer, architecture docs (opus)
`workflow-instruction.md §11` steps 4 – 5.
### E5.3 — graphify, PR, merge, watch (sonnet)
`workflow-instruction.md §11` steps 6 – 9.
