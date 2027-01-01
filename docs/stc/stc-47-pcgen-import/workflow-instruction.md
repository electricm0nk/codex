---
canonical: true
owner: operator
bundle_id: STC-47
slug: pcgen-import
canonical_branch: tranche-47
target_version: 0.47.0
artifact_type: workflow-instruction
authored_from: the chassis `templates/workflow-instruction-template.md` (procedure not forked); STC-46's rendering as the shape reference
date: 2026-12-06
status: authored, not launched — launch waits for the operator's go in `progress.md ## Operator replies`
---

# STC-47 Workflow Instruction — The PCGen Import

> ## OPERATING METHOD — REQUIRED FOR THIS BUNDLE
>
> **This bundle runs as `Workflow`-tool scripts, started from a live local session on this VM that has ultracode
> on.** It is not a cloud session, not an agent team, not `/loop /batch`, and not a one-shot task. `scope-draft.md`
> is the *what*; this file is the *how*. The lead session never does RED→GREEN work itself (§2.2).
>
> **Go wide.** Every wave of work is one Workflow script. Inside it each card moves through its own pipeline, with
> no barrier between cards. Read-only agents fan out to 16 at a time. Code-writing cards fan out to one per lane.
> Builds do not fan out: the box holds 3 cargo processes and each of the two test guests holds one run (§2, "The
> width rule"). Nobody "fixes" that by raising a number.
>
> **Four runs.** Run A = C0, C1, E0. Run B = E4.1 – E4.12, E5, E6, and E4.13a, E4.13n2, E4.13n3, E4.13n4. Run C = the
> rest of E4.13, then E4.MC. Run D = E7. A run letter is a report point, not a wait: a card starts when its
> dependencies are `complete`. Each run starts from a clean lead session. The run stops only for the 7-day rule or
> the 1.5 rule (§12.2), or for a blocker only the operator can clear. Every other open question takes its default
> from `decisions.md §3` and logs it; `§7` holds the operator's answers of 2026-12-06.

## 0. Bundle at a glance

- **Branch:** `tranche-47`, on origin (`git ls-remote --heads origin tranche-47 | awk 'END{print NR}'` → 1, at
  `b7de7a56a5`, on 2026-12-06). It holds `origin/develop` `354fa5e310` plus one commit
  (`git log --oneline origin/develop..origin/tranche-47 | awk 'END{print NR}'` → 1).
- **Board:** the local file `./kanban.md` (58 rows:
  `awk -F'|' '$2 ~ /^ (C|E)[0-9]/' kanban.md | awk 'END{print NR}'`; the same count from the planner's handoff:
  `python3 -I -c "import json,sys;print(len(json.load(open(sys.argv[1]))['cards']))" spine.json` → 58).
- **Cadence:** N/A — dispatch is a live `Workflow` session, not a timer loop.
- **Epics / cards:** 6 (C, E0, E4, E5, E6, E7) / 58, of which C0 is the lead's and 57 are dispatched.
- **Lanes / tokens:** 17 lanes; 11 tokens, 9 held for a whole card and 2 held for a fold
  (`python3 -I -c "import json,sys;s=json.load(open(sys.argv[1]));t=s['tokens'].values();print(len(s['lanes']),len(s['tokens']),sum(x['hold']=='card' for x in t),sum(x['hold']=='fold' for x in t))" spine.json`
  → `17 11 9 2`).
- **First concrete build value:** `0.47.<run>`, `<run>` = the GitHub run number of the first publish after E7.5
  merges (> 179: `gh run list -w publish-tester-release.yml -L 1 --json number -q '.[0].number'` → 179 on
  2026-12-06).
- **No second repo.** The PCGen checkout is read only, through `$PCGEN_CORPUS_ROOT` and `$PCGEN_REPO_DIR`.
- **The other package.** STC-46 runs at the same time, on the same box, with the same 3 cargo processes and the
  same two test guests. `decisions.md §8` holds the shared files and the rule for each.

## 1. Pre-launch checklist (C0 runs every item and pastes the output in its receipt)

1. **Board readable.** `test -s docs/stc/stc-47-pcgen-import/kanban.md && echo KANBAN_OK`.
2. **The operator's go.** `awk '/^## Operator replies/{f=1} f' docs/stc/stc-47-pcgen-import/progress.md` holds the go
   (`scope-draft.md §7`). **No go = no launch.** The instruction to build the package is not the go.
3. **Ultracode is on.** The lead session shows the system line that confirms it; C0 quotes that line. No line = no
   launch: the lead asks the operator to turn it on.
4. **Branch and base.** `git fetch origin && test "$(git rev-parse HEAD)" = "$(git rev-parse origin/tranche-47)" && echo AT_ORIGIN`;
   `git merge-base --is-ancestor 1d418a5b46 origin/develop && echo RUN0_IN_DEVELOP` (STC-46's Run 0; exit 0 on
   2026-12-06); `git merge-base --is-ancestor origin/develop HEAD && echo HAS_DEVELOP`. If the last one fails, the
   lead brings `origin/develop` in with `git merge origin/develop` and pushes. A pushed branch is never rebased:
   that needs a force push.
5. **`gh` logged in.** `gh auth status`.
6. **The lead's tree is clean and is not the main checkout.** Unfiltered `git status --porcelain | awk 'END{print NR}'`
   → 0 in `.worktrees/tranche-47`. The main checkout is never written.
7. **Doctrine files.** `test -f docs/governance/no-stub-mvp-doctrine.md && test -f docs/governance/blocker-closure-doctrine.md && echo ok`.
8. **STC-46's shared list.** `decisions.md §8.4`: STC-46's list names `print/**` and `spec.json`, or the operator
   ruled; one of the two is in `progress.md`. Then the fence:
   `git diff --name-only origin/develop...origin/tranche-46 | awk '/^data\//{n++} END{print n+0, NR}'` (→ `0 198` at
   `origin/tranche-46` `e3b1a6243a` on 2026-12-06: 0 paths under `data/` of 198 changed paths; run again at
   `origin/tranche-46` `20e3962f84` on 2026-12-06, after `git fetch origin`: still `0 198`). A path there that
   §3 names and `decisions.md §8.2` does not: C0 stops and asks.
9. **The oracle is at the pin.** `bash scripts/verify.sh --local --only preflight-oracle`. Then one run of the same
   stage through the door, `scripts/run_tests.sh -- bash scripts/verify.sh --local --only preflight-oracle`, and C0
   reads the result file's `host`: this shows whether a guest holds the oracle. Not known at authoring. If a guest
   does not, every oracle run is local-only and C0 adds that line to the prefix (§2.1). The local run writes one derived
   event to `docs/retro/events/tranche-47.jsonl`; the lead commits that file before item 6 is read, so item 6 can print 0.
10. **Samples and the operator's file.** C0 records whether `CODEX_SAMPLE_DIR` and `CODEX_OPERATOR_PCG` are set.
    Unset is said, never a silent pass. No sample name is printed.
11. **Test lanes.** `scripts/run_tests.sh --usage`; then `scripts/run_tests.sh -- true` and
    `RUN_TESTS_GUESTS= scripts/run_tests.sh -- true`, and C0 reads each result file's `host` and `reason`. The
    second form is how a card forces a local run (§2.1); it was read from the script
    (`sed -n 38,39p scripts/run_tests.sh`), not run, at authoring.
12. **Disk and load.** `df -h / | tail -1` ≥ 24 G free (1.2T free on 2026-12-06);
    `pgrep -x cargo | awk 'END{print NR}'` (0 at authoring).
13. **Worktrees.** `git worktree list`: no `stc47-*` tree yet. Every other tree is named in the receipt and never
    touched (11 lines on 2026-12-06: `git worktree list | awk 'END{print NR}'`; three `stc46-*` lane trees are live).
14. **The other lead session.** `ListAgents` shows the STC-46 lead session. Its id is in the operator's instruction
    of 2026-12-06, not in this repo. The lead sends it the request of `decisions.md §8.4` and the pointer rule of
    D-19 before the first code wave.
15. **RED before dispatch.** `python3 -I docs/stc/stc-47-pcgen-import/artifacts/cycle_0/run_reds.py` runs every row
    of `red_checks.tsv`; each prints a non-zero exit. A row that exits 0 is a card the script refuses (§2.2).
16. **The script's own checks.** The five commands of §2.4 rule 9 print nothing, and the dry run prints its
    `complete` line.
17. **Placeholders.** The gate of §9, full output.

## 2. Orchestration mode

### The lead and the wave

- **Dispatch:** the in-harness `Workflow` tool, from the lead's live session, with ultracode on. `kanban.md` is the
  source of truth for tier, dependency, lane, cargo and tokens. `spine.json` is the planner's handoff it was built
  from.
- **Every wave of work is one Workflow script run.** A wave takes the card ids the lead names. It holds every card
  that can start now and every card that can start when a card of the same wave is `complete`. Inside the wave each
  card runs the pipeline below. A card never waits for a card it does not depend on.
- **The lead never edits shipping code and never runs a card inline** (§2.2). Between waves the lead does four
  things, in this order: it checks the results on `origin/tranche-47` (§2.2); it updates the planning docs (a
  discovered card, a lead's note, `progress.md`); it runs the RED of each next card; it dispatches the next wave.
  **Dispatch first, report second.** A report to the operator describes a wave that is already running.
- **More than one wave may be live.** A read-only wave (re-derives, receipt reviews, a re-plan) runs beside a code
  wave and has its own 16. A stopped card that the lead sends again runs as a second code wave beside the first.
  The lock folders of §2.1 keep two code waves apart: each lane, each card-held token, each of the five build slots
  and the merge is one folder, so every limit of the width rule holds across all live runs, not per run.
- **Re-plans run on `fable`.** A card that returns `partial` after its retries, or `declined`, goes to one read-only
  `fable` agent. It reads the card's handoff folder and writes `replan.md` there. The lead reads it, writes the
  note, and sends the card again.

### The card pipeline

`pipeline()` runs each card through these stages. There is no barrier between cards: card A can be in stage 5
while card B is in stage 1.

| # | Stage | Model | Runs when | Holds | Writes |
|---|---|---|---|---|---|
| 1 | **Scout refresh** at `origin/tranche-47`. The STC-45 scout plans (`../stc-45-abilities-feedback/artifacts/epic_4/scout/`) are leads, not evidence. E4.13o, E4.13p and E4.13q have none: this stage writes their first plan | `sonnet` | the card's dependencies are `complete` | nothing | `scout.md` in the handoff folder |
| 2 | **Plan**, for the five cards whose board row names a plan tier (E4.4, E4.10, E5.1, E4.13n1, E4.13l2) | `fable` | after stage 1 | nothing | `plan.md` in the handoff folder |
| 3 | **Build: RED, then GREEN** (§6), in the lane's own worktree | the card's Tier: `opus`; `sonnet` only for the cards the board marks mechanical | the lane is free, the card's tokens are free, a build slot is free | the lane, the card-held tokens, one build slot | the lane tree; pushes `stc47/<card-id>` |
| 4 | **Refute**: two verifiers with different lenses, at the same time, each told to refute | `opus` | after stage 3 | nothing | `verify-criterion.json`, `verify-damage.json` in the handoff folder |
| 4b | **Fix**, when a lens refutes; then both lenses run again | the card's Tier | a build slot is free | the lane and tokens (still held) | the lane tree |
| 5 | **Fold**, for a card with `diff` or `sfcensus`: rebase, run the instrument once, write the token's files | `sonnet` | the merge lock is free | the merge lock, one build slot | the token's files |
| 6 | **Close**: receipt check, inventory row, board row, retro files. Never a wait on a long run, never a verify | `haiku` | after stage 5 | the merge lock | the package rows |
| 7 | **Merge** to `tranche-47` by §5, as the last act of stage 6. One card at a time | `haiku` | — | the merge lock | `origin/tranche-47` |

- The seven `fable` cards (E0.MC, E5.MC, E6.MC, E4.13, E4.MC, E7.1, E7.5) are checks themselves. They run stages 3,
  6 and 7 only: no scout and no refuters. The lead reads their receipts (§2.2). Epic merge checks run on `fable`.
- **E7.4 and E7.5 have no stage 6 and no stage 7.** A close commit after graphify ran, or after the merge to
  `develop`, would change the tree that those steps read. Their own build writes the card's board row and its
  `progress.md` row and pushes to `tranche-47` by §5, in the order of §11 steps 6 to 8. E7.4 still gets its two
  refuters; E7.5 is a `fable` card and gets none.
- The two lenses. **criterion:** the acceptance criterion, RED, GREEN, the population and every figure of the
  receipt, each one derived again by its command. **damage:** what the change breaks or fakes: a twin surface that
  did not move, a saved shape, another game system, a test made weaker, a stub, a write outside the card's files, a
  guarded name. A claim the verifier cannot check is refuted.
- A stage that does not return `complete` stops its card there. The card's dependants are not dispatched. Cards
  that do not depend on it go on.

### The width rule

| What | Limit | Source | Why nobody raises it |
|---|---|---|---|
| Read-only agents (scouts, plans, re-derives, reviewers, verifiers, doc authors) | 16 `agent()` calls at a time in one Workflow run; more calls queue | the Workflow tool's own limit (the `workflow-authoring` skill) | it is the harness, not a setting. Code agents of the same run count in the 16 |
| Code-writing cards | one per lane: 17 lanes. One holder per token: 11 tokens | `spine.json` `lanes` and `tokens`; `kanban.md` | two writers on one file lose work. The lanes are file-disjoint outside the tokens |
| Local cargo processes | 3 on the whole box, shared with STC-46 | `RUN_TESTS_MAX_CARGO` (`sed -n 42p scripts/run_tests.sh`); `decisions.md` D-20 | the VM ran out of memory under a wider build and was stopped (`../../retro/sd36-retrospective.md`, lessons 10 and 19: 2026-09-23 and 2026-09-26) |
| Runs on a test guest | 1 per guest; 2 guests (`test-01`, `test-02`) | the door's lock folder per guest (`sed -n 141,163p scripts/run_tests.sh`) | a guest has 4 CPUs (`../stc-46-rule-packs/technical-requirements.md` P-11; not probed at authoring) |
| Test runs at one time | 5 = 3 + 2 | the two rows above | it is a sum, not a setting |
| Jobs inside one cargo process | 6 | `awk '/^jobs/' .cargo/config.toml` → `jobs = 6` | no card passes `-j` or sets `CARGO_BUILD_JOBS` |
| Folds and merges | 1 at a time | the merge lock; the `diff` token | the two lists and the count are one file set, and the count is a measurement only at one commit |
| Disk | 24 G free before a build and between waves | §2.1 | a full disk looks like a compiler fault |

**What limits width, in plain words.** Agent count is not the limit. Reading is never the limit. The limit is the
build: a card whose Cargo column is not `none` needs a build slot, and there are five. Three are this box's cargo
processes, and STC-46 spends from the same three. Two are the test guests, one run each. The script holds five
slots as a ceiling, and each slot is also a lock folder (`build-1` to `build-5`, §2.1), so the five is the ceiling
of all live STC-47 runs together; the door (`scripts/run_tests.sh`) decides who runs where. It tries `test-01`, then `test-02`,
and runs here when both are held or do not answer. **It never waits for a guest.** The second limit is the fold:
28 cards hold `diff` and 4 hold `sfcensus`
(`python3 -I -c "import json,sys;c=json.load(open(sys.argv[1]))['cards'];print(sum('diff' in x['tokens'] for x in c),sum('sfcensus' in x['tokens'] for x in c))" spine.json`
→ `28 4`), and a `diff` fold is one full comparison run (the desktop comparison took 1,467 s and 1,678 s at STC-45
E1.7: `grep 'finished in' docs/stc/stc-45-abilities-feedback/artifacts/epic_1/e1.7/gates.txt`; not run again here).
So a wave is wide where it reads and plans, one card per lane where it writes, and five at most where it builds,
counted across all live runs.
More agents on the build do not make it faster; they make the box stop. E0.P may narrow this plan with
measurements. It may not widen it (`decisions.md §5.10`).

### Isolation

- **One writer per tree.** A lane is one worktree, `.worktrees/stc47-<lane>`, on branch `stc47/<lane>`, made from
  the pushed `origin/tranche-47`. A lane runs one card at a time, and a card's stages write one at a time, so the
  tree has one writer. The spine and `decisions.md` D-1 name the tree by lane, not by card: the build folder stays
  warm from one card of a lane to the next.
- **Lane `main` is the one exception: its tree is the lead's tree,** `.worktrees/tranche-47`
  (`epic-breakdown.md`, E7). No `stc47-main` tree and no `stc47/main` branch ever exist, so DoD row 12's gate
  counts every `stc47-` tree and every `stc47/` branch, with no exclusion, and E7.1 can pass it. A `main` card
  works there on a detached HEAD (§6 step 1), so the local branch `tranche-47` never holds a card's unmerged
  commits. The lock folder `lane-main` keeps the one-writer rule between a `main` card and the lead: the lead takes
  it for each of its own commits (§5).
- **The base check exits non-zero on a wrong base** (the prefix's first command). It is a control, not a warning.
- **One `CARGO_TARGET_DIR` per lane per source tree:** `/home/ubuntu/cargo-target/stc47-<lane>`. Never under
  `/tmp`. Never shared between two trees. Never the release check's. Deleted when the lane has no card left.
- **Never `git stash`.** To read a base file, use `git show origin/tranche-47:<path>`.
- **A card's unmerged commits are on origin** as `stc47/<card-id>` from its build to its merge (§5). A card that
  stops before its merge leaves them there; the lane's next card starts at the branch tip, not on top of them (§6
  step 1).
- **Read-only stages have no tree.** They read `origin/tranche-47` and `origin/stc47/<card-id>` through `git show`
  and `git grep` and write only in the handoff folder.
- **Token files are written by one card at a time.** A card whose board row is marked as a hub card holds its
  tokens from stage 3 until its merge returns. Among the cards that wait for one token, `spine.json`
  `token_priority` decides, then board order.
- **Appended files are not tokens** (`decisions.md §5.8`): a card adds its own row or line in its closing commit; a
  rebase keeps both rows; a rendered twin is made again, never merged by hand.

### Tiering (`decisions.md §5.4`)

The model is **never omitted**. Every `agent()` call names it on the same line (§2.4 rule 3).

| Model | Work | Count |
|---|---|---|
| `fable` | every merge check (`*.MC`), E4.13 (the parent gate), E7.1, E7.5; the plan stage of five cards; every re-plan. `opus` once Fable is retired | 7 cards |
| `opus` | implementation and debugging; the two refuters of every `opus` or `sonnet` card | 43 cards |
| `sonnet` | mechanical cards (C1, E0.1, E0.2, E6.4b, E4.13n5, E7.2, E7.4); every scout refresh; every fold; every wait on a long run | 7 cards |
| `haiku` | the board read; the close stage (receipt check, inventory render and check, board row, retro files, the push). Never a wait on a long run. Never a verify. Never a version or config change | no card |
| `lead` | C0. Never dispatched | 1 card |

Two rules here. (1) Every `opus` or `sonnet` card gets two refuters, with different lenses, the four that are not
code cards (E0.P, E7.2, E7.3, E7.4) included: their figures and claims are checked the same way, and E7.3's claims
critic is the criterion refuter (§11 step 5). (2) `haiku` does the board read and the close stage: each is a fixed
command or a fixed list, the script checks the board read against its own generated list (§2.2), and neither waits
on a long run or verifies code. `spine.json` `conventions` (`review`, `housekeeping`) and `decisions.md §5.4` say
the same.

Counts: `python3 -I -c "import json,sys,collections as k;print(k.Counter(x['tier'] for x in json.load(open(sys.argv[1]))['cards']))" spine.json`
→ opus 43, sonnet 7, fable 7, lead 1, of 58. The same from the board:
`awk -F'|' '$2 ~ /^ (C|E)[0-9]/{n[$4]++} END{for(k in n) print n[k], k}' kanban.md`.

### Lessons carried as mechanisms

Each row is a control with a check. None is a warning.

| Lesson (when) | Mechanism in this bundle | Check |
|---|---|---|
| A payload cut between agents dropped 6 of 15 findings (2026-09-21) | Agents hand work over as files in the handoff folder. A return value holds paths and counts. The fix agent returns how many points it read; the script compares that with the verifiers' count and stops the card on a difference | §2.4 rule 9, command 2; `pointsRead` in the skeleton |
| One agent got a 10-hour batch and declined all of it (2026-09-21) | E0.P prices every card. A card whose price passes 4 agent-hours of work that differs in kind is split into steps in `artifacts/epic_0/run-plan.md` before dispatch, each step with its own commit | E0.P's receipt |
| Slow drip: 2 to 5 units per cycle (2026-09-06) | A card with one repeated shape of work takes its whole population in one dispatch (`artifacts/epic_0/e0.3/populations.tsv`). A `partial` card is sent again with its whole remainder. The fold runs once, after the card's last write | the population line of the receipt (§7) |
| A missing `model` ran six lanes on the lead's model (2026-08-19) | `model` is on the `agent(` line; the script throws on a Tier outside its list | §2.4 rule 9, command 1 |
| A declined criterion passed behind a green gate (2026-09-20) | The build and fix schemas hold `declined`. Any entry stops the card. After a fix both lenses run again; a green test run alone never clears a refuted point. A verifier that does not return is not a pass | the skeleton's `refute` stage |
| One `incomplete` card skipped every card behind it, unseen (2026-08-14) | A `partial` build is sent again up to `retries` times in the same wave. The wave's last line names every card that is not `complete`. A merge check waits for its gate inside its turn. No version or config card runs on `haiku` | the wave's last `log()` line |
| A Haiku agent returned `green:false` with no failure while the gate still ran (2026-09-28) | `haiku` has two jobs, the board read and the close stage, and neither runs cargo. A wait on a long run is `sonnet` or higher. A result of "not green, nothing failing" means "not finished": the script sends the wait again | §2.4 rule 9, command 4 |
| A 10-minute tool limit cut a 69-row suite at row 47 and it read as final (2026-09-18) | LONG RUNS in the prefix: a not-run row for every planned row first, then `nohup`, a pid file and `scripts/wait_for.py`. A result counts only with the log's last line (`EXIT=`). The close stage compares rows in the results with rows in the plan | the close stage's check 3 (§6.1) |
| Waits watched the wrong thing or had no limit (2026-12-03) | Every wait, the lead's too, is `python3 scripts/wait_for.py`: it refuses a target that does not exist (exit 2) and stops at its limit (exit 3) | no `while` loop on a pid in a prompt |
| An interrupt killed a background workflow without a notice; a second launch then ran beside a live run (2026-07-22, 2026-11-15) | The run id and script path go in `progress.md ## Run handle` at the start. Before a second launch the lead proves the first run dead (§2.4 rule 8). Lanes, tokens, build slots and the merge are lock folders too, so two live runs cannot hold the same one | `ls /home/ubuntu/cargo-target/stc47-locks` |
| The VM ran out of memory in a full test pass; the scratch folder was on tmpfs and was lost (2026-09-23) | The door holds the box at 3 cargo processes. The handoff folder is on disk, not under `/tmp`. After a crash: `git status` in every lane tree, never a reset; only prompts of agents that did not finish are changed; resume by run id (§2.4 rule 8) | §2.4 rule 8 |
| A directory-wide territory made an agent revert finished work (2026-08-07) | A card's territory is a file list: `files_you_own.txt`, closed by script before the first write, plus the files of its tokens. A needed file outside it: commit what is done, return `declined` naming the file; the lead moves the fence and tells both cards in their notes. Nobody reverts finished work | the receipt's closure-check row |
| A clean gate was run again and again (2026-09-06, flagged 5 times) | The build stage runs one pass at the widest scope after its last write and records the SHA in `verify.json`. Refuters run no cargo. The close stage asks for a second pass only when a code file changed after that SHA | the close stage's check 2 (§6.1) |

### 2.1 Agent environment — the shared dispatch prefix

Every `agent()` prompt starts with this block, byte-identical except the bound values `<card-id>`, `<card>`,
`<epic>`, `<lane>`, `<tree>`, `<switch>`, `<stage>` and `<run id>`. The script binds the same values in the stage
text of §6 and §6.1. `<base>` is bound once, by C0. The lead writes the script with this block to
`artifacts/cycle_0/workflow.js` at launch.

| Bound value | What the script writes |
|---|---|
| `<card-id>` | the card id in lower case (`e4.13a`). Every folder, branch, lock and actor name uses this form |
| `<card>` | the card id as the board writes it (`E4.13a`). Only the receipt file name uses this form: `<card>_cycle_receipt.md` |
| `<epic>` | the card's artifact folder: `cycle_0` for C0 and C1, `epic_<n>` for a card `E<n>.*` (`epic_4` for E4.13a) |
| `<lane>` | the Lane column of the board row |
| `<tree>` | `/home/ubuntu/workspace/repos/codex/.worktrees/stc47-<lane>`; for lane `main`, the lead's tree `/home/ubuntu/workspace/repos/codex/.worktrees/tranche-47` |
| `<switch>` | `git switch -C stc47/<lane>`; for lane `main`, `git switch --detach` |
| `<stage>`, `<run id>` | the stage name; the run tag of `progress.md ## Run handle` |

```text
ENVIRONMENT (STC-47, binding — every rule here applies to you):
- export PATH="$HOME/.cargo/bin:$PATH"
- export RETRO_ACTOR=stc47-<card-id>-<stage>
- export RUN_DESKTOP_AGENT=stc47-<card-id>-<run id>
- PACKAGE=docs/stc/stc-47-pcgen-import
- HAND=/home/ubuntu/cargo-target/stc47-handoff/<run id>/<card-id> ; mkdir -p "$HAND/logs"
  This is your card's handoff folder: on disk, outside every git tree. Agents pass work to each other as FILES
  here, never as text in a return value. Your return value holds paths and counts. Read every file a prompt names,
  whole.
- YOUR STAGE is <stage>. The stages `board`, `scout`, `plan`, `refute-criterion` and `refute-damage` are READ-ONLY:
  you write in no git tree, you make no tree, you take no lock, you run no cargo command, you write only under
  $HAND, and you set
  `export RETRO_EVENTS_DIR="$HAND/retro"` before any scripts/retro.py call. You read the code with
  `git -C /home/ubuntu/workspace/repos/codex fetch origin tranche-47`, then `git grep <pattern> origin/tranche-47 -- <paths>`
  and `git show origin/tranche-47:<path>`; a card's own commits are on `origin/stc47/<card-id>`. Write down the
  SHA you read. The stages `build`, `fix`, `fold` and `close` write in the lane tree below, one at a time.
- ONE WRITER PER TREE. Your lane is <lane> and your lane's tree is <tree>
  (lanes: main, inst-a, inst-b, cmp, spells, mix, hubimport, ingest, names, books, monster, sf-sheet, sf-drone,
  skills, traits, engine, builds). Lane `main` has no tree of its own: its tree is the lead's tree,
  .worktrees/tranche-47, which always exists, and a `main` card works there on a detached HEAD. NEVER make a tree
  named stc47-main or a branch named stc47/main. Any other lane: if the tree does not exist, make it from the
  PUSHED branch:
      git -C /home/ubuntu/workspace/repos/codex fetch origin tranche-47
      git -C /home/ubuntu/workspace/repos/codex worktree add -b stc47/<lane> <tree> origin/tranche-47
  (if the branch stc47/<lane> exists and its tree does not: the same command without `-b stc47/<lane>`, with
  `stc47/<lane>` in place of `origin/tranche-47`). Start EVERY command with `cd <tree> &&`. Never write in
  /home/ubuntu/workspace/repos/codex itself, in another lane's tree, in the lead's tree unless your lane is `main`,
  or in any tree of another package (stc46-*).
- LOCKS ACROSS RUNS (a control, not advice): another run may be live. BEFORE your first write, take your lane and
  each card-held token of your row (hub, adapter, sheet, map, classcore, data, print, builds, gate) with:
  mkdir -p /home/ubuntu/cargo-target/stc47-locks &&
  mkdir /home/ubuntu/cargo-target/stc47-locks/<name>.lock &&
  echo "<card-id> <run id>" > /home/ubuntu/cargo-target/stc47-locks/<name>.lock/holder
  (`<name>` is `lane-<lane>`, a token's name, your build slot, or `merge` for the stages fold and close; `diff` and
  `sfcensus` are never lock folders: `merge` covers them). If mkdir fails, read the holder file. It names your card
  and your run: the lock is yours; go on. It names another card of YOUR run: that card has ended (the script gives
  a lane, a token, a slot or the merge to one card of a run at a time); write your own holder line and go on. It
  names another run, or `lead`: poll every 60 s for up to 90 min, then return `declined` naming the holder. The
  `close` stage removes the card's locks, and so does any stage that returns a status other than `complete`: rm -r
  only a lock whose holder file names your card.
- BUILD SLOT: a prompt of the stages build, fix and fold names YOUR BUILD SLOT (`build-1` to `build-5`, or `none`).
  If it is not `none`, take that one lock by the rule above before your first cargo or door command, and remove it
  before your turn ends, whatever your status. Never take another slot.
- export CARGO_TARGET_DIR=/home/ubuntu/cargo-target/stc47-<lane>   # one per lane per source tree; NEVER under
  /tmp; never shared across trees; never $HOME/cargo-target/release-check. Never pass `-j` and never set
  CARGO_BUILD_JOBS: .cargo/config.toml pins `jobs = 6`.
- source scripts/compile-cache.sh   # after the export above. `ld.mold` must be on PATH.
- DISK FIRST: `df -h /` before any build; a full sweep needs ~24 G free; if less, stop and report.
- TESTS GO THROUGH THE DOOR: run every test command as `scripts/run_tests.sh -- <command>`; `scripts/verify.sh`
  goes through it unless given `--local`. The door takes a free test guest (test-01, then test-02) and runs here,
  under the 3-cargo limit, only when both are held or do not answer; it never waits for a guest. It sends your
  COMMITTED tree, so commit before a door run. Exit code 75 from the door means "nothing was run": it is not a test
  failure; run it again. One cargo command per door run. `--clean` is for merge checks only.
- LOCAL-ONLY RUNS: `scripts/verify.sh --release`; any run that reads $CODEX_SAMPLE_DIR or $CODEX_OPERATOR_PCG; any
  run that must keep a PCG_PARITY_OUT folder; any PCGen re-export ($PCGEN_REPO_DIR). A guest has none of these.
  For verify.sh use `--local`. For any other command use `RUN_TESTS_GUESTS= scripts/run_tests.sh -- <command>`
  (an empty guest list: the door runs here after its 3-cargo wait and still writes its result file).
- AT MOST 3 CARGO PROCESSES on the box, and the 3 are shared with every other live package (STC-46 runs now):
  before any cargo command that does not go through the door, `pgrep -x cargo | awk 'END{print NR}'` must print
  < 3; else poll every 60 s inside this turn, up to 40 min. Never a second cargo command at the same time in one
  lane.
- THE ORACLE: if your card reads PCGen data, run `eval "$(scripts/fetch-pcgen-oracle.sh --check --quiet)"` and then
  `test -n "$PCGEN_CORPUS_ROOT" || { echo 'NO ORACLE'; exit 1; }`. Read it only through $PCGEN_CORPUS_ROOT and
  $PCGEN_REPO_DIR. Never write a literal path to the PCGen checkout in a file, a test, a receipt or a commit. Never
  write in the PCGen checkout. A figure that comes from it names the pin (scripts/pcgen-oracle-pin.env).
- NEVER `git stash`. NEVER `git add -A` (stage explicit paths). NEVER force-push. NEVER rebase a pushed
  `tranche-47`. `git status --porcelain` before EVERY write; if it lists a file you did not modify, stop and report.
- TWO CARGO WORKSPACES: the repo root (src/, crates/) and apps/desktop/src-tauri are separate. A test filter
  that matches 0 tests is a FAIL; quote the `N passed` line.
- TOKENS: you may write a token's file only when your kanban row names that token (hub, adapter, sheet, map,
  classcore, data, print, builds, gate; the files of each are in decisions.md §5.5). If you find you must edit a
  token's file without the token, commit what is done and return `declined` naming the file. The files of `diff`
  and `sfcensus` (the two difference lists, the count, the table, the owner map, the two explained lists; the
  Starfinder census and GAP_CARDS) are written by the `fold` stage only. The one exception: a card whose own file
  list names one of them (E0.3, E4.13n5, E6.MC) writes that file in its build stage, and the fold then makes it
  again at the merge head.
- NEVER WRITE: src/saved_character/mod.rs, apps/desktop/src/characterHub/LandingScreen.tsx, README.md,
  crates/codex-pack/**, crates/formula-sheet/**, docs/packs/** (STC-46's); scripts/name_term_guard.py,
  scripts/name_term_hashes.txt, scripts/files_you_own.py (STC-46 owns them; you read and run them). If your card
  seems to need one, return `declined` naming the file.
- DATA: a record under data/** is made by its script or converter, never by hand, and only with the `data` token.
  The licence field and the PI strip stay on every record you add. No legacy wire value is removed.
- NO GAME NAMES: no new file, test, function, type, string, fixture, data value, doc line or commit message names
  a third-party game or its publisher. The two third-party packs are "Pack A" and "Pack B". Pathfinder, Starfinder
  and PCGen may be named. The one exception: the starter character of E4.12 keeps its own name (operator ruling of 2026-12-06,
  decisions.md §7.1, "Keep the name"; D-4 overruled), and only in the files of D-24. You never write
  a guarded word anywhere, including receipts and retro events.
- NO BOOK CONTENT: no rule text of a book enters a receipt or a retro event. Receipts carry counts, kinds and
  field names. NO SAMPLE CONTENT: no name and no content of a file under $CODEX_SAMPLE_DIR, or of
  $CODEX_OPERATOR_PCG, enters the repo, a receipt, a committed log or a retro event. Counts and salted hashes only.
- SAVED CHARACTERS LOAD: if you change a saved shape, add a test that loads a file written before your change.
- ENGINE ROWS ONLY: a rules number shown on a tab or a printed sheet is an engine explanation row. You do not
  derive one in TypeScript or in a print block. A number is not done until it moves on every twin the player reads:
  the sheet, the printed sheet, the comparison. PRINT THE RULE; do not simulate play; never roll a die.
- A TEST ADDS ITS INVENTORY ROW: docs/testing/test-inventory.tsv, then `python3 scripts/test_inventory.py render`
  and `check`. A test is named by what it checks.
- NAMES: no new file, test, function, type, module, string, fixture, data value or script names a package (SD-n,
  sdN_, stc-n, tranche-n) or reads a path under docs/stc/. Comments and docs may.
  `python3 scripts/package_name_guard.py --baseline scripts/package_name_guard_baseline.json` must exit 0.
- FILES YOU OWN IS CLOSED: before your first write, run
      mkdir -p $PACKAGE/artifacts/<epic>/<card-id> && python3 scripts/files_you_own.py <the symbols or paths your card names> \
          | tee $PACKAGE/artifacts/<epic>/<card-id>/files_you_own.txt
  and `graphify query "<symbol>"` from /home/ubuntu/workspace/repos/codex (read-only). A file you write outside
  that list is a fence exit you name in the receipt and log as `scripts/retro.py incident`. A file you need that
  another card holds: commit what is done and return `declined` naming it. Never revert finished work to keep a
  fence.
- WAITS: a wait on a pid, a file or a run uses `python3 scripts/wait_for.py` with `--limit`. It refuses a thing
  that does not exist and always stops at its limit. Exit 3 (the limit) is not "done": read the real state.
- DEPENDENCIES: read $PACKAGE/kanban.md at origin/tranche-47. If your row is already `complete`, return `complete`
  with its SHA and do no work. If any `Depends on` of your row is not `complete`, return `declined` naming it. Do no
  work.
- CARRY ON, NEVER START AGAIN: if your lane holds commits or uncommitted work of an earlier attempt at your card,
  read the diff, keep what is right, and finish. Never reset a tree.
- TDD: run the card's acceptance command on the pre-change tree first; it must fail for the stated reason and
  match THE LEAD'S RED at the end of this prompt (the command, its exit code, its failing line). Write the failing test, run it, QUOTE the failing line, make the smallest
  change, run the targeted suites. If the RED does not reproduce, return `declined` with the mechanism.
- CLIPPY before the first commit of any .rs change: `cargo clippy --locked --tests` in each touched workspace.
- AUDITS: the identifier audit, the four-check wired-integration audit and the name scan (§6 step 5) on added
  lines, after the local commit and BEFORE the first push. A guarded word found before the push: remove it and make
  the local commits again. Found after a push: stop; that is `blocked-escalated`.
- LONG RUNS: anything that may take > 10 min: write a results file with every planned row as `not-run` first, then
  `nohup <cmd> > <log> 2>&1 & echo $! > <pidfile>` and wait with scripts/wait_for.py inside this turn. A result
  counts only with the log's last line. Logs go to $HAND/logs; copy a log a receipt cites into the package.
- ONE VERIFY: make all your changes, then run ONE pass at the widest scope your change reaches. Run it again only
  when something changed after it. Attribute every `test result: FAILED` to its `Running` line by name.
- RECEIPTS: every figure carries the command that produced it and its denominator; count with awk or Python,
  never `grep -o`; two implementations when a figure moves a baseline. State what your proof does NOT cover.
- RETRO: emit `scripts/retro.py correction|incident|deferral|rework|resolution` the moment it happens; a
  correction needs --verified-by. No guarded word and no sample content in an event.
- AUTONOMOUS: no AskUserQuestion. A taste question takes the default of decisions.md §3 or §7 (a scout question:
  D-14) and is logged. If only an operator ruling can clear your blocker, return `blocked-escalated` naming the
  exact ruling, write scope or precondition needed. Never defer DoD scope to a later package.
- NO SIZE REFUSAL: you can build, run and iterate. Do not decline a card for its size. If one criterion cannot be
  done, name it in `declined` and finish the others.
- You get exactly ONE turn. Wait for slow work inside it. Commit and push before ending the turn, even for a
  partial result: the stages build and fix push `git push origin HEAD:refs/heads/stc47/<card-id>`; the stages fold
  and close push to tranche-47 by the concurrent-write protocol (E7.4 and E7.5 have no close stage: their build
  does that push itself, as their card section says). Never force either push.
- FIRST COMMAND, stages build, fix, fold and close (wrong-base control; <base> is tranche-47's first commit past
  origin/develop, bound by C0):
  cd <tree> && test -d docs && test -d scripts \
    && test -f docs/stc/stc-47-pcgen-import/kanban.md \
    && [ "$(git rev-parse --show-toplevel)" != /home/ubuntu/workspace/repos/codex ] \
    && git merge-base --is-ancestor <base> HEAD \
    || { echo 'WRONG BASE'; exit 1; }
  FIRST COMMAND, read-only stages:
  git -C /home/ubuntu/workspace/repos/codex fetch origin tranche-47 \
    && git -C /home/ubuntu/workspace/repos/codex merge-base --is-ancestor <base> origin/tranche-47 \
    || { echo 'WRONG BASE'; exit 1; }
```

PCGen may be named because the name guard holds no hash for it: 10 added lines of this branch name it
(`git log -p origin/develop..HEAD | awk '/^\+/ && !/^\+\+\+/ && /PCGen/' | awk 'END{print NR}'`) and the scan prints
`0 hits` in 287 lines (`git log -p origin/develop..HEAD | python3 -I scripts/name_term_guard.py --scan-stdin`).

### 2.2 Execution boundary

The session that launches STC-47 is the orchestrator. §6 runs **inside** dispatched `agent()` calls, never as the
orchestrator's own `Edit`/`Write`/`Bash` on `apps/`, `src/`, `crates/`, `scripts/`, `tests/`, `tools/`, `data/`,
`schemas/`, `.github/` or `docs/architecture/`. The orchestrator may make read-only calls, edit this package's
planning docs, run git plumbing for them, and record operator replies in `progress.md`. **Dispatch first, report
second.** Never accept a card's message as evidence: check `git log origin/tranche-47` and the target files. Before
every dispatch: `git reflog --date=iso -3`, `git worktree list`, `git status --porcelain`.

**The lead's own writes take `lane-main`.** The lead's tree is also lane `main`'s tree. Before each write of its
own the lead runs `mkdir /home/ubuntu/cargo-target/stc47-locks/lane-main.lock && echo lead > /home/ubuntu/cargo-target/stc47-locks/lane-main.lock/holder`.
If the `mkdir` fails, a `main` card is writing: the lead does not write, and it waits with `scripts/wait_for.py`.
With the lock it runs `git status --porcelain` (it must print nothing; a dirty tree is a stopped `main` card's
work, and the lead sends that card again first), then
`git fetch origin tranche-47 && git switch tranche-47 && git merge --ff-only origin/tranche-47`, then it writes,
commits, pushes by §5 and removes the lock. A dispatch needs no commit of the lead: the REDs and the notes go to
the script as `args`.

**RED before dispatch:** the lead runs each card's cheap RED check on the pre-change tree
(`artifacts/cycle_0/run_reds.py` over `red_checks.tsv`), requires a failure or a non-zero exit, and passes it to
the script as `reds` and to `progress.md ## Dispatch log`. The script refuses a card whose recorded RED exited 0,
and a card that has no recorded RED.

**After each card returns,** the lead checks, by command and not by the summary:

1. the kanban row holds a real SHA that is an ancestor of `origin/tranche-47`
   (`git merge-base --is-ancestor <sha> origin/tranche-47`);
2. the receipt has the rows `closure check`, `RED`, `Does not cover` and `Refuters`, and every figure names its
   command and its scope;
3. `artifacts/<epic>/<card-id>/files_you_own.txt` exists and was written before the card's first code commit;
4. for an `opus` or `sonnet` card, both verdict files are in `artifacts/<epic>/<card-id>/`, and each says
   `"refuted": false` (E7.4 has no close stage: its two files stay in its handoff folder, and the lead reads them
   there). A `fable` card has no refuters: its receipt's `Refuters` row says `none (fable check card)`;
5. the name scan and the package-name guard pass on the card's diff;
6. the card's branch on origin is gone: `git ls-remote --heads origin 'stc47/<card-id>' | awk 'END{print NR}'` → 0.

A check that fails makes the card `partial`; the lead writes the note and sends it again.

**The script reads the board.** At the start of every wave one `haiku` agent runs one given command (C0's
`gen_workflow.py --rows` over `git show origin/tranche-47:docs/stc/stc-47-pcgen-import/kanban.md`) and returns its
JSON unchanged. The script checks the answer against `EXPECT`, the list the generator wrote into the script from
the same board: the row count, the set of ids, and for each row its tier, lane, cargo, card-held tokens and
dependencies. A difference stops the wave before any work agent, and names the row. The script then takes only
each row's status and row text from the answer; every other field (the plan tier, the ranks, the fold token, the
artifact folder) is the generated one. So a board that changed (a discovered card, a moved lane) needs
`gen_workflow.py` run again before the next wave: the stop is the control for that.

### 2.3 Retrospective event logging

`RETRO_ACTOR` is set by the prefix, one name per card and stage. Events are written as they happen, never batched.
A read-only stage writes its events in its handoff folder (`RETRO_EVENTS_DIR`); the close stage copies those files
into `docs/retro/events/` in its commit. Field contract: `docs/retro/schema.json`;
`python3 scripts/retro.py help <type>`. No guarded word and no sample content in any event.

### 2.4 Creating the Workflow script

Load the `workflow-authoring` skill first. Plain JavaScript. The card table (id, tier, plan tier, deps, lane, cargo, tokens, fold token, run) is read from the board at run time
(§2.2), and every agent checks its dependencies in `kanban.md` again. The board has no rank columns: lane rank is
board order, and token rank is `spine.json` `token_priority`, then board order.

1. `export const meta = { name, description, phases }` is a pure literal. One phase per pipeline stage group: Board,
   Scout, Build, Refute, Close.
2. **`pipeline()` over the wave's cards.** No barrier between cards. The only barrier is inside one card: its two
   refuters return together. A card is dispatched when every dependency is `complete`; then it takes its lane, its
   tokens, a build slot, and later the merge lock, **always in that order**, so two cards can never wait on each
   other. No `isolation: 'worktree'`: the lane tree of the prefix is the isolation.
3. **Every `agent()` sets `model` on the same line as `agent(`,** from the Tier column or from the stage table of
   §2. `lead` rows are never dispatched.
4. Every prompt = the §2.1 prefix (bound) + the stage's text (§6 for build and fix; §6.1 for the others, bound the
   same way) + the card's `kanban.md` row + the one command that prints the card's `epic-breakdown.md` section at
   `origin/tranche-47` + the lead's RED (command, exit code, failing line) + the lead's note, if any. `prompt()`
   throws on a stage that has no text, and the script refuses a card that has no recorded RED.
   **A prompt names files; it never carries another agent's findings as text.**
5. **Every `agent()` has a schema, and the script branches on its fields,** never on prose. `declined`, `partial`
   and `blocked-escalated` never read as success. A `null` return (the agent died) is `partial`, never a pass.
6. **No operator wait card.** An operator question is written into `progress.md ## Operator questions`; the wave
   finishes what does not depend on it. The lead starts a new wave after the reply.
7. **No clock and no random in the script** (`Date.now()`, `Math.random()`, argless `new Date()` throw in a
   Workflow script). The run tag and every date come in through `args`. The lead writes the run id, the run tag and
   the script path into `progress.md ## Run handle` the moment the wave starts.
8. **Resume is by run id, and the board decides.** After an interrupt or a crash the lead first proves the run
   dead: `python3 scripts/wait_for.py --file <path> --quiet 600 --limit 900` on the run's `journal.jsonl` exits 0
   (no growth for 600 s), and no agent of that run still runs a command (`pgrep -x cargo`; the `holder` files under
   `/home/ubuntu/cargo-target/stc47-locks`). Then `git status --porcelain` and `git log -3` in every lane tree, one
   tree at a time; a dirty tree is kept, never reset. Then `Workflow({ scriptPath, resumeFromRunId })`: calls that
   finished return from the journal. Only prompts of agents that did not finish may be changed, and
   `diff <the script's backup> <the script>` shows the cached part is byte-identical. A lock folder whose holder
   names a dead run is removed by the lead, after the proof and never before. With parallel lanes the call
   order can differ and a cached call can miss (`../../retro/sd37-retrospective.md`, "Resume": three complete cards
   were sent again). That is why the cache is only a saving: the board read drops every `complete` card, and the
   prefix rules DEPENDENCIES and CARRY ON make a card that is sent twice return its SHA or finish its own work.
9. **The script's own checks,** run by C0 and before every launch. Each prints nothing:
   ```bash
   W=docs/stc/stc-47-pcgen-import/artifacts/cycle_0/workflow.js
   awk '/agent\(/ && !/model:/' $W                                   # 1 a call with no model
   awk '/\.slice\(/' $W                                              # 2 a payload cut between agents
   awk '/Date\.now|Math\.random|new Date\(\)/' $W                    # 3 a clock or a random
   awk '/model: .haiku./ && !/label: .(board|close)/' $W             # 4 haiku outside its two jobs
   awk '/isolation:/' $W                                             # 5 a tree the prefix did not make
   ```
   Then `node docs/stc/stc-47-pcgen-import/artifacts/cycle_0/dry_run.mjs` runs the script with fake agents over the
   whole board and prints its last line; it must name every dispatched card `complete`, with at most 5 build slots,
   1 merge and 1 holder per lane, token and slot folder in use, no unbound value in a prompt, and the lead's RED in
   every build prompt.
10. Between waves: `df -h /` ≥ 24 G free, else no dispatch and a resume note in `progress.md`.

**Skeleton.** C0's generator (`gen_workflow.py`) writes the real script from this shape, the prefix and the board.
The figures of this paragraph are **authoring measurements, not re-derivable from the package until C0 writes
`dry_run.mjs`**; from then the command is `node docs/stc/stc-47-pcgen-import/artifacts/cycle_0/dry_run.mjs`, and
C0 corrects this paragraph if its output differs. At authoring this skeleton ran against `spine.json` with fake
agents, in a harness that is not in the package: of 57 dispatched cards, 57 `complete`; 300 `agent()` calls (1 board read + 50 checked cards x 4 (scout, build, 2 refuters) + 5 plans + 32 folds + 55 closes
+ 7 fable builds = 300), 0 without a model; 5 build slots at most; 1 merge at a time; 1 holder at most per lane, token and slot folder. With
E4.7's build forced to `partial`, 36 of the 57 completed and 21 stopped, each named in the last line (201 calls; `node artifacts/cycle_0/dry_run.mjs` prints both counts).
With E4.7's build agent made to throw, the same 36 completed and the wave returned: the thrown stage freed its
lane, its tokens and its slot.

```javascript
export const meta = {
  name: 'pcgen-import-wave',
  description: 'STC-47 wave: each open card runs scout, build, two refuters, fold, close and the serial merge',
  phases: [
    { title: 'Board', detail: 'read kanban.md at origin/tranche-47' },
    { title: 'Scout', detail: 'refresh each plan at HEAD, read-only' },
    { title: 'Build', detail: 'RED then GREEN in the lane tree' },
    { title: 'Refute', detail: 'two read-only verifiers per card, each told to refute' },
    { title: 'Close', detail: 'fold, receipt check, board row, serial merge' },
  ],
}
// GENERATED by artifacts/cycle_0/gen_workflow.py from kanban.md. Do not edit workflow.js by hand.
// args: { runTag, only: [card ids], reds: { id: { cmd, exit, line } }, notes: { id: text }, retries }
const A = args || {}
const RUN = A.runTag                    // from progress.md ## Run handle. The script has no clock and no random.
const ONLY = new Set(A.only || [])
const REDS = A.reds || {}
const NOTES = A.notes || {}
const RETRIES = A.retries === undefined ? 2 : A.retries
const HAND = '/home/ubuntu/cargo-target/stc47-handoff/' + RUN     // on disk, outside every git tree
const TREES = '/home/ubuntu/workspace/repos/codex/.worktrees/'
const TIERS = ['fable', 'opus', 'sonnet', 'haiku']
const TOKEN_ORDER = ['hub', 'adapter', 'sheet', 'map', 'classcore', 'data', 'print', 'builds', 'gate']
const SELF_CLOSING = ['E7.4', 'E7.5']   // §11 steps 6 to 8: the card's own build writes its row and merges; no close stage
const PREFIX = '/*PREFIX*/'             // §2.1, written in by the generator
const STAGE = { /*STAGES*/ }            // §6 (build, fix) and §6.1 (board, scout, plan, refute-criterion, refute-damage, fold, close)
const EXPECT = { /*BOARD*/ }            // id -> { tier, planTier, deps, lane, laneRank, epicDir, cargo, tokens, tokenRank, fold }, from kanban.md at generation
const SECTION = "git show origin/tranche-47:docs/stc/stc-47-pcgen-import/epic-breakdown.md | awk -v id=ID '/^###? /{f=($1==\"###\" && $2==id)} f'"

// A lock with n places, numbered from 1. Among the cards that wait, the lowest rank goes first, then the first to ask.
const makeLock = (size) => {
  const places = Array.from({ length: size }, (x, i) => i + 1)
  let seq = 0
  const queue = []
  const pump = () => {
    queue.sort((a, b) => a.rank - b.rank || a.seq - b.seq)
    while (queue.length && places.length) { const w = queue.shift(); const n = places.shift(); w.go({ n, free: () => { places.push(n); pump() } }) }
  }
  return { take: (rank) => new Promise((go) => { queue.push({ rank: rank || 0, seq: seq++, go }); pump() }) }
}
const build = makeLock(5)               // 3 local cargo processes + 1 run on each of 2 guests; the door decides
const merge = makeLock(1)               // one fold or merge at a time
const locks = {}
const lockOf = (name) => (locks[name] = locks[name] || makeLock(1))

const str = { type: 'string' }
const num = { type: 'number' }
const RESULT = {
  type: 'object',
  required: ['status', 'declined', 'summary'],
  properties: {
    status: { type: 'string', enum: ['complete', 'partial', 'blocked-escalated', 'declined'] },
    declined: { type: 'array', items: str },           // criteria not attempted; any entry stops the card
    sha: str, receipt: str, verifyPath: str, pointsRead: num, summary: str, discoveries: str,
  },
}
const SCOUT = { type: 'object', required: ['path', 'sha'], properties: { path: str, sha: str, moved: num } }
const VERDICT = {
  type: 'object',
  required: ['refuted', 'points', 'path'],
  properties: { refuted: { type: 'boolean' }, points: num, path: str },
}
const FOLD = {
  type: 'object',
  required: ['declined', 'cardRowsLeft'],
  properties: { declined: { type: 'boolean' }, cardRowsLeft: num, sha: str },
}
const CLOSED = {
  type: 'object',
  required: ['status', 'sha', 'onBranch'],
  properties: { status: { type: 'string', enum: ['complete', 'partial'] }, sha: str, onBranch: { type: 'boolean' }, failedCheck: str },
}
const BOARD = {
  type: 'object',
  required: ['rows', 'rowCount'],
  properties: { rowCount: num, rows: { type: 'array', items: { type: 'object' } } },
}

const LENSES = [
  { key: 'criterion', ask: 'Refute "this card is complete": the criterion, RED, GREEN, the population, every figure.' },
  { key: 'damage', ask: 'Refute "nothing else moved": twin surfaces, saved shapes, other systems, weakened tests, stubs, fences.' },
]
// Lane main is the lead's tree, on a detached HEAD: no stc47-main tree and no stc47/main branch ever exist.
const prompt = (stage, c, extra) => {
  if (!STAGE[stage]) throw new Error('no text for stage ' + stage)
  const main = c.lane === 'main'
  const bound = [
    ['<card-id>', c.id.toLowerCase()], ['<card>', c.id], ['<epic>', c.epicDir], ['<lane>', c.lane], ['<run id>', RUN], ['<stage>', stage],
    ['<tree>', TREES + (main ? 'tranche-47' : 'stc47-' + c.lane)],
    ['<switch>', main ? 'git switch --detach' : 'git switch -C stc47/' + c.lane],
  ].reduce((text, pair) => text.split(pair[0]).join(pair[1]), PREFIX + '\n\n' + STAGE[stage])
  return [
    bound,
    c.row ? 'YOUR KANBAN ROW:\n' + c.row : '',
    c.row ? 'YOUR CARD SECTION. Run this and read the output whole before any work:\n' + SECTION.split('ID').join(c.id) : '',
    REDS[c.id] ? "THE LEAD'S RED (cmd, exit, line):\n" + JSON.stringify(REDS[c.id]) : '',
    'HANDOFF FOLDER: ' + HAND + '/' + c.id.toLowerCase(),
    NOTES[c.id] ? "THE LEAD'S NOTE (it wins over the card text):\n" + NOTES[c.id] : '', extra || '',
  ].filter(Boolean).join('\n\n')
}

phase('Board')
const board = await agent(prompt('board', { id: 'board', lane: 'main', epicDir: 'cycle_0' }), { model: 'haiku', phase: 'Board', label: 'board', schema: BOARD })
const ids = Object.keys(EXPECT)
if (!board || board.rowCount !== ids.length || new Set(board.rows.map((r) => r.id)).size !== ids.length) return { stopped: 'the board read does not hold the ' + ids.length + ' rows of the generated list' }
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b)
for (const r of board.rows) {
  const e = EXPECT[r.id]
  if (!e || ['tier', 'lane', 'cargo'].some((k) => e[k] !== r[k]) || !same(e.tokens, r.tokens) || !same(e.deps, r.deps)) return { stopped: 'board row ' + r.id + ' differs from the generated list' }
}
// Only the status and the row text come from the board read. Every other field is the generated one.
const rows = board.rows.map((r) => Object.assign({ id: r.id, status: r.status, row: r.row }, EXPECT[r.id]))
const DONE = new Set(rows.filter((r) => r.status === 'complete').map((r) => r.id))
const wave = rows.filter((r) => ONLY.has(r.id) && r.tier !== 'lead' && !DONE.has(r.id))
wave.forEach((c) => { if (!TIERS.includes(c.tier)) throw new Error('no model for ' + c.id) })

const checked = (c) => c.tier === 'opus' || c.tier === 'sonnet'
const final = {}
const settle = {}
const holds = {}                        // every lock a card holds; stop() and the end of close free them all
wave.forEach((c) => { holds[c.id] = []; final[c.id] = new Promise((r) => { settle[c.id] = r }) })
const depsComplete = async (c) =>
  (await Promise.all(c.deps.map((d) => (DONE.has(d) ? 'complete' : final[d] || 'not in this wave')))).every((s) => s === 'complete')
const hold = async (c, lock, rank) => { const h = await lock.take(rank); holds[c.id].push(h.free) }
const freeAll = (c) => holds[c.id].splice(0).forEach((free) => free())
const withSlot = async (need, work) => {
  if (!need) return work('none')
  const s = await build.take(0)
  try { return await work('build-' + s.n) } finally { s.free() }
}
const stop = (c, status, why) => {
  freeAll(c)
  log(c.id + ': ' + status + ': ' + why)
  settle[c.id](status)
  return { id: c.id, status, why, stop: true }
}
const safe = (stage) => async (prev, c) => {
  try { return await stage(prev, c) } catch (e) { return stop(c, 'partial', 'stage error: ' + e.message) }
}

const scout = async (item, c) => {
  if (!(await depsComplete(c))) return stop(c, 'declined', 'a dependency is not complete')
  if (!REDS[c.id]) return stop(c, 'declined', 'no recorded RED')
  if (REDS[c.id].exit === 0) return stop(c, 'declined', 'the recorded RED exits 0')
  if (!checked(c)) return { id: c.id }                    // the fable cards are checks themselves: no scout, no refuters
  const s = await agent(prompt('scout', c), { model: 'sonnet', phase: 'Scout', label: 'scout ' + c.id, schema: SCOUT })
  if (!s) return stop(c, 'partial', 'the scout did not return')
  if (!c.planTier) return { id: c.id, scout: s.path }
  const p = await agent(prompt('plan', c, 'THE SCOUT PLAN: ' + s.path), { model: c.planTier, phase: 'Scout', label: 'plan ' + c.id, schema: SCOUT })
  return p ? { id: c.id, scout: s.path, plan: p.path } : stop(c, 'partial', 'the plan step did not return')
}

const buildStage = async (prev, c) => {
  if (prev.stop) return prev
  await hold(c, lockOf('lane:' + c.lane), c.laneRank)                     // fixed order: lane, tokens, build slot
  for (const t of TOKEN_ORDER.filter((x) => c.tokens.includes(x))) await hold(c, lockOf('token:' + t), c.tokenRank[t])
  let r = null
  for (let n = 0; n <= RETRIES; n++) {
    const again = n ? 'ATTEMPT ' + (n + 1) + ': your lane holds the earlier commits. Keep what is right and finish.' : ''
    r = await withSlot(c.cargo !== 'none', (slot) =>
      agent(prompt('build', c, [prev.plan || prev.scout || '', 'YOUR BUILD SLOT: ' + slot, again].join('\n')), { model: c.tier, phase: 'Build', label: 'build ' + c.id, schema: RESULT }))
    if (r && r.status !== 'partial') break                 // complete, declined or blocked-escalated: no silent retry
  }
  if (!r) return stop(c, 'partial', 'the build agent did not return')
  if (r.status !== 'complete') return stop(c, r.status, r.summary)
  if (r.declined.length) return stop(c, 'partial', 'declined: ' + r.declined.join('; '))
  return { id: c.id, sha: r.sha }
}

const refute = async (prev, c) => {
  if (prev.stop || !checked(c)) return prev
  for (let round = 0; round <= RETRIES; round++) {
    const votes = await parallel(LENSES.map((l) => () =>
      agent(prompt('refute-' + l.key, c, l.ask), { model: 'opus', phase: 'Refute', label: 'refute ' + c.id + ' ' + l.key, schema: VERDICT })))
    if (votes.some((v) => !v)) return stop(c, 'partial', 'a verifier did not return; no verdict is not a pass')
    const against = votes.filter((v) => v.refuted)
    log(c.id + ': round ' + round + ': ' + against.length + ' of ' + votes.length + ' lenses refute')
    if (!against.length) return prev
    if (round === RETRIES) break
    const points = against.reduce((n, v) => n + v.points, 0)
    const fix = await withSlot(c.cargo !== 'none', (slot) =>
      agent(prompt('fix', c, 'YOUR BUILD SLOT: ' + slot + '\nREAD EVERY POINT IN:\n' + against.map((v) => v.path).join('\n')), { model: c.tier, phase: 'Build', label: 'fix ' + c.id, schema: RESULT }))
    if (!fix || fix.declined.length) return stop(c, 'partial', 'the fix declined a refuted point or did not return')
    if (fix.status !== 'complete') return stop(c, fix.status, fix.summary)
    if (fix.pointsRead !== points) return stop(c, 'partial', 'the fix read ' + fix.pointsRead + ' of ' + points + ' points')
  }
  return stop(c, 'partial', 'still refuted after ' + RETRIES + ' fixes')
}

const close = async (prev, c) => {
  if (prev.stop) return prev
  if (SELF_CLOSING.includes(c.id)) { freeAll(c); settle[c.id]('complete'); return { id: c.id, status: 'complete', sha: prev.sha } }
  await hold(c, merge, 0)
  let left = 0
  if (c.fold) {
    const f = await withSlot(true, (slot) =>
      agent(prompt('fold', c, 'YOUR TOKEN: ' + c.fold + '\nYOUR BUILD SLOT: ' + slot), { model: 'sonnet', phase: 'Close', label: 'fold ' + c.id, schema: FOLD }))
    if (!f || f.declined) return stop(c, 'partial', 'the fold met a code conflict or did not return')
    left = f.cardRowsLeft
  }
  const done = await agent(prompt('close', c, 'ROWS OF THIS CARD LEFT AFTER THE FOLD: ' + left), { model: 'haiku', phase: 'Close', label: 'close ' + c.id, schema: CLOSED })
  if (!done || !done.onBranch) return stop(c, 'partial', 'the closing commit is not on origin/tranche-47')
  if (done.status !== 'complete' || left !== 0) return stop(c, 'partial', done.failedCheck || left + ' rows left')
  freeAll(c)
  settle[c.id]('complete')
  return { id: c.id, status: 'complete', sha: done.sha }
}

const results = await pipeline(wave, safe(scout), safe(buildStage), safe(refute), safe(close))
const open = wave.filter((c, i) => !results[i] || results[i].status !== 'complete').map((c) => c.id)
log('wave ' + RUN + ': ' + (wave.length - open.length) + ' of ' + wave.length + ' complete; not complete: ' + (open.join(', ') || 'none'))
return { run: RUN, results, open }
```

### 2.5 A dispatched agent is never resumed

One turn; wait for slow work inside it; commit and push before ending, even for a partial result. Nothing wakes an
agent that ends its turn on a wait. The orchestrator checks `git log` and the target files, never the summary. A
return value that describes an intention is a stall, not a result.

## 3. Per-epic parallel/sequential map

### 3.1 Which cards start together

The level of a card is 1 + the highest level of its dependencies. Cards of one level can start together when their
lanes and tokens are free. From `spine.json`:

```bash
python3 -I -c "
import json,sys
c={x['id']:x for x in json.load(open(sys.argv[1]))['cards']}
L={}
def lv(i):
    if i not in L: L[i]=1+max([lv(d) for d in c[i]['depends_on']],default=-1)
    return L[i]
for i in c: lv(i)
for n in sorted(set(L.values())): print(n,len([i for i in c if L[i]==n]),' '.join(i+'['+c[i]['lane']+']' for i in c if L[i]==n))" spine.json
```

| Level | Run | Cards that can start together (lane) | Opens when |
|---|---|---|---|
| 0 | A | C0 (lead) | the operator's go |
| 1 | A | C1 (main), E0.1 (inst-a), E0.2 (inst-b), E0.4 (cmp) | C0 |
| 2 | A | E0.3 (cmp) | E0.4 |
| 3 | A | E0.P (main) | E0.1, E0.2, E0.3 |
| 4 | A | E0.MC (main) | E0.P, and C1 |
| 5 | B | E4.1 (spells), E4.2 (mix), E4.3 (hubimport), E4.7 (names), E4.9 (ingest), E4.10 (books), E5.1 (monster), E6.4a (sf-drone), E6.5 (sf-sheet), E4.13a (cmp), E4.13n2 (skills), E4.13n4 (traits) | E0.MC |
| 6 | B, C | E4.4 (hubimport), E4.8 (ingest), E4.11 (books), E4.13n3 (ingest), E5.2 (monster), E6.4b (sf-sheet); Run C: E4.13b (skills), E4.13c (engine) | a level-5 card each |
| 7 | B, C | E4.5, E4.12 (hubimport), E4.6 (ingest), E5.3 (monster), E6.MC (sf-sheet); Run C: E4.13d, E4.13n1 (engine), E4.13h (spells), E4.13l2, E4.13m (ingest) | a level-6 card each |
| 8 | B, C | E5.4 (monster); Run C: E4.13e (cmp), E4.13i (builds), E4.13k (engine), E4.13p (spells) | a level-7 card each |
| 9 | B, C | E5.MC (monster); Run C: E4.13f, E4.13j (engine), E4.13l1 (cmp), E4.13q (spells) | a level-8 card each |
| 10 | C | E4.13g (builds), E4.13o (engine), E4.13n5 (cmp) | a level-9 card each |
| 11 | C | E4.13 (main) | every E4.13 card, E4.7, E4.8, E4.9, E4.11 |
| 12 | C | E4.MC (main) | every E4 card, E5.MC, E6.MC |
| 13 – 17 | D | E7.1 → E7.2 → E7.3 → E7.4 → E7.5 (main), one after another | E4.MC |

Card counts by level: 1, 4, 1, 1, 1, 12, 8, 10, 5, 5, 3, 1, 1, and 5 for E7: 58. By run: A 8, B 25, C 20, D 5
(`python3 -I -c "import json,sys,collections as k;print(sorted(k.Counter(x['run'] for x in json.load(open(sys.argv[1]))['cards']).items()))" spine.json`).

**The widest point is level 5.** Twelve cards are ready in twelve lanes, so twelve scouts run at once. The
card-held tokens let eight builds ask for a slot at once (E4.2, E4.3, E4.7, E4.9, E4.10, E6.4a, E6.5, E4.13a); four
wait for `data` (E4.1, E5.1, E4.13n2, E4.13n4; E5.1 and E4.13n2 also for `hub`). All eight need a build slot and
there are five. That split was read by hand from `spine.json` `token_priority`; C0's dry run proves the script (it parses,
every call sets a model, the hold-back works); it does not print the first dispatch. The first dispatch is computed
from the board by `python3 -I artifacts/cycle_0/gen_workflow.py` (writes the script and checks the board) and its
`--rows` mode (prints the board rows as JSON); C0 corrects this paragraph if the board differs.

**A run letter does not hold a card back.** E4.13b and E4.13c are Run C cards and can start at level 6. The run
letter says where the lead writes a report and measures again (§10).

### 3.2 Lanes: one tree, one writer, cards in board order

Inside a lane the script takes the first card, in this order, whose dependencies are `complete`. The order is a
priority, not a dependency. *new* = made by the card. A token is in brackets. Lane `main` has no tree of its own:
it is the lead's tree (§2, Isolation).

| Lane | Cards, in order | Main file-touch set |
|---|---|---|
| `main` | C0, C1, E0.P, E0.MC, E4.13, E4.MC, E7.1 – E7.5 | the version surfaces and the retirement notes of C1 [`gate`]; this package; `docs/retro/` retrospective *new*; `release-notes.md`; `docs/stc/current-release.json`; `docs/architecture/**` |
| `inst-a` | E0.1 | `scripts/oracle_harness/monster_class_census.py` *new*, its test *new*, `artifacts/epic_0/monster-kit-classes.tsv` |
| `inst-b` | E0.2 | `scripts/oracle_harness/trait_census.py` *new*, its test *new*, `artifacts/epic_0/missing-traits.tsv` |
| `cmp` | E0.4, E0.3, E4.13a, E4.13e, E4.13l1, E4.13n5 | the two comparison readers (`apps/desktop/src-tauri/src/pcg_import_parity_desktop.rs`, `crates/codex-ingest/tests/pcg_import_parity.rs`); `src/rules_core/encumbrance.rs`; `artifacts/epic_0/` (the table, `e0.3/`); the two `explained` lists (E4.13n5) |
| `spells` | E4.1, E4.13h, E4.13p, E4.13q | the class spell-list tables [`data`]; `src/rules_core/rules_catalog/class_spell_levels.rs`; the class casting modules [`classcore`]; `pcg_import/map.rs` [`map`]; `print/blocks/spells.rs` [`print`] |
| `mix` | E4.2 | `multiclass_fold.rs` [`classcore`]; `src/rules_core/class_census.rs`; `character_hub.rs` tests [`hub`]; `scripts/verify-baselines.env` [`gate`] |
| `hubimport` | E4.3, E4.4, E4.5, E4.12 | `pf1_adapter.rs` [`adapter`]; `character_hub.rs` [`hub`]; `importPcg.ts`, `LoadCharacterScreen.tsx`; `report_api.rs`, one line of `main.rs`; the starter character's files; `pf_seed_render_hash.rs`, `print/print_smoke.rs` [`print`] |
| `ingest` | E4.9, E4.13n3, E4.6, E4.8, E4.13l2, E4.13m | `crates/codex-ingest/src/pcg_import/` (`wire.rs`; `map.rs`, `catalog.rs`, `fixtures_tests.rs` [`map`]) and its tests; `import_writes_equipment_sets.rs`; `character_custom.rs` [`adapter`]; `CharacterSheet.tsx` [`sheet`]; `sf_defense.rs`, `sf_loadout.rs`; Starfinder sheet rules [`data`] |
| `names` | E4.7 | the equipment tables and corpus [`data`]; `scripts/apply_equipment_names.py` *new*; `equipment_catalog.rs`; the market tests |
| `books` | E4.10, E4.11 | `crates/codex-ingest/src/pcgen_import/sheet_rule/`, `system_books.rs`; `scripts/book_onboarding_check.py` *new*; the two books' data [`data`]; the pinned count in `character_hub.rs` [`hub`]; `import_the_two_new_books.rs` *new* |
| `monster` | E5.1, E5.2, E5.3, E5.4, E5.MC | `sheet_rule/convert.rs`; `data/sheet_rules/**` [`data`]; `race_resolver.rs`; the class core files [`classcore`]; `race_catalog.rs` [`hub`]; `class_catalog_generic.rs`; `pf1_adapter.rs` [`adapter`]; `print/blocks/spells.rs` [`print`]; `pcg_import/map.rs`, `catalog.rs` [`map`] |
| `sf-sheet` | E6.5, E6.4b, E6.MC | `sf_choices.rs`, `sf_level_up.rs`; `sf_creation.rs` (the creation ranks, two census rows, `GAP_CARDS`); the Starfinder forms and dialogs |
| `sf-drone` | E6.4a | `sf_creation.rs` (`fn discover`, the census builds); `sf_drone_print.rs` |
| `skills` | E4.13n2, E4.13b | skill keys [`data`]; `src/rules_core/skill_allocation.rs`; `character_hub.rs` [`hub`]; `print/blocks/skills.rs`, `print_pf_blocks.rs` [`print`] |
| `traits` | E4.13n4 | one trait record [`data`]; its test *new* |
| `engine` | E4.13c, E4.13n1, E4.13d, E4.13k, E4.13f, E4.13o, E4.13j | `pilot_compute/combat.rs`, `pilot_compute_corpus.rs`, `equipment_effects*`, `damage_total.rs`, the feat modules; the class core files [`classcore`]; `pf1_adapter.rs`, `character_custom.rs` [`adapter`]; `character_hub.rs` [`hub`]; `CharacterSheet.tsx` [`sheet`]; `print/blocks/core.rs` [`print`]; `builds.tsv` [`builds`]; one equipment record [`data`]; `pcg_import/map.rs` [`map`] |
| `builds` | E4.13i, E4.13g | `scripts/oracle_harness/make_build_characters.py`, the build folders [`builds`]; `race_catalog.rs`, `character_hub.rs` [`hub`]; `pcg_import/map.rs` [`map`]; `equipmods.rs`, `resistances.rs` |

The longest lane sets the wall time, not the level count. `engine` holds 7 cards, `ingest` and `cmp` 6 each; `main`
holds 11 (C0, the chores, the checks and the closure)
(`python3 -I -c "import json,sys;print(sorted((len(v),k) for k,v in json.load(open(sys.argv[1]))['lanes'].items())[-4:])" spine.json`
→ `[(6, 'cmp'), (6, 'ingest'), (7, 'engine'), (11, 'main')]`).

### 3.3 Shared-file order

- **Tokens.** One holder, for the whole card. Among the cards that wait, `spine.json` `token_priority` decides, then board order: `data`
  starts E4.7, E5.1, E4.1; `hub` starts E4.2, E4.4, E5.1; `map` starts E4.9, E4.13n3, E4.6 (`spine.json`
  `token_priority`).
- **The comparison readers** are written by every E4.13 card that adds a read. They are not a token: the fold
  rebases them (`decisions.md §5.7`). A conflict there goes back to the card's Tier.
- **`sf_creation.rs`** is written by two lanes (`sf-drone`: `fn discover` and the census builds; `sf-sheet`: the
  rest). The `sfcensus` fold makes the census again (`decisions.md §5.7`).
- **`gate` files** (`scripts/verify.sh`, `scripts/verify-baselines.env`, `.github/workflows/**`): C1, then E4.2,
  then E7.5. E4.13d takes `gate` only if a baseline moves.
- **With STC-46:** the file groups of `decisions.md §8.2`. The second package to merge keeps both sides and makes
  each generated file again.

## 4. File-touch verification

The paths in §3 come from `spine.json`. They were checked on 2026-12-06 at `b7de7a56a5`, from the repo root (the
only command here that runs there, because it tests repo paths), with the command below. It prints
`214 24 190 140 50 36 14`. Not run: `graphify`.

```bash
python3 -I - docs/stc/stc-47-pcgen-import/spine.json <<'PY'
import json, os, re, sys
s = json.load(open(sys.argv[1]))
files = [f for c in s['cards'] for f in c['files']] + [f for t in s['tokens'].values() for f in t['files']]
paths = {f.split(' (')[0].strip() for f in files}
plain = [p for p in paths if not re.search(r'[*<{]', p)]
gone = [p for p in plain if not os.path.exists(p)]
own = [p for p in gone if p.startswith('docs/stc/stc-47-pcgen-import/')]
print(len(paths), len(paths) - len(plain), len(plain), len(plain) - len(gone), len(gone), len(own), len(gone) - len(own))
PY
```

- 214 distinct path strings. 24 are patterns or placeholders and were not tested. Of the 190 plain paths, 140 exist
  and 50 do not.
- Of the 50: 36 are this package's own files, which the cards make; 14 are outside it. Of the 14, 12 are *new* files, named
  as *new* in §3.2 or made by their card (two census scripts and their tests, one `.pcg` fixture, the name script
  and its test, the book check and its test, one desktop test module, one dialog, the retrospective).
- **C1's five fixture paths were corrected in `spine.json`** to the folder `apps/desktop/src/testerWorkbench/`, as
  the list in `apps/desktop/src/releaseChecks/buildLabelFixtureFreshness.test.ts` names them (`sed -n 27,35p` of
  that file). All five exist.
- **2 are not settled:** `scripts/book_inventory_producer.py` and its test (E4.10) do not exist, and the spine does
  not say they are new. `scripts/book_census.py` exists. E4.10's scout refresh says which is meant.
- One card writes a file of a closed package: E4.6 names
  `../stc-45-abilities-feedback/artifacts/epic_0/pcg-line-routing.tsv`, made again by `scripts/pcg_line_census.py`.
  The scout refresh confirms the path the script checks before the build starts.

A card whose file list is an estimate (`files_estimate` in `spine.json`) closes it with `scripts/files_you_own.py`
before its first commit. C0 reads every line this package cites again on the launch commit and fixes the package in
the same commit.

## 5. Concurrent-write protocol

```bash
git fetch origin tranche-47 && git rebase origin/tranche-47 && git push origin HEAD:tranche-47
```

Retry up to 5 times on a non-fast-forward; then `CLAIM-EXISTS`, card `blocked-escalated`. Never force-push.
Re-fetch and re-read `kanban.md` and `progress.md` immediately before editing them.

- **The merge is serial.** One card at a time holds the merge lock (the script's lock, and the lock folder `merge`
  across runs) from its rebase to its push. The retry rule still applies: the lead's planning commits do not take
  the lock.
- **A card's branch on origin lives from its build to its merge.** The build and fix stages push
  `git push origin HEAD:refs/heads/stc47/<card-id>`, so unmerged work is never on one disk only. A card only adds
  commits before its merge and never rebases them, so that push is always a fast-forward. The fold or close stage
  does the one rebase, under the merge lock. After its push to `tranche-47` the close stage runs
  `git push origin --delete stc47/<card-id>`. A push that origin refuses is never forced: return `declined` naming
  the branch.
- **A code conflict in a rebase** is not housekeeping. The fold or close agent runs `git rebase --abort` and
  returns the file names; the script stops the card and the lead sends it to the card's Tier.
- **The lead** pushes its planning commits from `.worktrees/tranche-47` by the same protocol, and holds the lock
  folder `lane-main` for each one (§2.2): that tree is also lane `main`'s.
- **`origin/develop` comes in by a merge commit,** at a merge check (§10), never by a rebase of the pushed branch.

## 6. Per-cycle procedure (runs inside the dispatched build agent — §2.2)

**Environment rules, binding in every step:** the §2.1 prefix verbatim. The fix stage runs the same nine steps on
the refuted points.

1. **Base check (a control):** the prefix's first command; the locks; then the lane tip rule. An earlier attempt at
   this card carries on from its pushed work. A first attempt starts at the branch tip. Work of another card that
   is not on origin stops the card.
   ```bash
   git fetch origin --prune
   ME=origin/stc47/<card-id>
   if git rev-parse -q --verify "$ME" >/dev/null; then                # an earlier attempt was pushed: carry on
     git merge-base --is-ancestor "$ME" HEAD \
       || { [ -z "$(git status --porcelain)" ] && <switch> "$ME"; } \
       || { echo 'LANE HOLDS OTHER WORK'; exit 1; }
   else                                                               # first attempt: start at the branch tip
     [ -z "$(git status --porcelain)" ] \
       && [ "$(git rev-list HEAD --not origin/tranche-47 --remotes='origin/stc47/*' | awk 'END{print NR}')" = 0 ] \
       && <switch> origin/tranche-47 || { echo 'LANE HOLDS OTHER WORK'; exit 1; }
   fi
   CARD_BASE=$(git merge-base HEAD origin/tranche-47)
   ```
   `LANE HOLDS OTHER WORK` is `declined`, naming what `git status --porcelain` and
   `git log --oneline origin/tranche-47..HEAD` print. You do not rebase in this stage. In lane `main` the bound
   switch command is `git switch --detach`: the card commits on a detached HEAD in the lead's tree and never moves
   the local branch `tranche-47`.
2. **Disk and load:** `df -h /`; the cargo wait; claim `CARGO_TARGET_DIR`
   (`mkdir -p "$CARGO_TARGET_DIR" && echo $$ > "$CARGO_TARGET_DIR/.reclaim-claim"`). Read `scout.md` and, if there
   is one, `plan.md` in `$HAND`; copy them into `$PACKAGE/artifacts/<epic>/<card-id>/`. For each file the scout
   names, `git diff --name-only <sha>..HEAD -- <path>` with the scout's SHA: a file that moved is read again before
   you trust the plan. Then FILES YOU OWN.
3. **RED:** run the card's acceptance command on the pre-change tree; it must fail for the stated reason and match
   the lead's RED. Then write the failing test; run it; quote the failing line.
4. **GREEN:** the smallest change; run the targeted suites; clippy before the first commit of any `.rs` change. A
   card with a population (`artifacts/epic_0/e0.3/populations.tsv`) works the whole population in this one turn.
   A card that moves the comparison runs it locally with `PCG_PARITY_OUT=$HAND/parity` and does **not** edit the
   lists.
5. **Commit locally** (explicit paths), then the audits on **added lines**, before the first push:
   ```bash
   BASE_BRANCH=$(git merge-base HEAD origin/develop)
   # Identifier audit
   git diff --unified=0 "${BASE_BRANCH}...HEAD" -- src crates apps scripts tests tools data schemas ':!**/__tests__/**' ':!**/*.test.*' \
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
   # Name scan on this card's own commits (decisions.md D-17), and the package-name guard
   git log -p "${CARD_BASE}..HEAD" | python3 -I scripts/name_term_guard.py --scan-stdin --token-shapes
   python3 scripts/package_name_guard.py --baseline scripts/package_name_guard_baseline.json
   ```
   A single-token violation is fixed by a new commit and the audit re-run. A real stub, mock or "Would …" string
   in shipping code, or a guarded word in a pushed commit, is non-self-healable (§8).
6. **Look at your own output.** A screen card: run the app with the `run-desktop` skill, do the action, and quote
   what the screen says; add or update the UI smoke row (`apps/desktop/scripts/ui-smoke/spec.json`, then
   `node apps/desktop/scripts/ui-smoke/render-inventory.mjs`). A print card: make the PDF and read the block you
   changed. An import card: import the file and read the "Import Errors" section. A comparison card: read the rows
   of your population in `$HAND/parity`. A census card: run it, and run it on a planted-error copy; read both.
7. **Verify once at the widest scope the change reaches,** after the last write. A root change:
   `cargo test --locked --no-fail-fast -p <crate>` and the root suites the change reaches. A desktop change: the
   desktop suite (`cd apps/desktop/src-tauri && cargo test --locked`). A frontend change:
   `cd apps/desktop && npm run typecheck && npm test`. A script change: its own tests and
   `bash scripts/verify.sh --quick`. All through the door unless the run is local-only. A merge check runs the full
   verify. **Attribute every `test result: FAILED` to its `Running` line** by name. Do not repeat a clean gate.
   Write `$PACKAGE/artifacts/<epic>/<card-id>/verify.json`: the SHA, each command, its exit code, its `N passed`
   line, its host, its log path.
8. **Receipt** to `$PACKAGE/artifacts/<epic>/<card>_cycle_receipt.md` (§7), every row but the refuters' and the
   fold's. Commit. Unfiltered `git status --porcelain` prints nothing afterwards. Push the card's branch (§5). You
   do **not** edit `kanban.md` or `progress.md`: the close stage does. **The one exception is E7.4 and E7.5,** which
   have no close stage: their build sets its own board row and `progress.md` row, takes the `merge` lock, pushes to
   `tranche-47` by §5, deletes its branch on origin and removes its locks, in the order of §11 steps 6 to 8. A discovered card goes in the receipt and the return
   value; the lead adds it to `kanban.md`, `epic-breakdown.md` and the card-count lines in one commit before the
   next wave.
9. **Report** through the schema: status (`complete | partial | blocked-escalated | declined`), `declined` (every
   criterion you did not attempt; empty when none), SHA, receipt path, `verify.json` path, discoveries. A summary
   in one paragraph.

### 6.1 The other stages

Each is one agent, one turn, with the prefix.

- **board** (`haiku`, read-only: no tree, no lock, no cargo). Run exactly this, from any folder, and return its
  JSON unchanged. Do nothing else: no other command, no edit of the JSON, no summary in its place.
  ```bash
  git -C /home/ubuntu/workspace/repos/codex fetch origin tranche-47 \
    && git -C /home/ubuntu/workspace/repos/codex show origin/tranche-47:docs/stc/stc-47-pcgen-import/artifacts/cycle_0/gen_workflow.py > "$HAND/gen_workflow.py" \
    && git -C /home/ubuntu/workspace/repos/codex show origin/tranche-47:docs/stc/stc-47-pcgen-import/kanban.md \
       | python3 -I "$HAND/gen_workflow.py" --rows
  ```
  If the command exits non-zero, return `rowCount: 0` and no rows; the script stops the wave.
- **scout** (`sonnet`, read-only). Read the card's section and its STC-45 scout plan, if any. Check every claim of
  the plan (a file, a line, a count, a function) at `origin/tranche-47`. Write `$HAND/scout.md`: the SHA read; what
  still holds; what moved, with the command; the file list; the RED command; the open questions and the default of
  `decisions.md` D-14 for each. Return the path, the SHA and the count of claims that moved.
- **plan** (`fable`, read-only; five cards). Read `scout.md`. Write `$HAND/plan.md`: the order of the changes,
  every twin surface the number must move on, the saved shapes touched, the tests that prove each. No code.
- **refute-criterion** and **refute-damage** (`opus`, read-only, no cargo). Your job is to refute. Read the card's
  commits on `origin/stc47/<card-id>`, its receipt, `verify.json` and the logs in `$HAND/logs`. Run again every
  command that needs no build. Write `$HAND/verify-<lens>.json`: `refuted`, and one point per defect with the claim,
  the evidence and the command. A claim you cannot check is a point. Return `refuted`, the point count, the path.
- **fold** (`sonnet`; holds `merge`, which covers the card's fold token, and its build slot). Rebase the lane on `origin/tranche-47`. A code
  conflict: `git rebase --abort`, return `declined`. For `diff`: run both comparison tests once, local, with
  `PCG_PARITY_OUT`; write the two lists, the count, the table and the owner map from the dump; run
  `scripts/oracle_harness/check_difference_table.py` to `OK`. For `sfcensus`: make the census again and strike the
  card's `GAP_CARDS` line. The count goes down or stays; only E0.4 may raise it (`decisions.md` D-10). Commit. Return
  how many rows of the card's population are left.
- **close** (`haiku`; holds `merge`; no cargo, no command over 2 minutes; not run for E7.4 and E7.5; `decisions.md` D-31). In this order: (1) rebase, if no fold
  did. A conflict only in `docs/testing/test-inventory.tsv`, `docs/testing/test-inventory.md`, `kanban.md` or
  `progress.md` is housekeeping: keep every row of both sides
  (`f=<file>; git show :1:$f > $HAND/b; git show :2:$f > $HAND/o; git show :3:$f > $HAND/t; git merge-file --union -p $HAND/o $HAND/b $HAND/t > $f`),
  make `test-inventory.md` again with `python3 scripts/test_inventory.py render` (never merge it by hand), run
  `python3 scripts/test_inventory.py check`, `git add` the files by path, `GIT_EDITOR=true git rebase --continue`.
  A conflict in any other file: `git rebase --abort`, return `partial`; (2)
  `git diff --name-only <sha>..HEAD -- <the files of the card's Files list>` with the SHA of `verify.json` prints
  nothing, else return `partial` with `failedCheck: stale verify` (other cards' merged work and a fold's files are
  not a stale verify); (3) the receipt holds every field name of §7, and `verify.json` holds one row per test run (a
  shell `test` clause of the acceptance chain needs no row when the chain's last line is recorded); (4) copy the
  verdict files and the retro files from `$HAND` into the package and `docs/retro/events/`; fill the receipt's
  refuters, fold and retro rows; (5) `python3 scripts/test_inventory.py render && python3 scripts/test_inventory.py check`;
  (6) set the card's `kanban.md` row: change only the Status column and the last column (`Receipt / SHA`: the receipt
  path, then the code commit SHA); never write in the Plan column. Append the `progress.md` cycle-log row. Then the
  board must still read:
  `python3 -I docs/stc/stc-47-pcgen-import/artifacts/cycle_0/gen_workflow.py --rows < docs/stc/stc-47-pcgen-import/kanban.md >/dev/null`
  exits 0, else fix the row before the commit; (7) commit explicit paths;
  push by §5; delete the card's branch on origin; remove the card's lock folders; (8) `git fetch origin`, then return
  the status written, the SHA, and `onBranch`: true when `git merge-base --is-ancestor <sha> origin/tranche-47` exits
  0. The status is `complete` only when every check passed and the fold left 0 rows; else `partial`, with the failed
  check named.

## 7. Per-cycle receipt schema

`receipts.md §2` holds the schema; this is the same block. C0 compares the two fenced blocks with `diff` and fixes a
difference before launch.

```markdown
# Cycle <card-id> — <epic> / <text>

- **Card ID:** <card-id>   **Run:** <run id>   **Models (build / refuters / fold / close):** <text>
- **RETRO_ACTOR:** stc47-<card-id>-<stage>   **Lane / tree:** <lane> / <path>
- **Commit SHA(s):** <sha>   **Base SHA:** <sha>   **Tokens held:** <list>
- **Files touched:** <list>
- **FILES YOU OWN closure check:** <callers, registrations, second call sites listed before the first write>
- **Scout refresh:** <path>; read at <sha>; <n> claims of the earlier plan moved
- **Acceptance criterion (verbatim from epic-breakdown.md):** <text>
- **RED (pre-change command, exit code, failing line quoted; equals the lead's dispatch-log RED):** <text>
- **GREEN (same command, output, `N passed` line):** <text>
- **Figures:** <value> — <text> — <the exact command> — <scope>
- **Row-count command output:** <the literal output of the count run on this card's own artifact>
- **Population (a card with one):** <n> rows owned in `artifacts/epic_0/e0.3/populations.tsv`; <n> left after the fold; <the exact command>
- **Tests added, with their inventory rows:** <paths>
- **Saved-shape check (a card that changes a saved file):** <the old-file test and its `N passed` line>
- **Names and content:** the name scan's output on this card's commits; no book content, no sample name or content, no guarded word in this receipt or the commits
- **Build scope verified, once:** the exact command run in each workspace touched, its scope, the log path, the SHA and the host (`guest test-01` / `guest test-02`, or `local: <reason>`); every `test result: FAILED` attributed to its `Running` line by name
- **Identifier audit:** OK_NO_BUNDLE_TAGS | <list>
- **Wired-integration four-check audit:** OK_NO_TOKENS · OK_NO_NOOP_HANDLERS · OK_NO_MOCK_LEAKS · OK_NO_WOULD_STRINGS, or the hits
- **Read (screen, print, import, comparison and census cards):** <what was run and read>
- **Refuters:** criterion: <path>, refuted yes | no, <n> points. damage: <path>, refuted yes | no, <n> points. Fix rounds: <n>
- **Movement, four buckets:** closure / reclassification / reachability / measurement-correction
- **Rulings and defaults applied:** <decisions.md section or D-id, and the alternative not taken>
- **Does not cover:** <the shapes this proof does not exercise, with the population and its denominator>
- **Status:** complete | partial | blocked-escalated
- **Remainder (partial only):** <every remaining item by sub-cause; the populations sum to the total>
- **Retro events emitted:** <types and counts, or "none">
- **Discovered cards:** <ids and one line each; the lead adds them to the board>
- **Next-cycle plan:** <text>
```

**The three statuses:**

| Status | Meaning | Effect |
|---|---|---|
| `complete` | the whole assigned population reached the bar; for an `opus` or `sonnet` card both refuters say `refuted: false`; the fold left 0 rows of the card; the closing commit is on `origin/tranche-47` | the card closes; its dependants can start |
| `partial` | part closed, **and every remaining item is named by sub-cause, with populations that sum exactly** | the row stays `in-progress`; the remainder is sent again, whole; dependants wait |
| `blocked-escalated` | an operator ruling is needed: a question this card may not decide | pauses the card and everything that depends on it; blocks closure |

- **Needing more cycles is `partial`, never `blocked-escalated`.** A `partial` whose sub-causes do not sum to its
  total is a `complete` claim in disguise and fails the same way.
- **`declined` is a return value, not a fourth receipt status.** A card that did no work (a dependency is not
  `complete`; the RED does not reproduce; it needs a file it may not write) returns `declined` with the proof. Its
  row is not `complete`, and DoD row 13 counts it as open. The lead corrects the brief and sends it again.
- A receipt that lacks any of `closure check`, `RED`, `Does not cover`, `Refuters` fails the lead's check (§2.2).
  A `fable` card has no refuters; its `Refuters` row reads `none (fable check card)`. The receipt file is named
  with the card id as the board writes it (`E4.13a_cycle_receipt.md`); the card's folder is lower case (`e4.13a/`).
- **MC receipts add:** the epic's retro summary, the lane sweep's found and removed counts, the four-check audit
  over the whole epic's diff, the name scan of `decisions.md` D-17, and the STC-46 test of `decisions.md §8.1`. A
  receipt that applies an operator reply quotes it with its date.

## 8. Self-heal posture

- **Self-healable (fix inline, continue):** a dirty tree from your own card's earlier attempt (read it, keep what
  is right); a single-token audit hit; a `kanban.md`/`progress.md` or appended-file rebase conflict (keep both rows;
  make the rendered twin again); a missing output dir; a build-slot or door wait; exit 75 from the door; a premise
  the pre-change tree already satisfies (return `declined` with the proof).
- **Not self-healable (`blocked-escalated`):** the list in `risks-and-open-questions.md`; two live writers on one
  file; RED → GREEN not preserved; `CLAIM-EXISTS`; a red `test result: FAILED` the card cannot attribute and clear;
  a guarded word, book content or sample content found in a pushed commit; an unclear licence or PI status of a
  record a card must add (`decisions.md` D-5); a rule difference the operator has not ruled (Q-5 (c) was ruled on 2026-12-06, `decisions.md §7.7`; a new one
  goes to the operator).
- **A `## Open blockers` entry in `progress.md` is a request for an operator ruling — not a disposition and never
  a closure path.** Filing one **pauses** the blocked card and everything that depends on it. A blocker between
  the bundle and 100% of its Definition of Done has two dispositions: **clear it** or **raise your hand**. The
  test against a planned deferral (`forward-scope-register.md`): was the scope in the Definition of Done at
  launch? If yes, it is a blocker.
- **Disk:** after every wave, `df -h /` and `git worktree list`; prune a merged, unlocked, clean lane tree and its
  `CARGO_TARGET_DIR` when its lane has no card left. `.worktrees/release-check` and
  `$HOME/cargo-target/release-check` are never pruned by a lane. No `stc46-*` tree is touched.

## 9. Placeholder-resolution checklist

```bash
grep -rn '<[a-z_ -]*>' docs/stc/stc-47-pcgen-import/ --include=*.md
```

Every match must be one of:

- **(a) schema or command tokens** a running card binds. In this file: `<card-id>`, `<card>`, `<cmd>`, `<command>`, `<crate>`,
  `<epic-start>`, `<epic>`, `<lane>`, `<lens>`, `<list>`, `<log>`, `<n>`, `<name>`, `<path>`, `<paths>`,
  `<pattern>`, `<pidfile>`, `<reason>`, `<run id>`, `<scope>`, `<sha>`, `<stage>`, `<switch>`, `<symbol>`, `<text>`,
  `<the exact command>`, `<the script>`, `<the symbols or paths your card names>`, `<tree>`, `<type>`, `<value>`,
  `<what was run and read>`, `<a>`, `<b>`, `<c>`, `<class>`, `<empty dir>`, `<its name>`, `<ids>`, `<key>`, `<scratch>`,
  `<seconds>`, `<skill>`, `<tier>`, `<title>`, `<weapon>`, `<book>`, `<build>`, `<dir>`, `<date>`, `<file>`, `<json>`,
  `<filter>`, `<merged head>`, `<the committed census>`, `<id>`. C0 adds the tokens of the other package files to this class, or fixes
  them;
- **(b) a deferred value with a named resolution point:** `<run>` in `0.47.<run>` → the GitHub run number of the
  first publish after E7.5 merges (§0); `<base>` in the prefix → `tranche-47`'s first commit past `origin/develop`
  at launch (`b7de7a56a5` at authoring), bound by C0; `<launch date>` in §11 → the date C0 records in
  `progress.md ## Run handle`;
- **(c)** anything else is a defect fixed before launch.

C0 runs the gate and pastes the full output in its receipt.

## 10. Epic wrap-up (after every epic; the epic's merge check does it, on `fable`)

1. `python3 scripts/retro.py summary --since <epic-start> --json`; fold the counts and any key that fired more than
   once into the MC receipt; a key firing more than twice gets a non-zero-exit check in the next card that touches
   the area (`AGENTS.md` rule 8).
2. **The other package.** `git merge-base --is-ancestor origin/tranche-46 origin/develop`: when it exits 0 and
   `origin/develop` is not yet in `tranche-47`, the MC merges `origin/develop` in, applies the rule of
   `decisions.md §8.2` to each shared file, makes each generated file again, and pushes. Then the fence figure of §1
   item 8 again.
3. **The name gate** (`decisions.md` D-17):
   `git diff origin/develop...origin/tranche-47 | python3 scripts/name_term_guard.py --scan-stdin --token-shapes`.
4. One full verify, through the door (a merge check may use `--clean`), compared with `artifacts/epic_0/baseline.md`.
   One pass. Every `test result: FAILED` named by suite.
5. The MC writes the **Epic report** block in `progress.md`.
6. Sweep this epic's lane trees, lane branches and build folders only when the lane has no card left. Counts found
   and removed go in the receipt.
7. No PR. The one PR is E7.5's.
8. **Runs.** E0.MC closes Run A and writes `artifacts/epic_0/baseline.md`. Run B has no merge check of its own: when
   E5.MC, E6.MC and the last Run B card are `complete`, the lead dispatches one read-only `fable` agent that writes
   the Run B report and the re-measured projection of Run C; the lead commits it to `artifacts/epic_0/run-plan.md`.
   E4.MC closes Run C. Each report holds the measured cost per card against E0.P's price. A projection past 7 days
   stops before the next run (§12.2).

## 11. Bundle closure epilogue (fires once, as E7; the order is binding)

1. **Final-acceptance scan (E7.1).** Every gate in `acceptance-and-verification.md` holds and every `kanban.md`
   row other than E7.1 – E7.5 is `complete`. **A filed blocker does not satisfy the scan**; nor does `partial`,
   `in-progress`, `todo`, `declined`, `blocked-escalated`, or a `complete` row with part of its criterion deferred.
   The scan runs `bash scripts/verify.sh --release` (local, in the release check's own tree) and the UI smoke rows
   this package added. It files the forward scope: the monster and kit classes past the first three, with E0.1's
   count and command, into `../stc-48-intake.md`; corrections 1 and 2 of
   `decisions.md §10` into `../stc-47-intake.md`. **If anything is short, the cycle stops here:** no retrospective,
   no sweep, **no PR**; report what is short with the command that shows it.
2. **Retrospective (E7.1).** `python3 scripts/retro.py summary --since <launch date> --json` → write
   `docs/retro/pcgen-import-retrospective.md` (raw tally, what the data says, what worked, what did not, changes for
   the next bundle, not covered). **Cite it from `references/README.md` in the same commit.**
3. **Sweep (E7.1) — a gate, before the PR, local and remote.** Every `stc47-*` worktree and every `stc47/*` branch,
   with no exception: lane `main` runs in the lead's tree, so no `stc47-main` tree and no `stc47/main` branch
   exist. Their `CARGO_TARGET_DIR`s; every `stc47/*` branch on origin; the `stc-47-intake` worktree and its branch, local and on origin. **Not** the folders
   `/home/ubuntu/cargo-target/stc47-handoff` and `/home/ubuntu/cargo-target/stc47-locks`: E7.1 still holds
   `lane-main` there, and E7.2 to E7.5 use both; the lead removes them in step 9. A branch merged into
   `tranche-47` is deleted without asking. Counts found and removed go in the receipt. Never `test`,
   `update-index`, `main`, `develop`, a `locked` tree, another bundle's tree or branch, or the release check's tree
   and build folder. The gate, which must print `0 0 0`:
   ```bash
   git ls-remote --heads origin | awk '{sub("refs/heads/","",$2); if ($2 ~ /^stc47\// || $2=="stc-47-intake") n++} END{print n+0}'
   git worktree list | awk '/stc47-|stc-47-intake/{n++} END{print n+0}'
   git branch --list 'stc47/*' 'stc-47-intake' | awk 'END{print NR}'
   ```
   These are the first three clauses of DoD row 12's gate (`acceptance-and-verification.md` G-12), which excludes
   nothing. On 2026-12-06 they print `1 1 1`: the `stc-47-intake` branch on origin, its worktree, and its local
   branch. E7.1 runs the gate before it pushes its own branch `stc47/e7.1` (§6 step 8). That branch, and the one
   of each later E7 card, lives on origin only from the card's push to its merge; the lead's check after each card
   returns (§2.2 item 6) and its run of G-12 in step 9 read `0 0 0`.
4. **Release notes + pointer (E7.2).** Final `release-notes.md` (the `STC-47 INTERIM NOTES` sentinel gone); every
   figure with its command; `python3 tools/release/resolve_release_notes.py --repo-root .` prints that path. The
   pointer rule is `decisions.md` D-19: 0.47 never goes back to 0.46.
5. **Architecture docs (E7.3).** The architecture truth-up tool with `--integration-target develop --receipts-md
   docs/stc/stc-47-pcgen-import/receipts.md --bundle STC-47`; the import, rules-engine and persistence pages; then
   the claims critic: the criterion refuter (`opus`) reads every added line as a claim and checks it in the code.
6. **Graphify (E7.4), last, against the final repo state.** Precondition: unfiltered `git status --porcelain` prints
   nothing and `git rev-parse HEAD` = `git rev-parse origin/tranche-47`. **Never `--force`, never `graphify
   update`.** The receipt says `graphify ran at <sha>`. Node-count guard exit 1 → file the receipt with the SHA and
   the exit code, and do not try another way. **E7.4 has no close stage.** Its build works in this order: it sets
   its own `kanban.md` row and its `progress.md` cycle-log row, commits, and pushes to `tranche-47` by §5 under the
   `merge` lock; it runs graphify at that head; then it makes one more commit, the receipt, which names the commit
   graphify read, and pushes it. Nothing else is committed after graphify. The row's SHA is the commit graphify
   read. The two refuters then read the receipt; their verdict files stay in the handoff folder, where the lead
   reads them (§2.2). A fix after a refuted point runs graphify again at the new head and writes the receipt again.
7. **PR LAST (E7.5).** Re-run step 1's scan with the exemption narrowed to E7.5. **E7.5 has no close stage:** before
   the pull request its build commits its receipt so far and its own `kanban.md` and `progress.md` rows, with the
   status `in-progress`, and pushes to `tranche-47` by §5 under the `merge` lock. Then
   `gh pr create --base develop --head tranche-47`; wait inside the turn on `gh pr checks <n> --watch`, under
   `scripts/wait_for.py` with a limit. The `linux-build-check` workflow must be green: it is the only place the app
   is built (DoD row 10).
8. **Merge and watch (E7.5; operator ruling 2026-11-20).** When every check is green, the lead merges
   `tranche-47 → develop` through this card (`gh pr merge <n> --merge`), then watches the `develop` run of
   `publish-tester-release.yml` to green on all three OSes, with `scripts/wait_for.py --run` and a limit. A red
   publish is a blocker. The operator gates `develop → test` and `test → main`; the lead never opens or merges
   those.
8a. **The merged code goes into the next two trees (E7.6; operator ruling 2026-12-11, `decisions.md §7.12`).** After the
   publish is green, E7.6 merges `origin/develop` into `tranche-48` and `tranche-49`, each only when its tree is clean
   (`epic-breakdown.md` E7.6). Wherever this package exempts E7.5 from a scan before the merge, E7.6 is exempt too.
   The lead's commit in step 9 marks E7.6 `complete` with E7.5.
9. **The lead's last commit and the last folders.** E7.5 commits nothing after the merge; it returns the merge
   commit and the publish run id. After it returns, the lead makes the one commit that marks E7.5 `complete` in
   `kanban.md` and writes the merge commit and the publish run in `progress.md` (it touches only those two files),
   and pushes it. Then the lead removes `/home/ubuntu/cargo-target/stc47-handoff`,
   `/home/ubuntu/cargo-target/stc47-locks` and the build folder `/home/ubuntu/cargo-target/stc47-main`: no card
   is left to use them. Last, it runs G-10's third part, G-12 and G-13 from `acceptance-and-verification.md` at
   that commit and pastes the three outputs in `progress.md`. G-12's branch and tree clauses have held since E7.1;
   no tree or branch is removed here. When the three pass, the lead records the close date for STC-46's L-2 in
   `forward-scope-register.md` F-4 and tells the operator once.
10. Stop.

## 12. Standing rules

### 12.1 Carried rules

| Rule | Statement | Checked by |
|---|---|---|
| The lead never executes | every code change is a dispatched `agent()` call | §2.2; `git log --format='%an %s' origin/tranche-47` against the dispatch log |
| Every `agent()` names its model | on the same line | §2.4 rule 9, command 1 |
| Merge checks are on the top tier | every `*.MC` row's Tier is `fable` | `awk -F'\|' '$2 ~ /MC/ && $4 !~ /fable/' kanban.md` prints nothing |
| Haiku holds no long run | the board read and the close stage only | §2.4 rule 9, command 4 |
| The script reads the board | dispatch only when every `Depends on` is `complete` | the prefix; the board read at each wave |
| Resume by run id; the board decides | a `complete` card is never sent again | §2.4 rule 8; `progress.md ## Run handle` |
| One writer per tree; never `git stash` | lane trees, lock folders; lane `main` is the lead's tree, under the `lane-main` lock | the prefix's first command; `git status --porcelain` before every write |
| Three cargo processes on the box | shared with STC-46; guests first; never wait for a guest | `scripts/run_tests.sh --usage`: a `local: guest free` line is a defect |
| Zero tests is a fail | receipts quote the `N passed` line | the criterion refuter |
| RED before dispatch | exit 0 refuses dispatch | `progress.md ## Dispatch log` |
| Two refuters before a merge | every `opus` or `sonnet` card; different lenses; no verdict is not a pass | the receipt's `Refuters` row |
| Name the population | every "Does not cover" names the population and its denominator | the criterion refuter; MC review |
| Every figure with its command | counts by `awk` or Python, never `grep -o` | the criterion refuter |
| Re-count at discovery | a discovered card updates the three count lines in one commit | DoD row 13's row count |
| Tests named by what they check | no package or card id in a test or file name | `scripts/package_name_guard.py` |
| A new test adds its inventory row | `docs/testing/test-inventory.tsv` | `python3 scripts/test_inventory.py check` |
| No game names in new work | `decisions.md` D-17 | the name scan, per card and per merge check |
| The oracle by its variables | `$PCGEN_CORPUS_ROOT`, `$PCGEN_REPO_DIR`; never a literal path | `bash scripts/verify.sh --local --only preflight-oracle`; the damage refuter |
| Print the rule, do not simulate | engine rows only; no die is rolled | the damage refuter |
| A wait has an existence check and a limit | `scripts/wait_for.py` | the prefix |
| Look it up before asking | a question to the operator names what `grep` and `graphify query` found | `progress.md ## Operator questions` |
| One verify per change set | do not repeat a clean gate | §6 step 7; the close stage's check 2 |
| The closure includes the sweep | local and remote, before the PR | §11 step 3 |
| Graphify runs last | on a clean tree equal to `origin/tranche-47` | §11 step 6 |
| Done is every gate **and** every card | a filed blocker is not done | §11 step 1; DoD row 13 |

### 12.2 The 7-day rule and the 1.5 rule

When a ruling or a discovery multiplies a population by more than 1.5 times a figure in
`artifacts/epic_0/run-plan.md`, or a projection passes 7 days, the lead stops dispatch, measures again (one
read-only `fable` re-plan agent), rewrites `run-plan.md` with a date, and files the question in `progress.md`;
dispatch resumes on the operator's reply. The first E4.13 card to finish is the first measurement of that group:
its cost against E0.P's price by rows decides whether the 1.5 rule fires. No run passes 7 days without a re-plan.

## Cross-references

- The chassis `templates/workflow-instruction-template.md` (source); `../stc-46-rule-packs/workflow-instruction.md`
  (shape); `../stc-45-abilities-feedback/artifacts/epic_4/scout/` (the 26 scout plans:
  `ls docs/stc/stc-45-abilities-feedback/artifacts/epic_4/scout | awk 'END{print NR}'`).
- `scope-draft.md`, `decisions.md` (§5 the execution model, §8 the rule with STC-46), `kanban.md`,
  `epic-breakdown.md`, `acceptance-and-verification.md`, `receipts.md`, `technical-requirements.md`,
  `risks-and-open-questions.md`, `forward-scope-register.md`, `progress.md`.
- `../../governance/blocker-closure-doctrine.md`, `../../governance/deferral-revisit-doctrine.md`,
  `../../governance/no-stub-mvp-doctrine.md`.
- `../../retro/sd36-retrospective.md` (the memory stop, the Haiku wait), `../../retro/sd37-retrospective.md`
  (resume with parallel lanes).
