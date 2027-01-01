---
canonical: true
owner: operator
bundle_id: STC-44
slug: test-and-package-hygiene
canonical_branch: tranche-44
target_version: 0.44.0
artifact_type: workflow-instruction
authored_from: the chassis `templates/workflow-instruction-template.md` (procedure not forked); SD-43's rendering as the shape reference
date: 2026-11-30
status: planning — §1's commands are run by C0 and their output is pasted in its receipt
---

# STC-44 Workflow Instruction — Test and Package Hygiene

> ## OPERATING METHOD — REQUIRED FOR THIS BUNDLE
>
> **This bundle runs as a `Workflow`-tool script, invoked from a live local session on this VM** (operator,
> 2026-11-30: *"Claude runs local"*). It is not a cloud session, not an agent team, not `/loop /batch`, and not a
> one-shot task. `scope-draft.md` is the *what*; this file is the *how*. The orchestrating session never executes
> RED→GREEN work itself (§2.2).
>
> **Two runs, three planned stops.** Run A = C, E0, E1, E2, E3. Run B = E4, E5, started from a clean session.
> The run stops for the operator at **E0.G** (the target and the dates), at **E3.G** (the delete list), and at the
> end of Run A. Every other open question takes its default from `decisions.md §12` and logs it.

## 0. Bundle at a glance

- **Branch:** `tranche-44`, cut from `origin/develop` @ `e301d33e69`; C0 pushes it.
- **Board:** the local file `./kanban.md` (37 rows, 35 at authoring + E1.9, E1.10 discovered by E0.4; `awk -F'|' '$2 ~ /^ (C|E)[0-9]/' kanban.md | awk 'END{print NR}'`).
- **Cadence:** N/A — dispatch is a live `Workflow` session, not a timer loop.
- **Epics / cards:** 7 (C, E0 – E5) / 37, of which C0 is the lead's and E0.G, E3.G are the operator's.
- **First concrete build value:** `0.44.<run>`, `<run>` = the GitHub run number of the first publish after E5.3
  merges (≥ 172: `gh run list -w publish-tester-release.yml -L 1 --json number -q '.[0].number'` → 171 on
  2026-11-30).

## 1. Pre-launch checklist (C0 runs every item and pastes the output in its receipt)

1. **Board readable.** `test -s docs/stc/stc-44-test-and-package-hygiene/kanban.md && echo KANBAN_OK`.
2. **Branch on origin.** `git ls-remote --heads origin tranche-44 | awk 'END{print NR}'` → 1 after C0's push.
3. **Predecessor merged.** `technical-requirements.md` P-1.
4. **`gh` logged in.** `gh auth status`.
5. **The lead's tree is clean and is not the main checkout.** `git status --porcelain | awk 'END{print NR}'` → 0
   in `.worktrees/tranche-44`. The main checkout is never written (P-6).
6. **Doctrine files.** `test -f docs/governance/no-stub-mvp-doctrine.md && test -f docs/governance/blocker-closure-doctrine.md && echo ok`.
7. **Operator samples and oracle.** P-3 and P-4.
8. **Disk.** `df -h /` ≥ 24 G free.
9. **Worktrees.** `git worktree list`: the main checkout and `.worktrees/tranche-44` only.
10. **Scope accepted.** `scope-draft.md` status line (accepted 2026-11-30).

## 2. Orchestration mode

- **Dispatch:** the in-harness `Workflow` tool, from a live session. `kanban.md` is the source of truth for lane,
  dependency, tier, cargo and gate token.
- **Tiering** (`~/.claude/CLAUDE.md`): **Opus 5.5 (`opus`)** for implementation, judgment and every merge check;
  **Sonnet 5.5 (`sonnet`)** for the well-specified mechanical cards the Tier column names; no Haiku card in this
  bundle (every card may wait on a build). The model is **never omitted** (§2.4 check). Every `*.MC` is `opus`.
- **Concurrency:** five lanes (`main`, `speed`, `tests`, `guard`, `ci`), each serial inside, each in its own
  worktree with its own `CARGO_TARGET_DIR`. Script-held controls, not warnings:
  - **cargo semaphore = 3.** A card with Cargo `1` takes one slot. A card with Cargo `all` takes all three, so a
    timing run or a full sweep has a quiet box. The agent also checks `pgrep -x cargo` inside its turn.
  - **`gate` token = 1.** A card marked `gate` holds the single token for `scripts/verify.sh` and
    `.github/workflows/pr-tests.yml`.
  - **Whole-repo cards are alone.** While E3.3, E3.4, E4.2, E4.3 or E4.4 runs, the script dispatches nothing else.

### 2.1 Agent environment — the shared dispatch prefix

Every `agent()` prompt starts with this block, byte-identical except the bound values `<card-id>`, `<lane>`,
`<run id>`. The lead writes the script with this block to `artifacts/cycle_0/workflow.js` at launch.

```text
ENVIRONMENT (STC-44, binding — every rule here applies to you):
- export PATH="$HOME/.cargo/bin:$PATH"
- export RETRO_ACTOR=stc44-<card-id>
- PACKAGE=docs/stc/stc-44-test-and-package-hygiene
- ONE WRITER PER TREE. Your lane's tree is /home/ubuntu/workspace/repos/codex/.worktrees/stc44-<lane>
  (lanes: main, speed, tests, guard, ci). If it does not exist, make it from the PUSHED branch:
      git -C /home/ubuntu/workspace/repos/codex fetch origin tranche-44
      git -C /home/ubuntu/workspace/repos/codex worktree add -b stc44/<lane> \
          /home/ubuntu/workspace/repos/codex/.worktrees/stc44-<lane> origin/tranche-44
  Start EVERY command with `cd <your tree> &&`. Never write in /home/ubuntu/workspace/repos/codex itself or in
  another lane's tree.
- export CARGO_TARGET_DIR=/home/ubuntu/cargo-target/stc44-<lane>   # one per lane per source tree; NEVER under
  /tmp; never shared across trees. (After E1.3 lands, the release check alone uses the permanent verify folder
  that card defines; no lane uses it.)
- source scripts/compile-cache.sh   # after the export above: the shared compile cache (E1.1). `ld.mold` must be
  on PATH (E1.2; it is in ~/.cargo/bin on this box).
- DISK FIRST: `df -h /` before any build; a full sweep needs ~24 G free; if less, stop and report.
- AT MOST 3 CARGO PROCESSES on the box: before any cargo command, `pgrep -x cargo | awk 'END{print NR}'` must
  print < 3 (process NAME, never `pgrep -f`); else poll every 60 s inside this turn, up to 40 min.
  A TIMING RUN needs 0: if another cargo process is running, wait; never report a timing taken on a busy box.
- NEVER `git stash`. NEVER `git add -A` (stage explicit paths). NEVER force-push.
  `git status --porcelain` before EVERY write; if it lists a file you did not modify, stop and report.
- TWO CARGO WORKSPACES: the repo root (src/, crates/) and apps/desktop/src-tauri are separate. A test filter
  that matches 0 tests is a FAIL; quote the `N passed` line.
- SOFTWARE ONLY: you do not change `jobs = 6`, the Proxmox host, a VM, or anything outside this repo and
  ~/.cargo/bin. If your card seems to need it, return `blocked-escalated`.
- A KEPT TEST CHECKS WHAT IT CHECKED BEFORE: a rename, move, merge or regroup never changes an assertion. If your
  card changes which tests exist, prove: tests run before − named removals = tests run after.
- NO DELETE WITHOUT APPROVAL: you delete a test only if its path is an approved row of
  $PACKAGE/artifacts/epic_3/delete-list.md (the operator's E3.G reply in $PACKAGE/progress.md).
- SCRIPTS MAKE MECHANICAL CHANGES: a rename or move of more than 20 files is applied by a script from a map file
  you commit under $PACKAGE/artifacts/; never by hand edits.
- NAMES: no new file, test, function, type, module, string, fixture or script names a package (SD-n, sdN_,
  stc-n, tranche-n) or reads a path under docs/release/ or docs/stc/. Comments and docs may.
- FILES YOU OWN IS CLOSED: before your first write, list every caller, registration and second call site of what
  your card changes (after E1.8: `python3 scripts/files_you_own.py`); a file outside the list is a fence exit you
  name in the receipt and log as `scripts/retro.py incident`.
- DEPENDENCIES: read $PACKAGE/kanban.md; if any `Depends on` of your row is not `complete`, return `declined`
  naming it. Do no work.
- TDD: run the card's acceptance command on the pre-change tree first; it must fail for the stated reason and
  match the lead's RED in this prompt. Write the failing test, run it, QUOTE the failing line, make the smallest
  change, run the targeted suites. If the RED does not reproduce, return `declined` with the mechanism.
- CLIPPY before the first commit of any .rs change: `cargo clippy --locked --tests` in each touched workspace.
- THE ORACLE: only through `eval "$(bash scripts/fetch-pcgen-oracle.sh --check --quiet)"`; never a literal path.
- AUDITS: the identifier audit and the four-check wired-integration audit (§6 step 5) on added lines, after the
  local commit and before the push.
- LONG RUNS: anything that may take > 10 min: write a not-run skeleton results file first, then
  `nohup <cmd> > <log> 2>&1 & echo $! > <pidfile>` and poll inside this turn.
- RECEIPTS: every figure carries the command that produced it and its denominator; count with awk or Python,
  never `grep -o`; two implementations when a figure moves a baseline. State what your proof does NOT cover.
- RETRO: emit `scripts/retro.py correction|incident|deferral|rework|resolution` the moment it happens; a
  correction needs --verified-by.
- AUTONOMOUS: no AskUserQuestion. A taste question takes decisions.md §12's default and is logged. If only an
  operator ruling can clear your blocker, return `blocked-escalated` naming the exact ruling, write scope or
  precondition needed. Never defer DoD scope to a later package.
- You get exactly ONE turn. Wait for slow work inside it. Commit and push before ending the turn, even for a
  partial result.
- FIRST COMMAND (wrong-base control):
  cd /home/ubuntu/workspace/repos/codex/.worktrees/stc44-<lane> && test -d docs && test -d scripts \
    && test -f docs/stc/stc-44-test-and-package-hygiene/kanban.md \
    && [ "$(git rev-parse --show-toplevel)" != /home/ubuntu/workspace/repos/codex ] \
    && git merge-base --is-ancestor e301d33e69 HEAD \
    || { echo 'WRONG BASE'; exit 1; }
```

### 2.2 Execution boundary

The session that launches STC-44 is the orchestrator. §6 runs **inside** dispatched `agent()` calls, never as the
orchestrator's own `Edit`/`Write`/`Bash` on `apps/`, `src/`, `crates/`, `scripts/`, `tests/`, `tools/`, `data/`
or `.github/`. The orchestrator may make read-only investigation calls, edit this package's planning docs, run
git plumbing for them, and record operator replies (E0.G, E3.G, any §12 overrule) in `progress.md`. **Dispatch
first, report second.** Never accept a lane's message as evidence: check `git log origin/tranche-44` and the
target files. Before every dispatch: `git reflog --date=iso -3`, `git worktree list`, `git status --porcelain`.

**RED before dispatch:** the lead runs each card's acceptance command on the pre-change tree, requires a failure
or a non-zero exit, and pastes it into the dispatch prompt and `progress.md ## Dispatch log`. The script refuses
to dispatch a card whose recorded RED exited 0.

**After each card returns:** the lead checks the receipt has the rows `closure check`, `RED`, `Does not cover`,
that the kanban row holds a real SHA that is an ancestor of `origin/tranche-44`, and — for a card that changes
which tests exist — that the conservation line is present with its four commands.

**Regenerate the script before every run** from the current `kanban.md` (SD-43 retrospective: runs 18 – 20 used a
stale script and two cards were never dispatched). The script's card list is checked against the board:
the count of cards in the script equals `awk -F'|' '$2 ~ /^ (C|E)[0-9]/' kanban.md | awk 'END{print NR}'`.

### 2.3 Retrospective event logging

`RETRO_ACTOR` is set by the prefix. Events are written as they happen, never batched. Field contract:
`docs/retro/schema.json`; `python3 scripts/retro.py help <type>`.

### 2.4 Creating the Workflow script

Load the `workflow-authoring` skill first. Plain JavaScript. A script has no file access, so the card table (id,
lane, deps, tier, cargo, gate, run, phase) is written into the script from `kanban.md` by a generator the lead
keeps at `artifacts/cycle_0/gen_workflow.py`, and every agent re-checks its dependencies in `kanban.md`.

1. `export const meta = { name: 'test-and-package-hygiene', description, phases }`, one phase per §3 row.
2. Each card awaits its dependencies' promises, then the cargo semaphore (1 or all 3 slots), then the `gate`
   token. Lanes are serial chains; lanes run concurrently. No `isolation: 'worktree'` (SD-43 run 1: the sandbox
   refuses git on a named lane tree); the lane tree of the prefix is the isolation.
3. **Every `agent()` sets `model`** from the Tier column, on the same line as `agent(`. Check:
   `awk '/agent\(/ && !/model:/' artifacts/cycle_0/workflow.js` prints nothing. `lead` and `operator` rows are
   never dispatched as work.
4. Every prompt = the §2.1 prefix (bound) + §6 verbatim + the card's `epic-breakdown.md` section + its `kanban.md`
   row + the lead's RED output.
5. **A refuted premise stops the chain:** `declined`, `partial` or `blocked-escalated` never reads as success;
   the lane stops at that card; independent lanes continue; dependants are not dispatched.
6. **Operator waits (E0.G, E3.G):** the script dispatches a `sonnet` agent that writes the question block into
   `progress.md` and returns `partial` until a reply line exists. The run lets every lane finish what does not
   depend on the wait and returns a resume receipt. The lead starts a **new** run after the reply.
7. **E3.1 fans out:** the script splits E0.2's census into shards by folder (the lead writes the shard list into
   the script from `artifacts/epic_0/test-census.tsv`); one `opus` agent per shard, read-only, each writing only
   its own shard file; a final agent joins them and checks the row count. Homogeneous work is dispatched in one
   batch, not card by card.
8. Write the run id and script path into `progress.md ## Run handle` the moment the run starts. **Never resume a
   run with parallel lanes;** start a new run with `START=<card>`.
9. Between dispatches: `df -h /` ≥ 24 G free, else stop with a resume receipt.

### 2.5 A dispatched agent is never resumed

One turn; wait for slow work inside it; commit and push before ending, even for a partial result. The
orchestrator checks `git log` and the target files, never the summary.

## 3. Per-epic parallel/sequential map

| Phase / epic | Cards | Parallel? | File-touch set (*new* = created by the card) | Gated on |
|---|---|---|---|---|
| C — package and chores | C0, C1, C2 | C1, C2 beside each other after C0 | this package; `docs/retro/sd43-market-inventory-and-abilities-retrospective.md`, `docs/retro/events/**` (C1); version files, `docs/release/current-release.json`, `release-notes.md` *new* (C2) | — |
| E0 — measure, guards first | E0.1 – E0.4, E0.G | yes: lanes `speed` (E0.1), `tests` (E0.2), `guard` (E0.3); then `main` | `scripts/test_timing.py`, `scripts/test_inventory.py`, `scripts/package_name_guard.py` and their tests *new*; `scripts/verify.sh` (E0.3, `gate`); `artifacts/epic_0/**` | C0 |
| E1 — faster test and release process | E1.1 – E1.8, E1.MC | yes: lanes `speed` (serial) and `ci` (serial) | `.cargo/config.toml` (not `jobs`); `scripts/verify.sh`; `AGENTS.md` (E1.3: the one exception; no other line); `.github/workflows/pr-tests.yml`, `promotion-gates.yml`; the promotion checker under `tools/`; `scripts/files_you_own.py` *new*; `artifacts/epic_1/**` | E0.G |
| E2 — operator samples | E2.1 | yes, beside E0/E1 (lane `tests`) | the 6 files of `git grep -l sample_pcg -- ':!*.md'`; one helper per workspace *new* | C0 |
| E3 — evaluate, prune, rename, inventory | E3.1 – E3.6, E3.G, E3.MC | no (lane `tests`); E3.1 fans out read-only | every test unit in the repo; `tests/` grouping; `docs/testing/test-inventory.{tsv,md}` *new*; `scripts/verify.sh` (`gate`); `AGENTS.md` (E3.6: the inventory rule); `artifacts/epic_3/**` | E1.MC, E2.1 |
| E4 — code does not name packages | E4.1 – E4.5, E4.MC | no (lane `guard`) | any file the guard names; `docs/release/S[D]-*` → `docs/stc/stc-*`; `docs/**` links; `AGENTS.md` and `.claude/skills/**` paths; `tools/release/**`; `.github/workflows/**`; `scripts/check_doc_links.py` *new*; `artifacts/epic_4/**` | E3.MC |
| E5 — closure | E5.1 – E5.3 | no (lane `main`) | `docs/retro/` retrospective *new*; `release-notes.md`; the pointer; `docs/architecture/**`; `receipts.md`; `graphify-out/**`; `references/README.md` | E4.MC |

**Shared-file order.** `scripts/verify.sh`: E0.3 → E1.3 → E1.4 → E1.5 → E3.3 → E3.6 → E4.1 → E4.4 (the `gate`
token). `AGENTS.md`: E1.3 → E3.6 → E4.4. `.github/workflows/pr-tests.yml`: E1.6 → E1.4 if nextest is adopted.

## 4. File-touch verification

The existing paths in §3 were checked on 2026-11-30 on `e301d33e69` with `ls` or `git grep -l`. Paths marked *new*
are design choices the owning card confirms in its receipt. E3 and E4 touch populations, not lists: the
population of E3 is E0.2's census; the population of E4 is E0.3's guard output. Each card's `FILES YOU OWN` is
that card's map file, committed before the change is applied.

## 5. Concurrent-write protocol

```bash
git fetch origin tranche-44 && git rebase origin/tranche-44 && git push origin HEAD:tranche-44
```

Retry up to 5 times on a non-fast-forward; then `CLAIM-EXISTS`, card `blocked-escalated`. Never force-push.
Re-fetch and re-read `kanban.md` and `progress.md` immediately before editing them. Merge-check cards re-verify
on `origin/tranche-44` and merge nothing.

## 6. Per-cycle procedure (runs inside the dispatched agent — §2.2)

**Environment rules, binding in every step:** the §2.1 prefix verbatim.

1. **Base check (a control):** the prefix's first command; then §5's fetch + rebase; `CARD_BASE=$(git rev-parse HEAD)`.
2. **Disk and load:** `df -h /`; the cargo wait; claim `CARGO_TARGET_DIR`.
3. **RED:** run the card's acceptance command on the pre-change tree; it must fail for the stated reason and match
   the lead's RED. Then write the failing test; run it; quote the failing line.
4. **GREEN:** the smallest change; run the targeted suites; clippy before the first commit of any `.rs` change.
5. **Commit locally** (explicit paths), then the dual audit on **added lines**:
   ```bash
   BASE_BRANCH=$(git merge-base HEAD origin/develop)
   # Identifier audit
   git diff --unified=0 "${BASE_BRANCH}...HEAD" -- src crates apps scripts tests tools data ':!**/__tests__/**' ':!**/*.test.*' \
     | awk '/^\+/ && !/^\+\+\+/' | grep -nE '\b(sd[0-9]+_|SD[0-9]+_|Sd[0-9]+|t_[0-9a-f]{8,})' || echo 'OK_NO_BUNDLE_TAGS'
   # Wired-integration four-check audit (docs/governance/no-stub-mvp-doctrine.md §"Per-cycle audit")
   git diff --unified=0 "${BASE_BRANCH}...HEAD" -- 'apps/desktop/**/*.ts*' 'apps/desktop/src-tauri/**/*.rs' 'src/**/*.rs' 'crates/**/*.rs' ':!**/__tests__/**' ':!**/*.test.ts' ':!**/*.test.rs' \
     | awk '/^\+/ && !/^\+\+\+/' | grep -nE '\b(STUB|MOCK|placeholder|not yet implemented|todo|fixme|hack)\b' || echo OK_NO_TOKENS
   git diff --unified=0 "${BASE_BRANCH}...HEAD" -- 'apps/desktop/**/*.tsx' 'apps/desktop/**/*.jsx' \
     | awk '/^\+/ && !/^\+\+\+/' | grep -nE 'onClick=\{\s*\(\)\s*=>\s*\{\s*\}\s*\}|onClick=\{undefined|onDoubleClick=\{\s*\(\)\s*=>\s*\{\s*\}\s*\}|onDrop=\{\s*\(\)\s*=>\s*\{\s*\}\s*\}' || echo OK_NO_NOOP_HANDLERS
   git diff --unified=0 "${BASE_BRANCH}...HEAD" -- 'apps/desktop/**/*.ts' 'apps/desktop/**/*.tsx' 'apps/desktop/**/*.jsx' 'apps/desktop/**/*.rs' ':!**/__tests__/**' ':!**/*.test.*' \
     | awk '/^\+/ && !/^\+\+\+/' | grep -nE 'mockResolvedValue|mockReturnValue\(|vi\.mock\(|__mocks__' || echo OK_NO_MOCK_LEAKS
   git diff --unified=0 "${BASE_BRANCH}...HEAD" -- 'apps/desktop/**/*.ts' 'apps/desktop/**/*.tsx' 'src/**/*.rs' \
     | awk '/^\+/ && !/^\+\+\+/' | grep -nE '"Would [^"]*"' || echo OK_NO_WOULD_STRINGS
   ```
   A rename card moves existing lines, and git may show moved lines as added. A hit on a moved, unchanged line is
   attributed to its original commit (`git log -S`) and is not a new violation; the receipt says so per hit.
   A single-token violation is fixed by a new commit and the audit re-run. A real stub, mock or "Would …" string
   in shipping code is non-self-healable (§8).
6. **Look at your own output.** STC-44 has no screen card. For an instrument card: run the instrument on the real
   repo and on its failing fixture, and read both outputs. For a rename or move card: read a sample of 20 changed
   files end to end, chosen at random by a command the receipt quotes.
7. **Verify once at the widest scope the change reaches.** A root change: the root suite **and** the desktop
   workspace. A desktop change: the desktop suite. A frontend change: `cd apps/desktop && npm run typecheck && npm
   test`. A script change: its own tests and `bash scripts/verify.sh --quick`. Every MC runs all of them, holding
   all three cargo slots. **Attribute every `test result: FAILED` to its `Running` line** by name. Do not repeat a
   clean gate.
8. **Receipt** to `artifacts/<epic>/<card-id>_cycle_receipt.md` (§7). Update the card's `kanban.md` row and append a
   `progress.md` cycle-log row **in the same commit**. A discovered card is added to `kanban.md`,
   `epic-breakdown.md §0` and the count in `acceptance-and-verification.md` G-CL in that same commit. Unfiltered
   `git status --porcelain` prints nothing afterwards. Push via §5.
9. **Report:** status (`complete | partial | blocked-escalated | declined`), SHA, receipt path, audit results,
   RED → GREEN lines, what you read, discoveries, next card.

## 7. Per-cycle receipt schema

Defined once in `receipts.md §2`. Every receipt follows it.

## 8. Self-heal posture

- **Self-healable (fix inline, continue):** a dirty tree from your own lane; a single-token audit hit; a
  `kanban.md`/`progress.md` rebase conflict; a missing output dir; a cargo-slot wait; a count two implementations
  re-derive; a speed change that is not faster (revert it, record it, the card is still `complete`).
- **Not self-healable (`blocked-escalated`):** the list in `risks-and-open-questions.md §3`; two live writers on
  one file; RED → GREEN not preserved; `CLAIM-EXISTS`; a red `test result: FAILED` the card cannot attribute and
  clear.
- **A `## Open blockers` entry in `progress.md` is a request for an operator ruling — not a disposition and never
  a closure path.** Filing one **pauses** the blocked card and everything that depends on it. A blocker between
  the bundle and 100% of its Definition of Done has two dispositions: **clear it** or **raise your hand**. The
  test against a planned capability deferral (`forward-scope-register.md §4`): was the scope in the Definition of
  Done at launch? If yes, it is a blocker.
- **Disk:** after every wave, `df -h /` and `git worktree list`; prune a merged, unlocked, clean lane tree and its
  `CARGO_TARGET_DIR` when its lane has no card left. Never remove a `locked` tree or one with unpushed commits.
  The permanent verify folder of E1.3 is never pruned by a lane.

## 9. Placeholder-resolution checklist

```bash
grep -rn '<[a-z_-]*>' docs/stc/stc-44-test-and-package-hygiene/ --include=*.md
```

Every match must be one of:

- **(a) schema or command tokens** a running card binds: `<card-id>`, `<lane>`, `<sha>`, `<n>`, `<epic>`,
  `<value>`, `<cmd>`, `<log>`, `<pidfile>`, `<type>`, `<file>`, `<card>`, `<path>`, `<list>`, `<text>`, `<slug>`,
  `<description>`, `<command>`, `<epic-start>`, `<stage>`, `<major>`, `<build>`;
- **(b) a deferred value with a named resolution point:** `<run>` in `0.44.<run>` → the GitHub run number of the
  first publish after E5.3 merges (§0);
- **(c)** anything else is a defect fixed before launch.

C0 runs the gate and pastes the full output in its receipt.

## 10. Epic wrap-up (after every epic; the epic's MC card does it)

1. `python3 scripts/retro.py summary --since <epic-start> --json`; fold the counts and any key that fired more
   than once into the MC receipt; a key firing more than twice gets a non-zero-exit check in the next card that
   touches the area (`AGENTS.md` rule 8).
2. The MC writes the **Epic report** block in `progress.md` (what landed, the timing table so far, retro counts).
3. Sweep this epic's lane tree only if the lane has no card left.
4. No PR.
5. **E1.MC also closes Run A (`decisions.md §15`):** it writes the Run A report and the projected length of Run B, re-measured. A
   projection past 7 days stops before Run B (§12.2).

## 11. Bundle closure epilogue (fires once, as E5; the order is binding)

1. **Final-acceptance scan (E5.1).** Every gate in `acceptance-and-verification.md` holds and every `kanban.md`
   row other than E5.1 – E5.3 is `complete`. **A filed blocker does not satisfy the scan**; nor does `partial`,
   `in-progress`, `todo`, `blocked-escalated`, or a `complete` row with part of its criterion deferred. The scan
   runs the widest verify and `bash scripts/verify.sh`. **If anything is short, the cycle stops here:** no
   retrospective, no sweep, **no PR**; report what is short with the command that shows it.
2. **Retrospective (E5.1).** `python3 scripts/retro.py summary --since 2026-11-30 --json` → write
   `docs/retro/test-and-package-hygiene-retrospective.md` (raw tally, what the data says, what worked, what did
   not, changes for the next bundle, not covered). It holds the **before/after timing table** with every command,
   and the figures DEF-1 to DEF-3 wait for. **Cite it from `references/README.md` in the same commit.**
3. **Sweep (E5.1).** Every `stc44-*` worktree and `stc44/*` branch except `stc44-main`; their
   `CARGO_TARGET_DIR`s; found vs removed counts; never `test`, `update-index`, a `locked` tree, another bundle's
   tree, or the permanent verify folder.
4. **Release notes + pointer (E5.2).** Final `release-notes.md` (the `STC-44 INTERIM NOTES` sentinel gone); every
   figure with its command; the pointer at `docs/stc/current-release.json` names this package's notes;
   `python3 tools/release/resolve_release_notes.py --repo-root .` prints that path; the tranche-notes validator
   passes on it.
5. **Architecture docs (E5.2).** The architecture truth-up tool with `--integration-target develop --receipts-md
   docs/stc/stc-44-test-and-package-hygiene/receipts.md --bundle STC-44`; if it maps 0 docs, hand-map from
   `git diff --name-status origin/develop...HEAD` and append a second receipt; then an Opus claims critic over
   every added line. `docs/architecture/` pages that describe the test process, `scripts/verify.sh` stages, or the
   package folder layout are in scope.
6. **Graphify (E5.3), last, against the final repo state.** Precondition: unfiltered `git status --porcelain`
   prints nothing and `git rev-parse HEAD` = `git rev-parse origin/tranche-44`. **Never `--force`, never
   `graphify update`.** Node-count guard exit 1 → file the receipt and stop (`decisions.md` D-9).
7. **PR LAST (E5.3).** Re-run step 1's scan with the exemption narrowed to E5.3; commit E5.3's row;
   `gh pr create --base develop --head tranche-44`; wait inside the turn on `gh pr checks <n> --watch`.
8. **Merge and watch (E5.3; operator ruling 2026-11-20).** When every check is green, the lead merges
   `tranche-44 → develop` (`gh pr merge <n> --merge`), then watches the `develop` run of
   `publish-tester-release.yml` to green on all three OSes. A red publish is a blocker on the bundle. The operator
   gates `develop → test` and `test → main`; the run never opens or merges those.
9. Stop.

## 12. Standing rules

### 12.1 Carried rules (SD-36 … SD-43)

| Rule | Statement | Checked by |
|---|---|---|
| Merge checks stay on Opus | every `*.MC` row's Tier is `opus` | `awk -F'\|' '$2 ~ /MC/ && $4 !~ /opus/' kanban.md` prints nothing |
| The script reads the board | dispatch only when every `Depends on` is `complete` | the prefix; the script's dependency promises |
| Never resume a parallel script | new run with `START=<card>` | `progress.md ## Run handle` |
| Zero tests is a fail | receipts quote the `N passed` line | MC review |
| RED before dispatch | exit 0 refuses dispatch | `progress.md ## Dispatch log` holds one RED per dispatched card |
| Name the population | every "Does not cover" names the population and its denominator | MC review |
| Re-count at discovery | a discovered card updates the three count lines in one commit | G-CL's row count |
| Batch big | a homogeneous population is one dispatch with shards, not one card per item | §2.4 item 7 |
| One verify per wave | do not repeat a clean gate | §6 step 7 |

### 12.2 Changes carried from SD-43's retrospective (§7 there, and "Operator conversation")

| # | SD-43 change | Where STC-44 builds it |
|---|---|---|
| 1 | A population-changing ruling re-plans, with a date the operator accepts | **Rule, binding on this run:** when a ruling or a discovery multiplies a population (more than 1.5 times a figure in `artifacts/epic_0/run-plan.md`), or a projection passes 7 days, the lead stops dispatch, re-measures, rewrites `run-plan.md` with a date, and files the question in `progress.md`; dispatch resumes on the operator's reply. E0.4, E0.G, §10 item 5 |
| 2 | `FILES YOU OWN` generated by a script | E1.8; the prefix uses it after it lands |
| 3 | A census-driven acceptance exits non-zero while rows print | E3.5; and every STC-44 acceptance in `acceptance-and-verification.md` is an exit code or a count, never a reading |
| 4 | Long suites run as resumable shards with a results skeleton | E1.5 |
| 5 | A release-profile look in every screen MC | not applicable: no screen card (`decisions.md` D-6) |
| — | Regenerate the script before every run | §2.2 |
| — | A check that is always red and bypassed is not a control | E1.7 |
| — | The 7-day run line | `decisions.md §11`; two runs; row 1 above |

### 12.3 Per-cycle and measurement rules

TDD with the failing line quoted; clean tree at every commit; every figure with its command and denominator (awk
or Python, never `grep -o`); every proof states what it does not cover; a recurring incident key gets a control,
not a warning; widest build scope; a timing is taken on a quiet box and says cold or warm.

## Cross-references

- The chassis `templates/workflow-instruction-template.md` (source); `../../governance/workflow-instruction-template.md`.
- `../../governance/blocker-closure-doctrine.md`, `../../governance/deferral-revisit-doctrine.md`,
  `../../governance/no-stub-mvp-doctrine.md`.
- `../../release/SD-43-market-inventory-and-abilities/workflow-instruction.md` (shape; this path moves in E4.4),
  `../../retro/sd43-market-inventory-and-abilities-retrospective.md`.
