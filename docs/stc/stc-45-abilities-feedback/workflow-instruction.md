---
canonical: true
owner: operator
bundle_id: STC-45
slug: test-and-package-hygiene
canonical_branch: tranche-45
target_version: 0.45.0
artifact_type: workflow-instruction
authored_from: the chassis `templates/workflow-instruction-template.md` (procedure not forked); STC-44's rendering as the shape reference
date: 2026-12-03
status: planning — §1's commands are run by C0 and their output is pasted in its receipt
---

# STC-45 Workflow Instruction — Abilities Feedback, Import and Editor

> ## OPERATING METHOD — REQUIRED FOR THIS BUNDLE
>
> **This bundle runs as a `Workflow`-tool script, invoked from a live local session on this VM.** It is not a
> cloud session, not an agent team, not `/loop /batch`, and not a one-shot task. `scope-draft.md` is the *what*;
> this file is the *how*. The orchestrating session never executes RED→GREEN work itself (§2.2).
>
> **Go wide (`decisions.md §11b`):** a lane starts when its dependencies are `complete`; a run letter is a
> report point, not a wait.
>
> **Four runs, no planned operator stop.** Run A = C, E0, E1. Run B = E2, E3, E5, E8. Run C = E4, E6. Run D = E7.
> **Amended 2026-12-05:** Run C = E6 only (E6.1 – E6.4 as landed, E6.MC). E4 and E6.5 are moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`).
> ~~Each run starts from a clean session.~~ (Struck by the operator, 2026-12-11: a new Workflow run is enough; no new session per run. Do not copy the struck sentence.) The run stops only for the 7-day rule or the 1.5 rule (§12.2), or for a
> blocker only the operator can clear. Every other open question takes its default from `decisions.md §12` and
> logs it.

## 0. Bundle at a glance

- **Branch:** `tranche-45`, cut from `origin/develop` @ `dbf1b52b66`; it is on origin.
- **Board:** the local file `./kanban.md` (85 rows at authoring, 90 on 2026-12-05 after E4 and E6.5 left; `awk -F'|' '$2 ~ /^ (C|E)[0-9]/' kanban.md | awk 'END{print NR}'`).
- **Cadence:** N/A — dispatch is a live `Workflow` session, not a timer loop.
- **Epics / cards:** 10 (C, E0 – E8) / 85, of which C0 is the lead's.
- **First concrete build value:** `0.45.<run>`, `<run>` = the GitHub run number of the first publish after E7.5
  merges (≥ 177: `gh run list -w publish-tester-release.yml -L 1 --json number -q '.[0].number'` → 176 on
  2026-12-03).

## 1. Pre-launch checklist (C0 runs every item and pastes the output in its receipt)

1. **Board readable.** `test -s docs/stc/stc-45-abilities-feedback/kanban.md && echo KANBAN_OK`.
2. **Branch on origin.** `git ls-remote --heads origin tranche-45 | awk 'END{print NR}'` → 1.
3. **Predecessor merged.** `technical-requirements.md` P-1.
4. **`gh` logged in.** `gh auth status`.
5. **The lead's tree is clean and is not the main checkout.** `git status --porcelain | awk 'END{print NR}'` → 0
   in `.worktrees/tranche-45`. The main checkout is never written (P-7).
6. **Doctrine files.** `test -f docs/governance/no-stub-mvp-doctrine.md && test -f docs/governance/blocker-closure-doctrine.md && echo ok`.
7. **Operator samples, the oracle, PCGen runs.** P-3, P-4, P-5.
8. **Disk.** `df -h /` ≥ 24 G free.
9. **Worktrees.** `git worktree list`: the main checkout, `.worktrees/tranche-45`, and `.worktrees/release-check` only.
10. **Scope accepted.** `scope-draft.md` status line (P-10). **Not accepted = no launch.**

## 2. Orchestration mode

- **Dispatch:** the in-harness `Workflow` tool, from a live session. `kanban.md` is the source of truth for lane,
  dependency, tier, cargo and gate token.
- **Tiering** (`decisions.md §11c`): **Fable (`fable`)** for the lead's session, every merge check, E7.1 and the
  seven cards where a quiet mistake costs most; **Opus 5.5 (`opus`)** for the other implementation cards;
  **Sonnet 5.5 (`sonnet`)** for the well-specified mechanical cards the Tier column names; no Haiku card in this
  bundle (every card may wait on a build). The model is **never omitted** (§2.4 check). Every `*.MC` is `fable`.
- **Concurrency:** eight lanes (`main`, `tests`, `engine`, `gear`, `import`, `editor`, `systems`, `spells`), each serial
  inside, each in its own worktree with its own `CARGO_TARGET_DIR`. Script-held controls, not warnings:
  - **cargo semaphore = 3.** A card with Cargo `1` takes one slot. A card with Cargo `all` takes all three.
    The agent also checks `pgrep -x cargo` inside its turn.
  - **Three single tokens.** `gate` = `scripts/verify.sh`, `scripts/verify-baselines.env`, `.github/workflows/**`.
    `hub` = `apps/desktop/src-tauri/src/character_hub.rs`. `sheet` =
    `apps/desktop/src/characterHub/CharacterSheet.tsx`. A card whose Gate column names a token holds it for its
    whole turn. A card that finds it must edit a hot file without the token returns `declined` naming the token.
  - **Data cards are alone in `data/`.** E2.1, E3.6, E4.1, E4.7, E4.11, E8.3, E8.5 edit `data/` by script; the script dispatches
    no second card that writes `data/` while one runs.

### 2.1 Agent environment — the shared dispatch prefix

Every `agent()` prompt starts with this block, byte-identical except the bound values `<card-id>`, `<lane>`,
`<run id>`. The lead writes the script with this block to `artifacts/cycle_0/workflow.js` at launch.

```text
ENVIRONMENT (STC-45, binding — every rule here applies to you):
- export PATH="$HOME/.cargo/bin:$PATH"
- export RETRO_ACTOR=stc45-<card-id>
- PACKAGE=docs/stc/stc-45-abilities-feedback
- ONE WRITER PER TREE. Your lane's tree is /home/ubuntu/workspace/repos/codex/.worktrees/stc45-<lane>
  (lanes: main, tests, engine, gear, import, editor, systems, spells). If it does not exist, make it from the PUSHED branch:
      git -C /home/ubuntu/workspace/repos/codex fetch origin tranche-45
      git -C /home/ubuntu/workspace/repos/codex worktree add -b stc45/<lane> \
          /home/ubuntu/workspace/repos/codex/.worktrees/stc45-<lane> origin/tranche-45
  Start EVERY command with `cd <your tree> &&`. Never write in /home/ubuntu/workspace/repos/codex itself or in
  another lane's tree.
- export CARGO_TARGET_DIR=/home/ubuntu/cargo-target/stc45-<lane>   # one per lane per source tree; NEVER under
  /tmp; never shared across trees; never $HOME/cargo-target/release-check (the release check's own).
- source scripts/compile-cache.sh   # after the export above: the shared compile cache. `ld.mold` must be on PATH.
- DISK FIRST: `df -h /` before any build; a full sweep needs ~24 G free; if less, stop and report.
- TESTS GO THROUGH THE DOOR: run every test command (a `cargo test`, `npm test`, a smoke run) as
  `scripts/run_tests.sh -- <command>`; `scripts/verify.sh` goes through it unless given `--local`. The door takes a
  free test guest (test-01, test-02) and runs here, under the 3-cargo limit, only when both are held or do not
  answer; it never waits for a guest. The receipt names the host from its result file. `--clean` (a fresh guest)
  is for the merge checks and E7.1 only.
- AT MOST 3 CARGO PROCESSES on the box: before any cargo command, `pgrep -x cargo | awk 'END{print NR}'` must
  print < 3 (process NAME, never `pgrep -f`); else poll every 60 s inside this turn, up to 40 min.
  A TIMING is taken on a sample (one crate or one test program), on a quiet box, and its JSON says `busy`.
- NEVER `git stash`. NEVER `git add -A` (stage explicit paths). NEVER force-push.
  `git status --porcelain` before EVERY write; if it lists a file you did not modify, stop and report.
- TWO CARGO WORKSPACES: the repo root (src/, crates/) and apps/desktop/src-tauri are separate. A test filter
  that matches 0 tests is a FAIL; quote the `N passed` line.
- SOFTWARE ONLY: you do not change `jobs = 6`, the Proxmox host, a VM, or anything outside this repo.
- HOT FILES: you edit apps/desktop/src-tauri/src/character_hub.rs only if your kanban row's Gate column says
  `hub`, and apps/desktop/src/characterHub/CharacterSheet.tsx only if it says `sheet`. Otherwise return `declined`.
- SAMPLES STAY OUT: the files under $HOME/workspace/outbox/codex/samples are read only through CODEX_SAMPLE_DIR.
  You never copy one, name a character from one, or quote one in the repo or a receipt. Receipts carry counts.
- DATA IS EDITED IN PLACE: you never regenerate the corpus. A change to more than 20 files, or to any file under
  data/, is applied by a script from a map file you commit under $PACKAGE/artifacts/; never by hand edits.
- LICENCE STEP: every record you add or change under data/ carries license, pi_field, pi_marker; the book has a
  LICENSE.json; you run the 5th audit ($PACKAGE/acceptance-and-verification.md G-W5).
- SAVED CHARACTERS LOAD: if you change a saved shape, add a test that loads a file written before your change.
- ENGINE ROWS ONLY: a rules number shown on a tab or a printed sheet is an engine explanation row. You do not
  derive one in TypeScript or in a print block. PRINT THE RULE; do not simulate play.
- A TEST ADDS ITS INVENTORY ROW: docs/testing/test-inventory.tsv, then `python3 scripts/test_inventory.py render`
  and `check`. A test is named by what it checks.
- NAMES: no new file, test, function, type, module, string, fixture, data value or script names a package (SD-n,
  sdN_, stc-n, tranche-n) or reads a path under docs/stc/. Comments and docs may.
  `python3 scripts/package_name_guard.py --baseline scripts/package_name_guard_baseline.json` must exit 0.
- FILES YOU OWN IS CLOSED: before your first write, run
      python3 scripts/files_you_own.py <the symbols on your card's `Symbols:` line, or the paths it names> \
          | tee $PACKAGE/artifacts/<epic>/<card-id>/files_you_own.txt
  and `graphify query "<symbol>"` from /home/ubuntu/workspace/repos/codex (read-only) for callers the script does
  not list. A file you write that is outside that list is a fence exit you name in the receipt and log as
  `scripts/retro.py incident`.
- WAITS: a wait on a pid, a file or a run uses `python3 scripts/wait_for.py` (after E0.1 lands). It refuses a
  thing that does not exist and always has a limit.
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
  cd /home/ubuntu/workspace/repos/codex/.worktrees/stc45-<lane> && test -d docs && test -d scripts \
    && test -f docs/stc/stc-45-abilities-feedback/kanban.md \
    && [ "$(git rev-parse --show-toplevel)" != /home/ubuntu/workspace/repos/codex ] \
    && git merge-base --is-ancestor dbf1b52b66 HEAD \
    || { echo 'WRONG BASE'; exit 1; }
```

### 2.2 Execution boundary

The session that launches STC-45 is the orchestrator. §6 runs **inside** dispatched `agent()` calls, never as the
orchestrator's own `Edit`/`Write`/`Bash` on `apps/`, `src/`, `crates/`, `scripts/`, `tests/`, `tools/`, `data/`
or `.github/`. The orchestrator may make read-only investigation calls, edit this package's planning docs, run
git plumbing for them, and record operator replies (any §12 overrule, the E1.7 questions) in `progress.md`. **Dispatch
first, report second.** Never accept a lane's message as evidence: check `git log origin/tranche-45` and the
target files. Before every dispatch: `git reflog --date=iso -3`, `git worktree list`, `git status --porcelain`.

**RED before dispatch:** the lead runs each card's acceptance command on the pre-change tree, requires a failure
or a non-zero exit, and pastes it into the dispatch prompt and `progress.md ## Dispatch log`. The script refuses
to dispatch a card whose recorded RED exited 0.

**After each card returns:** the lead checks the receipt has the rows `closure check`, `RED`, `Does not cover`,
that the kanban row holds a real SHA that is an ancestor of `origin/tranche-45`, that every figure names its
command and its scope, and that `artifacts/<epic>/<card-id>/files_you_own.txt` exists and was written before the
card's first commit.

**The script reads the board at every step** (E0.3; STC-44 retrospective §6 item 4). Before each dispatch wave
(the start, and each time a running card returns) one `sonnet` agent runs `gen_workflow.py --board-json --ref
origin/tranche-45` and returns the board's rows as JSON; the script checks them (schema, ids, tier, lane, cargo,
dependencies) and dispatches from that answer, not from a list written at generation time. Only the card sections
are written in at generation; a row added later (or a section edited later) tells its agent to read its section
itself. Proof: `node artifacts/cycle_0/dry_run.mjs` (from the repo root) adds a row after generation and dispatches
it in a dry run (`args.dryRun`). The lead still regenerates the script before every run (REDs, shards, sections).

### 2.3 Retrospective event logging

`RETRO_ACTOR` is set by the prefix. Events are written as they happen, never batched. Field contract:
`docs/retro/schema.json`; `python3 scripts/retro.py help <type>`.

### 2.4 Creating the Workflow script

Load the `workflow-authoring` skill first. Plain JavaScript. A script has no file access, so the card table (id,
lane, deps, tier, cargo, gate, run, phase) is written into the script from `kanban.md` by a generator the lead
keeps at `artifacts/cycle_0/gen_workflow.py` (since E0.3 the rows are read from the board at run time, §2.2),
and every agent re-checks its dependencies in `kanban.md`.

1. `export const meta = { name: 'abilities-feedback', description, phases }`, one phase per §3 row.
2. Each card is dispatched once the board shows every dependency `complete` (or it returned complete in this run), then takes the cargo semaphore (1 or all 3 slots), then the `gate`
   token. Lanes are serial chains; lanes run concurrently. No `isolation: 'worktree'` (SD-43 run 1: the sandbox
   refuses git on a named lane tree); the lane tree of the prefix is the isolation.
3. **Every `agent()` sets `model`** from the Tier column, on the same line as `agent(`. Check:
   `awk '/agent\(/ && !/model:/' artifacts/cycle_0/workflow.js` prints nothing. `lead` and `operator` rows are
   never dispatched as work.
4. Every prompt = the §2.1 prefix (bound) + §6 verbatim + the card's `epic-breakdown.md` section + its `kanban.md`
   row + the lead's RED output.
5. **A refuted premise stops the chain:** `declined`, `partial` or `blocked-escalated` never reads as success;
   the lane stops at that card; independent lanes continue; dependants are not dispatched.
6. **No operator wait card.** An operator question (E1.7's rule rows, a §12.2 stop) is a block the card writes
   into `progress.md ## Operator questions`; the run finishes what does not depend on it and returns a resume
   receipt. The lead starts a **new** run after the reply.
7. **Populations fan out.** E1.4 (one PCGen run per build), E4.13 (one card per mechanism) and the census cards
   are dispatched as one batch with shards, each shard writing only its own file; a final agent joins them and
   checks the row count. Homogeneous work is one dispatch, not one card per item.
8. Write the run id and script path into `progress.md ## Run handle` the moment the run starts. **Never resume a
   run with parallel lanes;** start a new run with `START=<card>`.
9. Between dispatches: `df -h /` ≥ 24 G free, else stop with a resume receipt.

### 2.5 A dispatched agent is never resumed

One turn; wait for slow work inside it; commit and push before ending, even for a partial result. The
orchestrator checks `git log` and the target files, never the summary.

## 3. Per-epic parallel/sequential map

| Phase / epic | Cards | Parallel? | File-touch set (*new* = created by the card) | Gated on |
|---|---|---|---|---|
| C — package and chores | C0, C1 | C1 after C0 | this package; version files, `docs/stc/current-release.json`, `release-notes.md` (C1) | — |
| E0 — instruments and censuses | E0.1 – E0.10, E0.P, E0.MC | yes: lanes `main`, `import`, `engine` | `scripts/wait_for.py` *new*, `scripts/test_timing.py`, `scripts/book_census.py` *new*, their tests; `scripts/verify-baselines.env` (E0.4, `gate`); `artifacts/cycle_0/**`; `receipts.md`; `artifacts/epic_0/**`; one slow-tier test in `src/rules_core/` (E0.7) | C0 |
| E1 — test set and comparison | E1.1 – E1.7, E1.MC | no (lane `tests`), beside E0 | `scripts/oracle_harness/**`; `crates/codex-ingest/tests/pcg_import_parity.rs`; `apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs`; `tests/fixtures/pcg_characters/**` *new*; `artifacts/epic_1/**` | C0 |
| E2 — counts, adds, picks | E2.1 – E2.10, E2.MC | no (lane `engine`) | `src/rules_core/ability_budget.rs`, `feat_budget.rs`, `sheet_rule.rs`; `crates/codex-ingest/src/pcgen_import/**`, `src/bin/enrich_*`; `data/**` by script (E2.1); `apps/desktop/src-tauri/src/{abilities,character_custom,character_ledger,pf1_adapter}.rs`, `print/blocks/**`; `character_hub.rs` (`hub`); `apps/desktop/src/characterHub/{customModel,abilitySubTabModel,characterProgression}.ts`, `AbilitySubTab.tsx`, `CustomDialog.tsx`, `CustomTab.tsx`; `CharacterSheet.tsx` (`sheet`) | E1.MC |
| E3 — gear and weapons | E3.1 – E3.8, E3.MC | no (lane `gear`) | `character_hub.rs` (`hub`: E3.1, E3.2); `apps/desktop/src/characterHub/GearScreen.tsx`; `src/rules_core/pilot_compute/{damage_total,feat_pillar_and_pool_aggregation,combat}.rs`, `pilot_compute_corpus.rs`; firearm records under `data/sheet_rules/*/equipment/` by script; `weaponsTabModel.ts`; `print/blocks/gear.rs` | E1.MC |
| E5 — one editor | E5.1 – E5.6, E5.MC | no (lane `editor`) | `apps/desktop/src/editor/**`; the four campaign tabs; the text-box files of `decisions.md §8`; `CharacterSheet.tsx` (`sheet`: E5.4); `apps/desktop/package.json`, the lock file; `print/blocks/{core,notes,bio_notes}.rs` (E5.6) | E1.MC |
| E8 — spells | E8.1 – E8.6, E8.MC | no (lane `spells`) | `apps/desktop/src/characterHub/{spellsTabModel,spellsPerDayModel,spellDialogModel,addSpellAffordanceModel}.ts` and their views; `CharacterSheet.tsx` (`sheet`: E8.3); `apps/desktop/src-tauri/src/print/blocks/spells.rs`; spell and equipment records under `data/` by script | E1.MC; E8.4 also E2.6 |
| E4 — the import (moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`); not on the board) | E4.1 – E4.13, E4.MC | no (lane `import`) | `crates/codex-ingest/src/pcg_import/**`; `character_hub.rs` (`hub`: E4.4, E4.12); `pf1_adapter.rs`; `src/rules_core/pilot_compute/**` (class lists, the multiclass fold); `data/rules_tables/**`, `data/sheet_rules/**`, `data/corpus/**` by script; the book places of `technical-design.md §4.3`; `docs/governance/{license-matrix,ogl-pi-blacklist}.md`; `LoadCharacterScreen.tsx`; `feedback/**` | E2.MC, E3.MC |
| E6 — Starfinder (Cyberpunk RED deferred 2026-12-04; E6.5 moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`)) | E6.1 – E6.4, E6.MC | no (lane `systems`), beside E4 | `apps/desktop/src-tauri/src/{abilities,sf_*,cpr_*}.rs`; `src/rules_core/ability_budget.rs`, `src/rules_core/cpr/**`; `StarfinderCharacterSheet.tsx`; `apps/desktop/src/cyberpunkCatalog/**` | E2.MC |
| E7 — closure | E7.1 – E7.5 | no (lane `main`) | `docs/retro/` retrospective *new*; `release-notes.md`; the pointer; `docs/architecture/**`; `receipts.md`; `graphify-out/**`; `references/README.md` | E5.MC, E6.MC, E8.MC (E4.MC moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`); E7.1 no longer waits for it) |

**Shared-file order.** `character_hub.rs`: the `hub` token; in Run B, E2.5 → E2.6 → E2.8 and E3.1 → E3.2 take
turns; in Run C, E4.4 → E4.12 (E4 moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`)). `CharacterSheet.tsx`: the `sheet` token; E2.8, E3.7, E5.4, E8.3. `abilities.rs` and
`ability_budget.rs`: E2 (Run B) before E6 (Run C). `data/`: one writer at a time (§2).

## 4. File-touch verification

The existing paths in §3 and in `technical-design.md` were read on 2026-12-03 at `dbf1b52b66` by four read-only
agents, with `graphify query` / `graphify explain` for callers and `grep` for the rest; each line reference was
opened in the file. Nothing was run. Paths marked *new* are design choices the owning card confirms in its
receipt. Each card's `FILES YOU OWN` is the output of `scripts/files_you_own.py` for its symbols, written before
the first change (the prefix).

## 5. Concurrent-write protocol

```bash
git fetch origin tranche-45 && git rebase origin/tranche-45 && git push origin HEAD:tranche-45
```

Retry up to 5 times on a non-fast-forward; then `CLAIM-EXISTS`, card `blocked-escalated`. Never force-push.
Re-fetch and re-read `kanban.md` and `progress.md` immediately before editing them. Merge-check cards re-verify
on `origin/tranche-45` and merge nothing.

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
6. **Look at your own output.** A screen card: run the app with the `run-desktop` skill, do the action, and quote
   what the screen says; add or update the UI smoke row (`apps/desktop/scripts/ui-smoke/spec.json`, then
   `node scripts/ui-smoke/render-inventory.mjs`). A print card: make the PDF and read the block you changed. A
   census card: run it on the real repo and on its failing fixture, and read both outputs. A data card: read 20
   changed records end to end, chosen at random by a command the receipt quotes. An import card: import the
   committed fixture and read the sheet.
7. **Verify once at the widest scope the change reaches.** A root change: the root suite **and** the desktop
   workspace. A desktop change: the desktop suite. A frontend change: `cd apps/desktop && npm run typecheck && npm
   test`. A script change: its own tests and `bash scripts/verify.sh --quick`. Every MC runs all of them, holding
   all three cargo slots. **Attribute every `test result: FAILED` to its `Running` line** by name. Do not repeat a
   clean gate.
8. **Receipt** to `artifacts/<epic>/<card-id>_cycle_receipt.md` (§7). Update the card's `kanban.md` row and append a
   `progress.md` cycle-log row **in the same commit**. A discovered card is added to `kanban.md`,
   `epic-breakdown.md §0` and the count in `acceptance-and-verification.md` G-CL in that same commit. Unfiltered
   `git status --porcelain` prints nothing afterwards. Push via §5.
   Delete nothing of another lane. When your lane has no card left, delete your `CARGO_TARGET_DIR`.
9. **Report:** status (`complete | partial | blocked-escalated | declined`), SHA, receipt path, audit results,
   RED → GREEN lines, what you read, discoveries, next card.

## 7. Per-cycle receipt schema

Defined once in `receipts.md §2`. Every receipt follows it.

## 8. Self-heal posture

- **Self-healable (fix inline, continue):** a dirty tree from your own lane; a single-token audit hit; a
  `kanban.md`/`progress.md` rebase conflict; a missing output dir; a cargo-slot wait; a count two implementations
  re-derive; a premise the pre-change tree already satisfies (return `declined` with the proof; the lead closes the card).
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
  `.worktrees/release-check` and `$HOME/cargo-target/release-check` are never pruned by a lane.

## 9. Placeholder-resolution checklist

```bash
grep -rn '<[a-z_-]*>' docs/stc/stc-45-abilities-feedback/ --include=*.md
```

Every match must be one of:

- **(a) schema or command tokens** a running card binds: `<card-id>`, `<lane>`, `<sha>`, `<n>`, `<epic>`,
  `<value>`, `<cmd>`, `<log>`, `<pidfile>`, `<type>`, `<file>`, `<card>`, `<path>`, `<list>`, `<text>`, `<slug>`,
  `<description>`, `<command>`, `<epic-start>`, `<stage>`, `<major>`, `<build>`, `<run id>`,
  `<book>`, `<symbol>`, `<class>`, `<level>`, `<sub-tab>`, `<name>`, `<note>`, `<item>`, `<character>`, `<owner>`,
  `<repo>`, `<paths>`, and the words `<textarea` and `<itself>` that are not placeholders;
- **(b) a deferred value with a named resolution point:** `<run>` in `0.45.<run>` → the GitHub run number of the
  first publish after E7.5 merges (§0); `<slug>` in `tests/fixtures/pcg_characters/<slug>/` → E1.4's build rows;
- **(c)** anything else is a defect fixed before launch.

C0 runs the gate and pastes the full output in its receipt.

## 10. Epic wrap-up (after every epic; the epic's MC card does it)

1. `python3 scripts/retro.py summary --since <epic-start> --json`; fold the counts and any key that fired more
   than once into the MC receipt; a key firing more than twice gets a non-zero-exit check in the next card that
   touches the area (`AGENTS.md` rule 8).
2. The MC writes the **Epic report** block in `progress.md` (what landed, the timing table so far, retro counts).
3. Sweep this epic's lane tree only if the lane has no card left.
4. No PR.
5. **E1.MC closes Run A, E2.MC + E3.MC + E5.MC + E8.MC close Run B, E4.MC + E6.MC close Run C.** (Since 2026-12-05: E6.MC alone closes Run C; E4.MC is moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`).) The last MC of a run
   writes the run report and the re-measured projection of the next run into `artifacts/epic_0/run-plan.md`. A
   projection past 7 days stops before the next run (§12.2).

## 11. Bundle closure epilogue (fires once, as E7; the order is binding)

1. **Final-acceptance scan (E7.1).** Every gate in `acceptance-and-verification.md` holds and every `kanban.md`
   row other than E7.1 – E7.5 is `complete`. G-E4 and DoD rows 7 – 12 are not part of the scan: moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`). **A filed blocker does not satisfy the scan**; nor does `partial`,
   `in-progress`, `todo`, `blocked-escalated`, or a `complete` row with part of its criterion deferred. The scan
   runs `bash scripts/verify.sh --release` (the widest verify) and the UI smoke rows this package added. **If anything is short, the cycle stops here:** no
   retrospective, no sweep, **no PR**; report what is short with the command that shows it.
2. **Retrospective (E7.1).** `python3 scripts/retro.py summary --since 2026-12-03 --json` → write
   `docs/retro/abilities-feedback-retrospective.md` (raw tally, what the data says, what worked, what did not,
   changes for the next bundle, not covered). It holds the difference count at E1.7 and at closure, per
   mechanism, and E0.5's book census totals for STC-47. **Cite it from `references/README.md` in the same commit.**
3. **Sweep (E7.1).** Every `stc45-*` worktree and `stc45/*` branch except `stc45-main`; their
   `CARGO_TARGET_DIR`s; found vs removed counts; never `test`, `update-index`, a `locked` tree, another bundle's
   tree, or the release check's tree and build folder.
4. **Release notes + pointer (E7.2).** Final `release-notes.md` (the `STC-45 INTERIM NOTES` sentinel gone); every
   figure with its command; the pointer at `docs/stc/current-release.json` names this package's notes;
   `python3 tools/release/resolve_release_notes.py --repo-root .` prints that path; the tranche-notes validator
   passes on it.
5. **Architecture docs (E7.3).** The architecture truth-up tool with `--integration-target develop --receipts-md
   docs/stc/stc-45-abilities-feedback/receipts.md --bundle STC-45`; if it maps 0 docs, hand-map from
   `git diff --name-status origin/develop...HEAD` and append a second receipt; then an Opus claims critic over
   every added line. `docs/architecture/` pages that describe the import, the corpus ingest (the book path), the
   abilities and custom grants, the print pipeline and the editor are in scope.
6. **Graphify (E7.4), last, against the final repo state.** Precondition: unfiltered `git status --porcelain`
   prints nothing and `git rev-parse HEAD` = `git rev-parse origin/tranche-45`. **Never `--force`, never
   `graphify update`.** Node-count guard exit 1 → file the receipt and stop.
7. **PR LAST (E7.5).** Re-run step 1's scan with the exemption narrowed to E7.5; commit E7.5's row;
   `gh pr create --base develop --head tranche-45`; wait inside the turn on `gh pr checks <n> --watch`, under `scripts/wait_for.py` with a limit.
8. **Merge and watch (E7.5; operator ruling 2026-11-20).** When every check is green, the lead merges
   `tranche-45 → develop` (`gh pr merge <n> --merge`), then watches the `develop` run of
   `publish-tester-release.yml` to green on all three OSes. A red publish is a blocker on the bundle. The operator
   gates `develop → test` and `test → main`; the run never opens or merges those.
9. Stop.

## 12. Standing rules

### 12.1 Carried rules (SD-36 … STC-44)

| Rule | Statement | Checked by |
|---|---|---|
| Merge checks are on the top tier | every `*.MC` row's Tier is `fable` | `awk -F'\|' '$2 ~ /MC/ && $4 !~ /fable/' kanban.md` prints nothing |
| The script reads the board | dispatch only when every `Depends on` is `complete` | the prefix; the script's board read before each wave (E0.3) |
| Never resume a parallel script | new run with `START=<card>` | `progress.md ## Run handle` |
| Zero tests is a fail | receipts quote the `N passed` line | MC review |
| RED before dispatch | exit 0 refuses dispatch | `progress.md ## Dispatch log` holds one RED per dispatched card |
| Name the population | every "Does not cover" names the population and its denominator | MC review |
| Re-count at discovery | a discovered card updates the three count lines in one commit | G-CL's row count |
| Batch big | a homogeneous population is one dispatch with shards, not one card per item | §2.4 item 7 |
| Tests named by what they check | no package or card id in a test or file name | `scripts/package_name_guard.py` |
| A new test adds its inventory row | `docs/testing/test-inventory.tsv` | `python3 scripts/test_inventory.py check` |
| Look it up before asking | a question to the operator names what `grep` and `graphify query` found | `progress.md ## Operator questions` |
| One verify per wave | do not repeat a clean gate | §6 step 7 |

### 12.2 Changes carried from STC-44's retrospective (§6 and §8 there; operator, 2026-12-03: all kept)

| # | Change | Where STC-45 builds or applies it |
|---|---|---|
| 1 | `scripts/files_you_own.py` runs in the dispatch prefix, before the agent's first command | the prefix (§2.1); E0.3 |
| 2 | `test_timing.py` marks a run `busy` | E0.2 |
| 3 | Price a card by class, not by file | E1.7 groups differences by mechanism; E4.13 has one card per mechanism; E0.5, E0.6, E0.9 count per kind |
| 4 | The script reads `kanban.md` at each step | E0.3 |
| 5 | A receipt's figure names its command and scope | `receipts.md §2`; E0.3 |
| 6 | One baseline at the start, one full run at the end; samples between | **Rule:** the full suites run at E0.4, at each run's last MC, and at E7.1. Between them a card verifies at the widest scope its change reaches (§6 step 7), not the whole repo |
| 7 | One wait helper with an existence check and a limit | E0.1; the prefix |
| — | The six stale baseline values | E0.4 |
| — | **The 7-day rule and the 1.5 rule (binding on this run):** when a ruling or a discovery multiplies a population by more than 1.5 times a figure in `artifacts/epic_0/run-plan.md`, or a projection passes 7 days, the lead stops dispatch, re-measures, rewrites `run-plan.md` with a date, and files the question in `progress.md`; dispatch resumes on the operator's reply | E0.P; §10 item 5 |

### 12.3 Per-cycle and measurement rules

TDD with the failing line quoted; clean tree at every commit; every figure with its command and denominator (awk
or Python, never `grep -o`); every proof states what it does not cover; a recurring incident key gets a control,
not a warning; widest build scope; a timing is taken on a quiet box and says cold or warm.

## Cross-references

- The chassis `templates/workflow-instruction-template.md` (source); `../../governance/workflow-instruction-template.md`.
- `../../governance/blocker-closure-doctrine.md`, `../../governance/deferral-revisit-doctrine.md`,
  `../../governance/no-stub-mvp-doctrine.md`.
- `../stc-44-test-and-package-hygiene/workflow-instruction.md` (shape),
  `../../retro/test-and-package-hygiene-retrospective.md`.
