# AGENTS.md

## Purpose

This file is the durable repo-root conduct surface for a coding harness operating inside this repository.

It does **not** define product scope by itself. It defines how the harness must behave once it wakes up in the repo.

Use the execution handoff or other explicitly cited implementation brief for task scope.

## Operating Model

- Treat this repository as the implementation surface unless the handoff explicitly grants write authority elsewhere.
- Treat the execution handoff as the bounded code-writing brief.
- Treat the source STC, grand epic, or other upstream planning artifacts as requirements inputs, not as permission to improvise implementation scope.
- Prefer the smallest compliant change.
- If required context, scope, or write authority is unclear, stop and report the missing truth instead of guessing.

## Required Minimum Handoff

Do **not** begin implementation work until the run is anchored by an execution handoff or equally explicit brief that names at least:

- exact objective
- exact target repo or workdir
- exact allowed write scope
- exact required reads
- explicit non-goals
- verification commands or acceptance evidence

If those fields are missing, stop. Planning-ready is not execution-ready.

## Non-Negotiable Rules

1. **TDD is mandatory.**
   - Write or update a failing test before changing production code.
   - Confirm the test fails for the intended reason.
   - Implement the smallest change needed to pass.
   - Run the relevant test set after each meaningful change.
   - Refactor only after green.

2. **No fake completion.**
   - Do not claim success because code looks plausible or merely compiles.
   - Report the real verification commands run and their actual results.
   - If you could not verify, say so plainly.

3. **Do not expand scope.** Scope creep is how a bounded brief quietly turns into an unreviewed rewrite.
   - No unrelated cleanup, renames, formatting sweeps, speculative refactors, or architecture detours.
   - If broader changes appear necessary, stop and explain why.

4. **Do not write outside the granted surface.** A write outside the granted surface bypasses the review and authority the handoff was scoped under.
   - Stay inside the repo, workdir, and file scope named by the handoff.
   - Do not patch external governance, release, infra, or publication surfaces unless the brief explicitly authorizes that write path.

5. **Fix the source, not the symptom.**
   - Do not rely on downstream CI, human review, or later cleanup to catch something you already know is wrong.
   - Correct the source artifact, test, config, doc, or implementation directly.

6. **No stubs in shipping code. Wired Integration doctrine applies.**
   - Code paths that ship must actually do what they claim to do. No empty event handlers on user-facing affordances, no "would have done" return strings, no fixture-only data in production paths, no `success: true` from operations that did not actually do the work.
   - Full doctrine: `./docs/governance/no-stub-mvp-doctrine.md`, §"Per-cycle audit" for the exact audit commands.
   - Stubs are the exception, not the rule. Operator-granted exceptions live in `./docs/governance/wired-integration-stubs-registry.md`.
   - Every code-bearing cycle runs the four-check audit defined in that doc's §"Per-cycle audit" before marking `complete`. Audit output is captured in the cycle receipt at `programs/codex/requirements/SD-N-<slug>/artifacts/<epic>/<cycle>_cycle_receipt.md`.
   - The doctrine applies to every SD-N bundle launching on or after 2026-07-20. Earlier bundles' stubs are remediated in their next bundle's Wired Integration Cleanup epic.

7. **A proof is only as wide as the cases it covers.**
   - State explicitly which real shapes your correctness proof does **not** cover. A proof that passes and is too narrow is more dangerous than no proof, because it ends scrutiny.
   - Earned the hard way: a parser reproduced all 64 hand-curated reference records exactly **and** mutation-proved its own test could fail, and was still fabricating a wrong value for **73.4%** of its output — the reference set never exercised the shapes it got wrong.
   - When a ground-truth set exists, ask what it does not contain before trusting agreement with it.

8. **A warning is not a control.**
   - If a failure has recurred, do not write a caution and move on. Build the mechanism that makes it impossible, or say plainly that you are choosing not to.
   - Earned: `wrong-base-worktree` fired **27 times** despite a warning in every dispatch prompt; the real fix (deleting the branches that could be selected) was one line. `disk-full` fired **120 times** and was treated as a per-run chore for thirty cycles rather than an unbuilt control.
   - Recurrence is data. `scripts/retro.py summary` clusters it; a key firing more than a handful of times is a missing mechanism, not bad luck.

9. **Every figure you write down carries the command that produced it.**
   - A number in a brief, receipt, or doc must be accompanied by the command a reader can run to re-derive it. If it cannot be, mark it an estimate **in the text**.
   - Earned: of 608 recorded corrections, the most frequently wrong artifacts are our own briefs, dispatch prompts, issue rows and package docs — not code and not people. Prose drifts silently because nothing tests it, and a wrong figure propagates into every downstream reader.
   - Corollary: never state a derived figure as settled before the work that derives it has returned.

10. **The size of the proof matches the size of the change.**
   - A long run (more than about 30 minutes: the full suite, the slow tier, a release check) runs **once per code
     state**. It does not run again for a change it cannot see: a docs commit, a re-pinned number, a raised baseline
     floor, a merge that adds only docs, or a second copy of a run that is already green on the same code.
   - Before any long run, write down two things: what changed since the last green run of that scope
     (`git diff --name-only <green head> HEAD`), and why a smaller run cannot prove it. If the list holds no file that
     a stage compiles or runs, do not start the run. Run only the stages that read the changed files
     (`scripts/verify.sh --local --only <stage> ...`).
   - A package instruction that asks for a duplicate long run on unchanged code yields to this rule. Say in the
     receipt which run stands as the evidence, with its head and its command.
   - **Do not run on your machine what the pull request check runs.** The PR check (`.github/workflows/pr-tests.yml`)
     runs the workspace tests, the desktop tests, the slow tier (`scripts/slow_tier.py run root`, and
     `run desktop --part 1/2` and `2/2` as two jobs), the typecheck and the frontend tests.
     The build after the merge (`.github/workflows/publish-tester-release.yml`)
     runs the tests again. Before a pull request, a local long run does only what no workflow runs, once per code
     state; today that is the screen tests (`apps/desktop/scripts/ui-smoke`). An agent still runs the unit tests of
     the files it changes, and one full local run is right while a package still changes code in batches. Derive the
     list before you trust this sentence:
     `grep -n -E 'cargo test|slow_tier|npm test|npm run typecheck|verify\.sh' .github/workflows/*.yml`.
   - **A batch runs the tests that read what it changed, not the whole set.** While a package changes code in
     batches, each batch does this: list the changed files (`git diff --name-only <last green head> HEAD`); for each
     file, name the tests that compile or read it (the unit tests of its module, `cargo test -p <crate> <module
     path>`; the test files that name it, `grep -rl <name> --include='*.rs' --include='*.test.*' .`; the
     `scripts/verify.sh --local --only <stage>` stages that read it); run those; write the file list and the commands
     in the receipt. The slow tier (`scripts/slow_tier.py run`) and the full set do not run per batch. They run once,
     in the PR check. The "one full local run" of the bullet above is at most one per package, after the last code
     batch, and only with a named reason in the receipt.
     The exception is a file that most tests read: the book loader, a shared fixture, `Cargo.toml`, `Cargo.lock`, a
     build script, `scripts/verify.sh`. Name the file in the receipt and run the full set once for that batch.
     `python3 scripts/affected_tests.py` derives the list: with no files it reads
     `git diff --name-only origin/develop...HEAD` plus uncommitted and untracked files (`--base <ref>`, or name the
     files), and prints the commands to run now, the slow tests it leaves to the PR check, and the rule that matched
     each file. It only prints; it runs nothing. The door (`scripts/run_tests.sh`) refuses a wide run (the slow tier,
     the full `verify.sh` set, a `cargo test` of a whole workspace) with exit 77 unless the picker says FULL or
     `RUN_TESTS_WIDE_REASON` states a reason. The picker is a search by name: over 300 commits it named 86.6 % of the
     test files each commit changed with its source (`python3 scripts/affected_tests.py backtest --commits 300`,
     origin/develop at e1d10f1f51). That figure is a proxy over co-changed tests, which the picker runs anyway: a
     test that reads the changed code only through another module is not picked, is not counted in it, and its slow
     tests are not in the printed slow list. The PR check stays the gate. A file that most tests read exits 3 with
     FULL and names the file: run the full set once. A file no rule places fails closed: it is listed under "no rule"
     and widened to its package or workspace; the printed widened command is enough for that file. Earned (operator, 2026-12-14): a batch that changed one module paid
     for the whole slow tier. It held 380 tests
     (`git show 5eb4abba39:scripts/slow-tier.tsv | awk -F'\t' 'NR>1{n++} END{print n}'`), and in PR check run
     49150750370 its two steps took 5,257.5 s (root) and 10,698.7 s (desktop), in two parallel jobs
     (`gh api repos/electricm0nk/codex/actions/jobs/<job id>/logs | awk '/##\[group\]Run python3 scripts\/slow_tier/{a=$1} /slow tier (root|desktop):/{b=$1} END{print a, b}'`,
     then subtract the two times; job ids from `gh run view 49150750370 --json jobs`). The `seconds` column of
     `scripts/slow-tier.tsv` is an old listing, not a cost.
   - **No release check (`scripts/verify.sh --release`) before the pull request into `develop`.** It is a rehearsal of
     the merge. The PR check and the build pipeline are the gate. A closure card that asks for it yields to this rule.
   - **Closure is short by design.** The last steps of a package are: the board, the docs, the sweep, the pull
     request, the build watch. A closure step that adds a run over 30 minutes needs a named reason in the package's
     `decisions.md`: which failure it finds that no earlier run and no workflow finds.
   - This does not weaken "Verify at the widest build scope the repo has". The widest run still happens, once, on
     the code. What is forbidden is repeating it where nothing it tests has changed.
   - Earned (operator, 2026-12-13): at the close of the PCGen import package a release check was started on a tree
     that differed from a fully green head only by docs and test floors. The operator stopped it after 3.5 hours, at
     40 stages passed and 0 failed. In the same package the slow tier (about 2.4 hours) ran again for one re-pinned
     number. Records: `docs/stc/stc-47-pcgen-import/decisions.md` §7.16 (the stopped release check) and
     `docs/stc/stc-47-pcgen-import/artifacts/batch_4/closeout-run-4.md` §3 (the slow tier rerun). The durations are
     measured wall time, not a derived count.

## Read Discipline

Keep context lean. Read additional material only when the task or handoff requires it.

- Read the execution handoff before reading broad repo documentation.
- Read only the files, docs, tests, contracts, or runbooks explicitly cited by the handoff or clearly required by the change.
- Before architecture-sensitive changes, read the cited architecture docs, ADRs, or interface contracts.
- Before CI/CD, release, deployment, migration, or operational changes, read the cited runbooks, pipeline docs, environment rules, and verification procedures.
- Before compatibility or migration work, read the cited oracle, reference corpus, legacy behavior notes, or acceptance comparisons.
- Do not load large documentation trees when a cited index or narrow leaf doc will answer the question.

## Role Boundaries

- The handoff defines **what** to do.
- This file defines **how** to behave while doing it.
- Repo-local code and tests define implementation truth.
- Upstream planning artifacts define intent and constraints, not permission to improvise beyond the bounded run.

When asked to implement, implement. When asked to plan, plan. Do not blur the lanes.

## Delivery Format

When finishing a task, provide a concise factual report:

- files changed
- tests added or updated
- commands run
- verification results
- blockers or unresolved questions

## Hard Stop Conditions

Stop and report the blocker instead of guessing when any of the following is true:

- required handoff fields are missing
- the correct write scope is ambiguous
- the task would violate TDD or required review gates
- the requested side effects exceed the granted authority surface
- verification failed
- required authoritative inputs are missing

## Blocker Discipline

**A blocker standing between the work and 100% of its stated Definition of Done gets attacked until
it is cleared, or escalated to the operator. It never gets deferred.** Two dispositions only:

1. **Clear it.** Do the work. A blocker bigger than one cycle is a sequencing problem, not an
   exemption — decompose it and run the cycles.
2. **Raise your hand.** Escalate, naming what blocks you, what you already tried, and the specific
   ruling, write scope, or precondition you need. Then stop and wait. "This is hard" is not an
   escalation; "I need write scope to `<path>` to fix `<defect>`" is.

Filing a `## Open blockers` entry **is** the written form of disposition 2 — a request for an
operator ruling. It **pauses** the work; it is not a disposition, not a closure path, and never a
licence to proceed past the blocked item. "Filed with a named owner", "forwarded to a successor
bundle", "deferred with reason", and "out of scope for this cycle" are ways of writing down that
the work is not done.

A cycle that correctly refuses to write outside its granted scope has **not** failed — it has hit a
blocker only the operator can clear. Prepare the exact change, escalate, wait.

Full doctrine: `docs/governance/blocker-closure-doctrine.md`. Distinguish a blocker from a planned
*capability deferral* (`docs/governance/deferral-revisit-doctrine.md`) with one test: **was this
scope in the Definition of Done when the work was scoped?** If yes, it is a blocker.

## Test Inventory

- **A new test adds its inventory row.** Every test file (Rust with `#[test]`, `*.test.{ts,tsx,mjs,js}`,
  `test_*.py`, `test_*.sh`, …) is a row of `docs/testing/test-inventory.tsv`, with its purpose stated by function.
  Adding, moving, renaming or archiving a test file changes its row in the same commit; then run
  `python3 scripts/test_inventory.py render` and `python3 scripts/test_inventory.py check`.
- The check fails on an unlisted test file, a row whose file is gone, or a stale `test-inventory.md`. It runs in
  `scripts/verify.sh` (stage `test-inventory`, quick set) and on every PR.

## Retrospective Logging

When you catch an error, hit an incident, defer work, or redo something, emit a one-line event to the retrospective log via `scripts/retro.py`. The log is append-only and survives the run — git does not.

- **Correction:** `scripts/retro.py correction --subject <who-was-wrong> --claimed <claimed-value> --actual <real-value> --verified-by <command-or-check>`. The `--verified-by` field is required; an unverified correction is just a competing assertion.
- **Incident, deferral, rework:** use the corresponding type (`incident`, `deferral`, `rework`) — run `python3 scripts/retro.py help <type>` for required fields.
- **Reference:** `docs/retro/schema.json` (the contract); `docs/governance/book-ingestion-playbook.md` (per-book cycle procedure).

## Concurrency and Measurement

Derived from the tranche/7 retrospective (`docs/retro/tranche-7-retrospective.md` §6.1). Every rule
below is backed by recorded incidents, not by preference. Shared-tree collisions were the single
largest incident class of that tranche — 10 of 34 — and nothing caught any of them prospectively.

- **One writer per tree.** Two agents must never hold uncommitted work in the same working tree.
  Before your first write, run `git status --porcelain`; **if it lists a file you did not modify, stop
  and report** rather than proceeding. Concurrent agents get `git worktree add` *and* their own
  `CARGO_TARGET_DIR`.
- **Never `git stash` in a shared tree.** It is tree-wide and takes everyone's work. To read a HEAD
  baseline, use `git show HEAD:<file>` into a temp path, or a separate worktree.
- **`CARGO_TARGET_DIR` is one directory per agent *per source tree*, never per agent.** Sharing one
  between a worktree and the working tree makes cargo serve the wrong tree's artifacts — it produces a
  plausible wrong number rather than an error, and the one recorded instance was caught by luck.
- **Delete your `CARGO_TARGET_DIR` when you finish, and check disk before a full sweep.** A full sweep
  needs ~24 G. Never place one under `/tmp`. `ld terminated with signal 7 [Bus error]` and "couldn't
  create a temp dir" are disk exhaustion wearing a compiler bug's clothes.
  **The one exception:** the release check's own tree and build folder (`.worktrees/release-check`,
  `$HOME/cargo-target/release-check`), made and used only by `scripts/verify.sh --release`, are kept so
  the next release check starts warm. No agent points `CARGO_TARGET_DIR` at it, writes in that tree, or
  prunes either. `verify.sh` refuses any build folder last used by another source tree.
- **A verification stage red for more than one run is a blocker, not a background condition.** Before
  excusing a failure as environmental, attribute **every** `test result: FAILED` line back to its
  `Running` line and name each suite. "The N known environmental failures" is a bucket, not an
  attribution — one such bucket concealed two never-executed parity gates for 36 hours.
- **Derive counts with `awk`, not `grep -o`.** Some harnesses shim `grep` to ugrep, whose `-o`
  silently drops matches on large files while `-c` and `-n` stay correct. Any number that moves a
  baseline needs two independent implementations agreeing.
- **Verify at the widest build scope the repo has.** `cargo build --lib` green is not a completed
  phase: `cargo test` builds bin targets, and one broken bin meant **0 of 502 suites ran** while the
  phase reported COMPLETE.
- **The PCGen oracle is pinned, never cited by literal local path.** `scripts/pcgen-oracle-pin.env`
  names the pinned commit; resolve the checkout via `$PCGEN_CORPUS_ROOT` (data) /
  `$PCGEN_REPO_DIR` (repo root), bootstrapped by `scripts/fetch-pcgen-oracle.sh` — never write
  `~/workspace/repos/pcgen` literally into new docs or scripts. `scripts/verify.sh` fails its
  `preflight-oracle` stage when the checkout is absent or off-pin.
- **A magnitude is not wired until it moves on the twin the player reads** (`docs/stc/stc-27-future-state-book-content-ingestion/decisions.md §29.1`).
  Any surface that re-derives a rules number instead of rendering an engine `explanations` row is a
  candidate twin (`§29.2`).

### If you are dispatching work to other agents

- **A brief carries the command, not the number.** The agent runs the command at start and works from what
  it prints; a number may stay beside its command only as "expected about N". Dispatching briefs were the
  largest single source of corrected claims in tranche/7: 41 of 115, and only 6 were caught before
  implementation began.
- **Run `python3 scripts/brief_check.py <brief>` before dispatch and check every finding:** fix it, or leave it
  when it is a false alarm. It flags a repo path that does not exist and a count with no command in its paragraph.
  False alarms, by hand count: on handoff, brief and prompt docs, 3 of the 17 figure findings in 76 docs
  (`for f in $(git ls-files 'docs/**' | grep -iE 'brief|handoff|dispatch|prompt' | grep -E '\.md$' | grep -v -E 'workflow-instruction|epic-breakdown|receipt'); do python3 scripts/brief_check.py "$f"; done`;
  the rules were tuned on this same set, so it is not a held-out rate); on package docs, 7 of 45 findings on a
  held-out sample of 29 docs, measured before the later rules
  (`for f in $(ls docs/stc/*/workflow-instruction.md docs/stc/*/epic-breakdown.md | sort | head -n -24); do python3 scripts/brief_check.py "$f"; done`).
  In old docs most missing paths are files renamed or deleted since, not authoring mistakes. The hand-checks are in
  the PR that added the script. It cannot see a command that is stale, a path that exists but is the wrong one, a
  word used with the wrong meaning, a wrong figure marked "about" or "~", or a figure in a paragraph that holds any
  backticked command, even one unrelated to the figure.
- **Merge a PR with `scripts/merge_pr.sh <n>`.** It deletes the worktree and branches only after GitHub reports
  MERGED, only when they still point at the PR's head commit, and never for a PR from a fork. Never chain cleanup after `gh pr merge` with `;`: a merge that failed on a conflict still ran the
  cleanup, the remote branch was deleted and GitHub closed the PR.
- **A ratio ships with its predicate.** "N of M carry X" is meaningless without the definition of X;
  one property on one unchanged tree read 23 → 32 → 46 → 49 → 51 → 52 in a single session, every step
  correctly verified.
- **`FILES YOU OWN` must be closed under the change it mandates.** Ask of each named fix: what else
  must change for this to reach a user? Command registration, DTO producers, second call sites.
- **Carry every environment rule, or none.** A guard that exists but is not named in the dispatch is a
  guard that does not exist.
- **Name the session's part, and run the write-scope check before the first commit and before each push:**
  `python3 scripts/owner_map.py check --part <part>[,<part>] --base <base branch> [--package docs/stc/<folder>]`.
  `place <file>` prints a file's part; the map is `scripts/owner-map.toml`, read from the base. Exit 1 names each
  file outside the part and its owner: stop and report it. A pull request into `develop` needs one line in its body,
  `Write-scope: <part> [<part>...] [docs/stc/<folder>]`, or `Write-scope: lead <reason>` for a join or a package pull
  request; without it the PR check fails. After an edit of the body, re-run the failed jobs.
- **Partition on observed concurrency, not on a stated premise.** Verify with `git status` and
  `git worktree list` before ruling that a tree has one writer.
- **Challenge the category, not just the count.** When a correction makes a number more precise without
  changing the frame, that is the moment to test the frame — two correct corrections once reinforced a
  false category for 25 more hours.
- **Re-read the brief against the repo before dispatching on it**, deriving each stated figure by the
  command that would produce it. This was the single missing occasion in tranche/7's shape.

## Practical Default

Be conservative, exact, and auditable.

This repo rewards disciplined progress, not theatrical progress.
