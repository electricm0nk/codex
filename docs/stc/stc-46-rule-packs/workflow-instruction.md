---
canonical: true
owner: operator
bundle_id: STC-46
slug: rule-packs
canonical_branch: tranche-46
target_version: 0.46.0
artifact_type: workflow-instruction
authored_from: the chassis `templates/workflow-instruction-template.md` (procedure not forked); STC-45's rendering as the shape reference
date: 2026-12-05
status: launched 2026-12-06 — C0 ran §1; its output is in `artifacts/cycle_0/C0_cycle_receipt.md`
---

# STC-46 Workflow Instruction — Rule Packs

> ## OPERATING METHOD — REQUIRED FOR THIS BUNDLE
>
> **This bundle runs as a `Workflow`-tool script, invoked from a live local session on this VM.** It is not a
> cloud session, not an agent team, not `/loop /batch`, and not a one-shot task. `scope-draft.md` is the *what*;
> this file is the *how*. The orchestrating session never executes RED→GREEN work itself (§2.2).
>
> **Go wide:** a lane starts when its dependencies are `complete`; a run letter is a report point, not a wait.
>
> **Five runs.** Run 0 = C0, C1, E0.1, E2.1, E0.4, E0.3, E0.MC (it clears the way for STC-47;
> `epic-breakdown.md §0`). Run A = E0.2, E0.P, E1, E2.2 – E2.MC. Run B = E3, E4, E5. Run C = E6. Run D = E7. Each run starts from a clean
> session. The run stops only for the 7-day rule or the 1.5 rule (§12.2), or for a blocker only the operator can
> clear. Every other open question takes its default from `decisions.md §5` and logs it.

## 0. Bundle at a glance

- **Branch:** `tranche-46`, cut by C0 from `origin/develop` after STC-45 merges (P-1). Not cut at authoring.
- **Board:** the local file `./kanban.md` (51 rows at authoring; `awk -F'|' '$2 ~ /^ (C|E)[0-9]/' kanban.md | awk 'END{print NR}'`).
- **Cadence:** N/A — dispatch is a live `Workflow` session, not a timer loop.
- **Epics / cards:** 9 (C, E0 – E7) / 51, of which C0 is the lead's.
- **First concrete build value:** `0.46.<run>`, `<run>` = the GitHub run number of the first publish after E7.5
  merges (> 176: `gh run list -w publish-tester-release.yml -L 1 --json number -q '.[0].number'` → 176 on
  2026-12-05; 177 on 2026-12-06, the publish of the STC-45 merge).
- **A second repo:** lane `packa` writes in the Pack A repo, at `$CODEX_PACK_A_DIR`, under D-4 only.

## 1. Pre-launch checklist (C0 runs every item and pastes the output in its receipt)

1. **Board readable.** `test -s docs/stc/stc-46-rule-packs/kanban.md && echo KANBAN_OK`.
2. **Predecessor merged.** `technical-requirements.md` P-1. The local branch `tranche-46` in `.worktrees/tranche-46`
   holds `origin/develop` plus this package's commits. Bring it up to date and push it:
   `git fetch origin && git rebase origin/develop && git push -u origin tranche-46`; P-2.
3. **`gh` logged in.** `gh auth status`.
4. **The lead's tree is clean and is not the main checkout.** `git status --porcelain | awk 'END{print NR}'` → 0
   in `.worktrees/tranche-46`. The main checkout is never written.
5. **Doctrine files.** `test -f docs/governance/no-stub-mvp-doctrine.md && test -f docs/governance/blocker-closure-doctrine.md && echo ok`.
6. **Pack A and its keys.** P-3 before E0.2. P-4 before E4.1 dispatches; P-5 and P-6 before E6.5. Run 0 and
   Run A need neither; the script holds E4.1 and E6.5 until the operator's reply is in `progress.md`.
7. **Test lanes.** P-11.
8. **Disk.** `df -h /` ≥ 24 G free.
9. **Worktrees.** `git worktree list`: the main checkout, `.worktrees/tranche-46`, and `.worktrees/release-check` only
   (plus any tree of another live package, named).
10. **Scope accepted.** P-10. **Not accepted = no launch.**
11. **STC-47 fence.** If `tranche-47` exists: `git diff --name-only origin/develop...origin/tranche-47` shares no
    path with §3's file-touch sets, other than the shared list of `epic-breakdown.md §0`; else C0 stops and asks.

## 2. Orchestration mode

- **Dispatch:** the in-harness `Workflow` tool, from a live session. `kanban.md` is the source of truth for lane,
  dependency, tier, cargo and gate token.
- **Tiering** (`decisions.md` D-19): `fable` for every `*.MC` and E7.1; `opus` for implementation; `sonnet` for
  the mechanical cards the Tier column names; no Haiku card. The model is **never omitted** (§2.4 check).
- **Concurrency:** seven lanes (`main`, `rules`, `checker`, `engine`, `packa`, `import`, `character`), each serial
  inside, each in its own worktree with its own `CARGO_TARGET_DIR`. Script-held controls, not warnings:
  - **cargo semaphore = 3.** A card with Cargo `1` takes one slot; `all` takes all three. The agent also checks
    `pgrep -x cargo` inside its turn.
  - **Four single tokens:** `gate`, `landing`, `save`, `readme` (`kanban.md` header). A card whose Gate column names
    a token holds it for its whole turn. A card that finds it must edit a token's file without the token returns
    `declined` naming it.
  - **No card writes `data/`.** A card that finds it must returns `declined`.

### 2.1 Agent environment — the shared dispatch prefix

Every `agent()` prompt starts with this block, byte-identical except the bound values `<card-id>`, `<lane>`,
`<run id>`. The lead writes the script with this block to `artifacts/cycle_0/workflow.js` at launch.

```text
ENVIRONMENT (STC-46, binding — every rule here applies to you):
- export PATH="$HOME/.cargo/bin:$PATH"
- export RETRO_ACTOR=stc46-<card-id>
- PACKAGE=docs/stc/stc-46-rule-packs
- export CODEX_PACK_A_DIR="$(cat ~/.config/codex/pack_a_dir)"   # the Pack A checkout. The path itself holds a
  guarded name: never print it, never write it in a file, a receipt, a log, a retro event or a commit.
- ONE WRITER PER TREE. Your lane's tree is /home/ubuntu/workspace/repos/codex/.worktrees/stc46-<lane>
  (lanes: main, rules, checker, engine, packa, import, character). If it does not exist, make it from the PUSHED branch:
      git -C /home/ubuntu/workspace/repos/codex fetch origin tranche-46
      git -C /home/ubuntu/workspace/repos/codex worktree add -b stc46/<lane> \
          /home/ubuntu/workspace/repos/codex/.worktrees/stc46-<lane> origin/tranche-46
  Start EVERY command with `cd <your tree> &&`. Never write in /home/ubuntu/workspace/repos/codex itself or in
  another lane's tree.
- export CARGO_TARGET_DIR=/home/ubuntu/cargo-target/stc46-<lane>   # one per lane per source tree; NEVER under
  /tmp; never shared across trees; never $HOME/cargo-target/release-check.
- source scripts/compile-cache.sh   # after the export above. `ld.mold` must be on PATH.
- DISK FIRST: `df -h /` before any build; a full sweep needs ~24 G free; if less, stop and report.
- TESTS GO THROUGH THE DOOR: run every test command as `scripts/run_tests.sh -- <command>`; `scripts/verify.sh`
  goes through it unless given `--local`. The door takes a free test guest (test-01, test-02) and runs here, under
  the 3-cargo limit, only when both are held or do not answer; it never waits for a guest. The PACK A TEST and any
  test that needs PACK_A_TOKEN runs with `--local` only: no key goes onto a guest.
- AT MOST 3 CARGO PROCESSES on the box (recurrence key `cargo-limit`): the control is the `cargo` function that
  `scripts/compile-cache.sh` defines. After the `source` line a `cargo` call waits up to 40 min for a slot, then
  exits 75 without starting; EVERY cargo start is counted, also inside a door run or a verify run (E7.1; `CARGO_SLOT_HELD` is not read any more). Source it in the same
  command as every cargo call; a `cargo` run any other way (`command cargo`, `exec cargo`, a full path) is outside
  the control and is the incident.
- NEVER `git stash`. NEVER `git add -A` (stage explicit paths). NEVER force-push.
  `git status --porcelain` before EVERY write; if it lists a file you did not modify, stop and report.
- TWO CARGO WORKSPACES: the repo root (src/, crates/) and apps/desktop/src-tauri are separate. A test filter
  that matches 0 tests is a FAIL; quote the `N passed` line.
- NO GAME NAMES: no new file, test, function, type, string, fixture, data value, doc line or commit message names
  a third-party game. The two third-party packs are "Pack A" and "Pack B". Pathfinder and Starfinder may be named.
  `bash scripts/verify.sh --only name-terms` must pass (after E0.1). You never write the guarded words anywhere,
  including receipts and retro events.
- PUSH GUARD: run `bash scripts/install_git_hooks.sh 'refs/heads/tranche-46 refs/heads/stc46/*'` once (the hooks folder is shared by every worktree). Its
  `pre-push` hook scans the commits a push to `tranche-46` or `stc46/*` adds, and refuses on a guarded word or key
  shape (other refs pass untouched). Before your push, run the same scan on your range; amend an unpushed commit.
- NO BOOK CONTENT: nothing from a third-party pack's records (names, text, numbers) enters this repo, a receipt or a
  retro event. Receipts carry counts, kinds and field names only.
- KEYS: PACK_A_TOKEN is read from the environment only. Never echo it, write it, pass it on a command line that is
  logged, or put it in a file, a receipt or an error text. `set +x` around any command that reads it.
- PACK A REPO (lane `packa` only): you write in $CODEX_PACK_A_DIR on branch `pack-rules-1`, only the changes of
  decisions.md D-4. Its own tests must pass. Push there with the same retry rule as §5. Every other lane only READS
  $CODEX_PACK_A_DIR.
- NO `data/` WRITES. No Pathfinder, Starfinder or Pack B module is edited (R-13). If your card seems to need one,
  return `declined` naming the file.
- SAVED CHARACTERS LOAD: if you change a saved shape, add a test that loads a file written before your change.
- ENGINE ROWS ONLY: a rules number shown on a tab or a printed sheet is an engine explanation row. You do not
  derive one in TypeScript or in a print block. PRINT THE RULE; do not simulate play; never roll a die.
- A TEST ADDS ITS INVENTORY ROW: docs/testing/test-inventory.tsv, then `python3 scripts/test_inventory.py render`
  and `check`. A test is named by what it checks.
- NAMES: no new file, test, function, type, module, string, fixture, data value or script names a package (SD-n,
  sdN_, stc-n, tranche-n) or reads a path under docs/stc/. Comments and docs may.
  `python3 scripts/package_name_guard.py --baseline scripts/package_name_guard_baseline.json` must exit 0.
- FILES YOU OWN IS CLOSED: before your first write, run
      python3 scripts/files_you_own.py <the symbols or paths your card names> \
          | tee $PACKAGE/artifacts/<epic>/<card-id>/files_you_own.txt
  and `graphify query "<symbol>"` from /home/ubuntu/workspace/repos/codex (read-only). A file you write outside
  that list is a fence exit you name in the receipt and log as `scripts/retro.py incident`.
- WAITS: a wait on a pid, a file or a run uses `python3 scripts/wait_for.py`. It refuses a thing that does not exist
  and always has a limit.
- DEPENDENCIES: read $PACKAGE/kanban.md; if any `Depends on` of your row is not `complete`, return `declined`
  naming it. Do no work.
- TDD: run the card's acceptance command on the pre-change tree first; it must fail for the stated reason and
  match the lead's RED in this prompt. Write the failing test, run it, QUOTE the failing line, make the smallest
  change, run the targeted suites. If the RED does not reproduce, return `declined` with the mechanism.
- CLIPPY before the first commit of any .rs change: `cargo clippy --locked --tests` in each touched workspace.
- AUDITS: the identifier audit and the four-check wired-integration audit (§6 step 5) on added lines, after the
  local commit and before the push.
- LONG RUNS: anything that may take > 10 min: write a not-run skeleton results file first, then
  `nohup <cmd> > <log> 2>&1 & echo $! > <pidfile>` and poll inside this turn.
- RECEIPTS: every figure carries the command that produced it and its denominator; count with awk or Python,
  never `grep -o`; two implementations when a figure moves a baseline. State what your proof does NOT cover.
- RETRO: emit `scripts/retro.py correction|incident|deferral|rework|resolution` the moment it happens; a
  correction needs --verified-by.
- AUTONOMOUS: no AskUserQuestion. A taste question takes decisions.md §5's default and is logged. If only an
  operator ruling can clear your blocker, return `blocked-escalated` naming the exact ruling, write scope or
  precondition needed. Never defer DoD scope to a later package.
- You get exactly ONE turn. Wait for slow work inside it. Commit and push before ending the turn, even for a
  partial result.
- FIRST COMMAND (wrong-base control; <base> is tranche-46's first commit, bound by C0):
  cd /home/ubuntu/workspace/repos/codex/.worktrees/stc46-<lane> && test -d docs && test -d scripts \
    && test -f docs/stc/stc-46-rule-packs/kanban.md \
    && [ "$(git rev-parse --show-toplevel)" != /home/ubuntu/workspace/repos/codex ] \
    && git merge-base --is-ancestor <base> HEAD \
    || { echo 'WRONG BASE'; exit 1; }
```

### 2.2 Execution boundary

The session that launches STC-46 is the orchestrator. §6 runs **inside** dispatched `agent()` calls, never as the
orchestrator's own `Edit`/`Write`/`Bash` on `apps/`, `src/`, `crates/`, `scripts/`, `tests/`, `tools/`, `data/`,
`.github/`, `docs/packs/` or the Pack A repo. The orchestrator may make read-only calls, edit this package's
planning docs, run git plumbing for them, and record operator replies in `progress.md`. **Dispatch first, report
second.** Never accept a lane's message as evidence: check `git log origin/tranche-46` and the target files. Before
every dispatch: `git reflog --date=iso -3`, `git worktree list`, `git status --porcelain`.

**RED before dispatch:** the lead runs each card's acceptance command on the pre-change tree, requires a failure
or a non-zero exit, and pastes it into the dispatch prompt and `progress.md ## Dispatch log`. The script refuses
to dispatch a card whose recorded RED exited 0.

**After each card returns:** the lead checks the receipt has the rows `closure check`, `RED`, `Does not cover`,
that the kanban row holds a real SHA that is an ancestor of `origin/tranche-46` (for lane `packa`: of the Pack A
repo's `pack-rules-1` or `main`), that every figure names its command and its scope, and that
`artifacts/<epic>/<card-id>/files_you_own.txt` exists and was written before the card's first commit. The lead
also runs the name guard on the card's diff.

**The script reads the board at every step.** Before each dispatch wave one `sonnet` agent returns the board's rows
as JSON (the generator `artifacts/cycle_0/gen_workflow.py`, copied from STC-45's and adjusted); the script checks
them (schema, ids, tier, lane, cargo, dependencies) and dispatches from that answer.

### 2.3 Retrospective event logging

`RETRO_ACTOR` is set by the prefix. Events are written as they happen, never batched. Field contract:
`docs/retro/schema.json`; `python3 scripts/retro.py help <type>`. No guarded word in any event.

### 2.4 Creating the Workflow script

Load the `workflow-authoring` skill first. Plain JavaScript. The card table (id, lane, deps, tier, cargo, gate, run,
phase) is read from the board at run time (§2.2), and every agent re-checks its dependencies in `kanban.md`.

1. `export const meta = { name: 'rule-packs', description, phases }`, one phase per §3 row.
2. Each card is dispatched once the board shows every dependency `complete`, then takes the cargo semaphore, then
   its token. Lanes are serial chains; lanes run concurrently. No `isolation: 'worktree'`; the lane tree of the
   prefix is the isolation.
3. **Every `agent()` sets `model`** from the Tier column, on the same line as `agent(`. Check:
   `awk '/agent\(/ && !/model:/' artifacts/cycle_0/workflow.js` prints nothing. `lead` rows are never dispatched.
4. Every prompt = the §2.1 prefix (bound) + §6 verbatim + the card's `epic-breakdown.md` section + its `kanban.md`
   row + the lead's RED output. E0.1's prompt also carries the hash list (hashes only).
5. **A refuted premise stops the chain:** `declined`, `partial` or `blocked-escalated` never reads as success; the
   lane stops at that card; independent lanes continue; dependants are not dispatched.
6. **No operator wait card.** An operator question is written into `progress.md ## Operator questions`; the run
   finishes what does not depend on it and returns a resume receipt. The lead starts a **new** run after the reply.
7. Write the run id and script path into `progress.md ## Run handle` the moment the run starts. **Never resume a
   run with parallel lanes;** start a new run with `START=<card>`.
8. Between dispatches: `df -h /` ≥ 24 G free, else stop with a resume receipt.

### 2.5 A dispatched agent is never resumed

One turn; wait for slow work inside it; commit and push before ending, even for a partial result. The orchestrator
checks `git log` and the target files, never the summary.

## 3. Per-epic parallel/sequential map

| Phase / epic | Cards | Parallel? | File-touch set (*new* = created by the card) | Gated on |
|---|---|---|---|---|
| C | C0, C1 | C1 after C0 | this package; version surfaces of `epic-breakdown.md` C1 (`gate`); `docs/stc/current-release.json` | — |
| E0 | E0.1 – E0.3, E0.P, E0.MC | lanes `main`, `rules` | `scripts/name_term_guard.py` *new*, `scripts/name_term_hashes.txt` *new*, its test, `scripts/verify.sh` (`gate`); `scripts/pack_shape_census.py` *new*; `artifacts/epic_0/**` | C0 |
| E1 | E1.1 – E1.7, E1.MC | lane `rules` | `docs/packs/**` *new*; `README.md` (`readme`, E1.7); schema tests under `scripts/tests/` | E0.MC |
| E2 | E2.1 – E2.6, E2.MC | lane `checker`, beside E0 and E1 | `crates/codex-pack/**` *new*; `Cargo.lock`; `scripts/verify.sh`, `.github/workflows/pr-tests.yml` (`gate`, E2.6) | C0; E1.1, E1.4, E1.5 for later cards |
| E3 | E3.1 – E3.5, E3.MC | lane `engine` | `crates/formula-sheet/**` *new*; `Cargo.lock`; `docs/packs/example_expected_rows.json` | E2.MC |
| E4 | E4.1 – E4.3, E4.MC | lane `packa` | the Pack A repo only (D-4); receipts here | E2.MC |
| E5 | E5.1 – E5.6, E5.MC | lane `import` | `apps/desktop/src-tauri/src/packs/**` *new*, `apps/desktop/src-tauri/src/main.rs` (command registration, `generate_handler!`), `apps/desktop/src-tauri/Cargo.toml` and lock; `apps/desktop/src/packs/**` *new*; `LandingScreen.tsx` (`landing`); `apps/desktop/scripts/ui-smoke/spec.json` | E2.MC |
| E6 | E6.1 – E6.5, E6.MC | lane `character` | `apps/desktop/src-tauri/src/packs/**`; `src/saved_character/mod.rs` (`save`); `apps/desktop/src/packs/**`; `apps/desktop/src-tauri/src/print/**` (a pack layout entry, no change to the three systems' layouts); `.github/workflows/pr-tests.yml` (`gate`, E6.5) | E3.MC, E5.MC; E6.5 also E4.MC |
| E7 | E7.1 – E7.5 | lane `main` | `docs/retro/` retrospective *new*; `release-notes.md`; the pointer; `docs/architecture/**`; `receipts.md`; `graphify-out/**`; `references/README.md` | E6.MC |

**Shared-file order.** `main.rs` (command registration): E5 before E6 (dependency). `Cargo.lock` (root): E2 and E3
both add crates; E3 starts after E2.MC. `.github/workflows/pr-tests.yml`: E2.6 then E6.5 (`gate`).

## 4. File-touch verification

The existing paths in §3 and in `technical-design.md` were read on 2026-12-05 at `14e365f148` (`stc-46-intake`,
whose base is `origin/develop` `dbf1b52b66`), by the lead, with `grep` and `sed`. Not run: `graphify`. STC-45 will
change some of them before launch; C0 re-reads every cited line on the cut branch and fixes this package in the
same commit. **C0, 2026-12-06, on `origin/tranche-46` (base `d1b09d89f4`):** every existing path of §3 and
of `technical-design.md` is present, and the cited lines hold (`LandingScreen.tsx:14` `RuleSetId`; `print/model.rs:28`
`SheetDocument`, `:35` `GRID_COLUMNS`; `saved_character/mod.rs:36` `game_system`); the commands and their output are
in the C0 receipt. No path was wrong. Paths marked *new* are design choices the owning card confirms in its receipt.

## 5. Concurrent-write protocol

```bash
git fetch origin tranche-46 && git rebase origin/tranche-46 && git push origin HEAD:tranche-46
```

Retry up to 5 times on a non-fast-forward; then `CLAIM-EXISTS`, card `blocked-escalated`. Never force-push.
Re-fetch and re-read `kanban.md` and `progress.md` immediately before editing them. Lane `packa` pushes its Pack A
commits the same way to `pack-rules-1` in the Pack A repo, and its receipt and kanban row here by this protocol.

## 6. Per-cycle procedure (runs inside the dispatched agent — §2.2)

**Environment rules, binding in every step:** the §2.1 prefix verbatim.

1. **Base check (a control):** the prefix's first command; then §5's fetch + rebase; `CARD_BASE=$(git rev-parse HEAD)`.
2. **Disk and load:** `df -h /`; the cargo wait; claim `CARGO_TARGET_DIR`.
3. **RED:** run the card's acceptance command on the pre-change tree; it must fail for the stated reason and match
   the lead's RED. Then write the failing test; run it; quote the failing line.
4. **GREEN:** the smallest change; run the targeted suites; clippy before the first commit of any `.rs` change.
5. **Commit locally** (explicit paths), then the audits on **added lines**:
   ```bash
   BASE_BRANCH=$(git merge-base HEAD origin/develop)
   # Identifier audit
   git diff --unified=0 "${BASE_BRANCH}...HEAD" -- src crates apps scripts tests tools data docs/packs ':!**/__tests__/**' ':!**/*.test.*' \
     | awk '/^\+/ && !/^\+\+\+/' | grep -nE '\b(sd[0-9]+_|SD[0-9]+_|Sd[0-9]+|t_[0-9a-f]{8,})' || echo 'OK_NO_BUNDLE_TAGS'
   # Wired-integration four-check audit (docs/governance/no-stub-mvp-doctrine.md §"Per-cycle audit")
   git diff --unified=0 "${BASE_BRANCH}...HEAD" -- 'apps/desktop/**/*.ts*' 'apps/desktop/src-tauri/**/*.rs' 'src/**/*.rs' 'crates/**/*.rs' ':!**/__tests__/**' ':!**/*.test.ts' ':!**/*.test.rs' \
     | awk '/^\+/ && !/^\+\+\+/' | grep -nE '\b(STUB|MOCK|placeholder|not yet implemented|todo|fixme|hack)\b' || echo OK_NO_TOKENS
   git diff --unified=0 "${BASE_BRANCH}...HEAD" -- 'apps/desktop/**/*.tsx' 'apps/desktop/**/*.jsx' \
     | awk '/^\+/ && !/^\+\+\+/' | grep -nE 'onClick=\{\s*\(\)\s*=>\s*\{\s*\}\s*\}|onClick=\{undefined|onDoubleClick=\{\s*\(\)\s*=>\s*\{\s*\}\s*\}|onDrop=\{\s*\(\)\s*=>\s*\{\s*\}\s*\}' || echo OK_NO_NOOP_HANDLERS
   git diff --unified=0 "${BASE_BRANCH}...HEAD" -- 'apps/desktop/**/*.ts' 'apps/desktop/**/*.tsx' 'apps/desktop/**/*.jsx' 'apps/desktop/**/*.rs' ':!**/__tests__/**' ':!**/*.test.*' \
     | awk '/^\+/ && !/^\+\+\+/' | grep -nE 'mockResolvedValue|mockReturnValue\(|vi\.mock\(|__mocks__' || echo OK_NO_MOCK_LEAKS
   git diff --unified=0 "${BASE_BRANCH}...HEAD" -- 'apps/desktop/**/*.ts' 'apps/desktop/**/*.tsx' 'src/**/*.rs' 'crates/**/*.rs' \
     | awk '/^\+/ && !/^\+\+\+/' | grep -nE '"Would [^"]*"' || echo OK_NO_WOULD_STRINGS
   # Name guard (after E0.1)
   bash scripts/verify.sh --local --only name-terms
   # Push guard: the same scan the pre-push hook runs, on this card's commits (exit 0 required)
   git log -p --format=medium "${CARD_BASE}..HEAD" | python3 scripts/name_term_guard.py --scan-stdin --token-shapes
   ```
   A single-token violation is fixed by a new commit and the audit re-run. A real stub, mock or "Would …" string
   in shipping code, or a guarded word anywhere, is non-self-healable (§8).
6. **Look at your own output.** A screen card: run the app with the `run-desktop` skill, do the action, and quote
   what the screen says; add or update the UI smoke row (`apps/desktop/scripts/ui-smoke/spec.json`, then
   `node scripts/ui-smoke/render-inventory.mjs`). A print card: make the PDF and read the block you changed. A
   schema or checker card: run it on the example pack and on a planted-error copy, and read both outputs. A Pack A
   card: run the checker on Pack A and read its report (counts only in the receipt).
7. **Verify once at the widest scope the change reaches.** A crate change: `cargo test --locked -p <crate>` and
   `bash scripts/verify.sh --only packs-full` (after E2.6). A desktop change: the desktop suite. A frontend change:
   `cd apps/desktop && npm run typecheck && npm test`. A script change: its own tests and `bash scripts/verify.sh
   --quick`. Every MC runs all of them, holding all three cargo slots. **Attribute every `test result: FAILED` to
   its `Running` line** by name. Do not repeat a clean gate.
8. **Receipt** to `artifacts/<epic>/<card-id>_cycle_receipt.md` (§7). Update the card's `kanban.md` row and append a
   `progress.md` cycle-log row **in the same commit**. A discovered card is added to `kanban.md`,
   `epic-breakdown.md` and the count in `acceptance-and-verification.md` G-CL in that same commit. Unfiltered
   `git status --porcelain` prints nothing afterwards. Push via §5. When your lane has no card left, delete your
   `CARGO_TARGET_DIR`.
9. **Report:** status (`complete | partial | blocked-escalated | declined`), SHA, receipt path, audit results,
   RED → GREEN lines, what you read, discoveries, next card. The lead's return check runs
   `python3 scripts/receipt_return_check.py <receipt> <base-sha> <sha>` on every returned card; non-zero exit refuses it.

## 7. Per-cycle receipt schema

Defined once in `receipts.md §2`. Every receipt follows it.

## 8. Self-heal posture

- **Self-healable (fix inline, continue):** a dirty tree from your own lane; a single-token audit hit; a
  `kanban.md`/`progress.md` rebase conflict; a missing output dir; a cargo-slot wait; a premise the pre-change tree
  already satisfies (return `declined` with the proof).
- **Not self-healable (`blocked-escalated`):** the list in `risks-and-open-questions.md §3`; two live writers on
  one file; RED → GREEN not preserved; `CLAIM-EXISTS`; a red `test result: FAILED` the card cannot attribute and
  clear; a guarded word or book content found in a commit; a key found in a log or a commit.
- **A `## Open blockers` entry in `progress.md` is a request for an operator ruling — not a disposition and never
  a closure path.** Filing one **pauses** the blocked card and everything that depends on it. A blocker between
  the bundle and 100% of its Definition of Done has two dispositions: **clear it** or **raise your hand**. The
  test against a planned deferral (`forward-scope-register.md §3`): was the scope in the Definition of Done at
  launch? If yes, it is a blocker.
- **Disk:** after every wave, `df -h /` and `git worktree list`; prune a merged, unlocked, clean lane tree and its
  `CARGO_TARGET_DIR` when its lane has no card left. `.worktrees/release-check` and
  `$HOME/cargo-target/release-check` are never pruned by a lane.

## 9. Placeholder-resolution checklist

```bash
grep -rn '<[a-z_ -]*>' docs/stc/stc-46-rule-packs/ --include=*.md
```

Every match must be one of:

- **(a) schema or command tokens** a running card binds: `<card-id>`, `<lane>`, `<sha>`, `<n>`, `<epic>`,
  `<value>`, `<cmd>`, `<log>`, `<pidfile>`, `<type>`, `<file>`, `<card>`, `<path>`, `<list>`, `<text>`,
  `<command>`, `<epic-start>`, `<stage>`, `<major>`, `<build>`, `<run id>`, `<symbol>`, `<crate>`, `<kind>`,
  `<pack_id>`, `<version>`, `<member>`, `<record name>`, `<field>`, `<what is wrong>`, `<how>`, `<file-or-src-dir>`,
  `<the symbols or paths your card names>`, `<app data>`, `<word>`, `<owner>`, `<repo>`, `<your tree>`,
  `<what was run and read>`, `<the exact command>`, `<scope>`, `<reason>`, `<paths>`, and in `intake.md`'s quoted
  measures `<name>`, `<folder>`, `<system>`, `<book>`;
- **(b) a deferred value with a named resolution point:** `<run>` in `0.46.<run>` → the GitHub run number of the
  first publish after E7.5 merges (§0); `<base>` in the prefix → `tranche-46`'s first commit, bound by C0; `<launch date>` in §11 → the date
  C0 records in `progress.md ## Run handle`;
- **(c)** anything else is a defect fixed before launch.

C0 runs the gate and pastes the full output in its receipt.

## 10. Epic wrap-up (after every epic; the epic's MC card does it)

1. `python3 scripts/retro.py summary --since <epic-start> --json`; fold the counts and any key that fired more than
   once into the MC receipt; a key firing more than twice gets a non-zero-exit check in the next card that touches
   the area (`AGENTS.md` rule 8).
2. The MC writes the **Epic report** block in `progress.md`.
3. Sweep this epic's lane tree only if the lane has no card left.
4. No PR, except E0.MC's Run 0 PR (Q-7).
5. **E0.MC closes Run 0 (and does the Run 0 PR when Q-7 is yes; then the lead makes `.worktrees/stc-47-intake` and
   notifies the operator, `epic-breakdown.md` E0.MC); E2.MC closes Run A; E3.MC + E4.MC + E5.MC close Run B; E6.MC closes Run C.** The last MC of a run writes the
   run report and the re-measured projection of the next run into `artifacts/epic_0/run-plan.md`. A projection past
   7 days stops before the next run (§12.2).

## 11. Bundle closure epilogue (fires once, as E7; the order is binding)

1. **Final-acceptance scan (E7.1).** Every gate in `acceptance-and-verification.md` holds and every `kanban.md`
   row other than E7.1 – E7.5 is `complete`. **A filed blocker does not satisfy the scan**; nor does `partial`,
   `in-progress`, `todo`, `blocked-escalated`, or a `complete` row with part of its criterion deferred. The scan
   runs `bash scripts/verify.sh --release` and the UI smoke rows this package added. **If anything is short, the
   cycle stops here:** no retrospective, no sweep, **no PR**; report what is short with the command that shows it.
2. **Retrospective (E7.1).** `python3 scripts/retro.py summary --since <launch date> --json` → write
   `docs/retro/rule-packs-retrospective.md` (raw tally, what the data says, what worked, what did not, changes for
   the next bundle, not covered). **Cite it from `references/README.md` in the same commit.**
3. **Sweep (E7.1).** Every `stc46-*` worktree and `stc46/*` branch except `stc46-main`; their `CARGO_TARGET_DIR`s;
   the Pack A repo's `pack-rules-1` branch once merged; found vs removed counts; never `test`, `update-index`, a
   `locked` tree, another bundle's tree, or the release check's tree and build folder.
4. **Release notes + pointer (E7.2).** Final `release-notes.md` (the `STC-46 INTERIM NOTES` sentinel gone); every
   figure with its command; `python3 tools/release/resolve_release_notes.py --repo-root .` prints that path.
5. **Architecture docs (E7.3).** The architecture truth-up tool with `--integration-target develop --receipts-md
   docs/stc/stc-46-rule-packs/receipts.md --bundle STC-46`; a new `docs/architecture/rule-packs.md`; the print and
   saved-character pages; then an Opus claims critic over every added line.
6. **Graphify (E7.4), last, against the final repo state.** Precondition: unfiltered `git status --porcelain` prints
   nothing and `git rev-parse HEAD` = `git rev-parse origin/tranche-46`. **Never `--force`, never `graphify
   update`.** Node-count guard exit 1 → file the receipt and stop.
7. **PR LAST (E7.5).** Re-run step 1's scan with the exemption narrowed to E7.5; commit E7.5's row;
   `gh pr create --base develop --head tranche-46`; wait inside the turn on `gh pr checks <n> --watch`, under
   `scripts/wait_for.py` with a limit.
8. **Merge and watch (E7.5; operator ruling 2026-11-20).** When every check is green, the lead merges
   `tranche-46 → develop` (`gh pr merge <n> --merge`), then watches the `develop` run of
   `publish-tester-release.yml` to green on all three OSes. A red publish is a blocker. The operator gates
   `develop → test` and `test → main`.
9. Stop.

## 12. Standing rules

### 12.1 Carried rules

| Rule | Statement | Checked by |
|---|---|---|
| Merge checks are on the top tier | every `*.MC` row's Tier is `fable` | `awk -F'\|' '$2 ~ /MC/ && $4 !~ /fable/' kanban.md` prints nothing |
| The script reads the board | dispatch only when every `Depends on` is `complete` | the prefix; the board read before each wave |
| Never resume a parallel script | new run with `START=<card>` | `progress.md ## Run handle` |
| Zero tests is a fail | receipts quote the `N passed` line | MC review |
| RED before dispatch | exit 0 refuses dispatch | `progress.md ## Dispatch log` |
| Name the population | every "Does not cover" names the population and its denominator | MC review |
| Re-count at discovery | a discovered card updates the three count lines in one commit | G-CL's row count |
| Tests named by what they check | no package or card id in a test or file name | `scripts/package_name_guard.py` |
| A new test adds its inventory row | `docs/testing/test-inventory.tsv` | `python3 scripts/test_inventory.py check` |
| No game names in new work | `decisions.md §1` | `bash scripts/verify.sh --only name-terms` |
| Look it up before asking | a question to the operator names what `grep` and `graphify query` found | `progress.md ## Operator questions` |
| One verify per wave | do not repeat a clean gate | §6 step 7 |

### 12.2 The 7-day rule and the 1.5 rule

When a ruling or a discovery multiplies a population by more than 1.5 times a figure in
`artifacts/epic_0/run-plan.md`, or a projection passes 7 days, the lead stops dispatch, re-measures, rewrites
`run-plan.md` with a date, and files the question in `progress.md`; dispatch resumes on the operator's reply.

## Cross-references

- The chassis `templates/workflow-instruction-template.md` (source); `../stc-45-abilities-feedback/workflow-instruction.md` (shape).
- `../../governance/blocker-closure-doctrine.md`, `../../governance/deferral-revisit-doctrine.md`,
  `../../governance/no-stub-mvp-doctrine.md`.
