---
title: STC-52 — workflow instruction
artifact_type: workflow-instruction
bundle_id: STC-52
date: 2027-01-02
---

# STC-52 — workflow instruction

> **OPERATING METHOD.** The lead session dispatches every card through a `Workflow` run: one agent call per card, in
> the card's own git worktree, with the model set by name on the call. The lead never edits shipping code. It writes
> only this package's planning docs (`progress.md`, `youtrack.md`, `decisions.md`, the docs of this folder). **The
> cards live in YouTrack** (`youtrack.md`): the card agent moves its own card `Open` -> `In Progress` -> `Done`. A
> dispatched agent gets one turn: it waits for slow work inside the turn, and it commits and pushes before it ends,
> even a partial result. Dispatch first, report second: the lead never ends a turn with a ready card not dispatched.

Words used: **card** = one unit of work of `epic-breakdown.md`, section 4. **Lead** = the session that runs the
package. **Door** = `scripts/run_tests.sh`. **Picker** = `scripts/affected_tests.py`. **Receipt** = the card's record
of what it did, section 8. **P cards** = the six cards for the operator's problems P1 to P5: E1.1, E1.2, E2.1, E2.2,
E2.3, E2.4. **Checkpoint** = one of the four fixed times of ruling 12, section 10. **Planning cut-off** = the fixed rule of
section 10 that moves the open planning cards when E7.1 is complete.

## 0. Package at a glance

- **Branch:** `tranche-52`, cut from `origin/develop`. Cards land on it; the lead merges it into `develop` at closure.
- **Board:** `Codex STC-52`. The Epic and the work cards are not made yet; `youtrack.md` is the plan for that step.
- **Cards:** 26 cards in 7 epics
  (`python3 -c "import json;d=json.load(open('docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/card-plan.json'));print(len(d['epics']), d['card_count']['all'])"`
  prints `7 26`).
- **Map:** `epic-breakdown.md`, section 1 (waits and tiers) and section 3 (files with more than one owner, and their
  order).
- **The end:** early Sunday 2027-01-03 (the operator). The package reads that as about 11:00 UTC, an estimate
  (`scope-draft.md`, "Time"). The four checkpoints of section 10 are fixed times.
- **Version:** `0.52.<build>` (`decisions.md` D-38). Card E7.2 moves the version surfaces to `0.52.0`. The build
  number is set by the build after the merge; it goes on from the last build and never resets. The newest builds at
  package build: `gh release list --limit 3` printed stable `v0.51.212`, beta `v0.51.211`, alpha `v0.51.210`
  (2027-01-02).
- **No graph card:** no, by default; the operator may change it (`decisions.md` D-37).

## 1. Preflight (the lead, at go and at every resume)

Each line names its expected output. The lead writes the output in `progress.md` at go. A failed line stops the go.
The column "At package build" is what the command printed on 2027-01-02 UTC in the `tranche-52` worktree.

| # | Check | Expected | At package build |
|---|---|---|---|
| 1 | `git status --porcelain`; `git fetch origin && git status -sb` | empty; no ahead, no behind | holds after the package commit |
| 2 | `git merge-base --is-ancestor origin/develop origin/tranche-52; echo $?` | `0` (develop is inside the branch) | `0` |
| 3 | `git worktree list`; `git ls-remote --heads origin 'stc52/*' \| wc -l` | no `stc52-<card>` worktree, or only known ones; `0` branches at go | none but the intake tree `stc52-intake`; `0` |
| 4 | `df -h --output=avail $HOME \| tail -1` | at least 24 G per cold build that will run (`AGENTS.md`, "Concurrency and Measurement") | `657G` |
| 5 | `bash scripts/fetch-pcgen-oracle.sh --check; echo $?` | `0` (the checkout is at the pin of `scripts/pcgen-oracle-pin.env`) | exit 0, by `technical-requirements.md`; not run again at this step |
| 6 | `ls -t "$HOME"/workspace/outbox/codex/samples/*.pcg \| head -1` and `grep -a -c '^SPELLNAME:' <that file>` | a file; `3` (the druid sample) | a file is there; the count is the intake's, not run again at this step |
| 7 | `ls scripts/run_tests.sh scripts/affected_tests.py scripts/test_inventory.py scripts/merge_pr.sh scripts/retro.py scripts/name_term_guard.py apps/desktop/scripts/ui-smoke/run.mjs` | all seven exist | all seven |
| 8 | `command -v Xvfb xdotool node` | three paths | three paths |
| 9 | `grep -n 'MAX_CARGO=' scripts/run_tests.sh` | the limit of 3 | `MAX_CARGO=${RUN_TESTS_MAX_CARGO:-3}` |
| 10 | `ls ~/.local/bin/stc50-lease ~/.config/codex/test-broker.token` | both exist (the fast lane, section 4). If one is missing the fast lane is off and every run goes through the door on the host; that does not stop the go | both exist |
| 11 | `gh auth status`; `gh pr list --head tranche-52 --state all --json number,state` | logged in; `[]` before closure | `[]`; `gh release list` worked, so `gh` is logged in |
| 12 | YouTrack: the read-back of `youtrack.md`, section 4 | the Epic and 26 cards, all `Open`, on the board | not made yet: the cards step is next |
| 13 | `python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/plan_check.py check` and the same with `breakdown-check` | two lines that start with `ok` | both `ok` |
| 14 | `date -u` against the checkpoint times of section 10 | the lead writes which checkpoint is next | `Sat Jan  2 04:17 UTC 2027`: C0 is next |
| 15 | `progress.md`, "Operator replies" | the operator's go | the operator's request for this session: build the package, then start a workflow |

## 2. Orchestration

### 2.1 Limits

- **Ready.** A card is dispatched only when: every card in its `depends_on` is `Done` in YouTrack; no card of its
  "Never at the same time as" line is `In Progress`; it is not listed in `progress.md`, "Open blockers"; and no
  checkpoint has moved it out. One wait is met in another way: E7.2's wait for E4.3 is met when E4.3's receipt says
  `partial` and its "Remainder" names item 5 only (section 8). A card that a checkpoint or the planning cut-off
  moved is taken out of every `depends_on` list by the lead in the same step, so it holds no one.
- **The start list keeps this rule.** E1.1 and E3.5 are not on each other's line. E3.5 starts on its own files and
  takes `character_hub.rs` only by the lead's turn, after E1.1.
- **Order when more cards are ready than lanes.** First goal first: P cards, then E3, then E4, then E5 and E6
  (`decisions.md` D-2). The first goal always gets a free lane before the second.
- **Lanes.** At most 8 card agents at one time (the lead's pick: it is the size of the start list of
  `epic-breakdown.md`, section 1). At most 3 of them hold cargo at one time; the door enforces that, not the lead.
- **One holder per file that is held by turn.** The waits and the "Never at the same time as" lines hold the order
  of every file of `epic-breakdown.md`, section 3, that has an order (`->`). The rows marked "shared by merge" are
  not held by turn: two architecture pages, the test inventory and `progress.md`. Cards that write them may run at
  the same time; each edits its own lines and solves a conflict at its merge (section 5). `apps/desktop/src-tauri/src/character_hub.rs` is held by one card at a time, in
  the order E1.1, E3.5 (only if its probe needs the file), E3.3, E3.4. The lead gives the turn for a file; a card
  does not take it.
- **Models.** The tier column of `epic-breakdown.md`, section 1. Every `agent()` call sets `model` by name: `opus`
  for code and review, `sonnet` for mechanical work, `haiku` for housekeeping. An omitted model inherits the lead's.
- **Cargo.** At most 3 cargo runs at one time on this host (`grep -n 'MAX_CARGO=' scripts/run_tests.sh`). **Exit 75
  is a slot wait, not a result:** no test ran; run the step again. **Exit 77** is the door refusing a wide run: that
  is the rule.
- **Screen runs.** Until E4.1 is `Done`, one screen run at a time on this host; the lead gives the turn. A cold run
  sets `RUN_DESKTOP_LAUNCH_TIMEOUT=3600`.
- **A run that would go past 7 days is planned again before it starts.** This package ends in under 2 days.

### 2.2 Dispatch prefix (every card agent's prompt starts with this, word for word)

`<card id>` is the id of `epic-breakdown.md` (for example `E2.1`). `<key>` is the card id in lower case with `-` for
`.` (for example `e2-1`). `<CODEX-n>` is the card's id in `youtrack.md`, section 2. `<n>` is the epic digit.

```text
STC-52, card <card id> = <CODEX-n>. Package: docs/stc/stc-52-pathfinder-fixes-and-system-parts/. Read AGENTS.md first.
Then read only: your card in YouTrack and in epic-breakdown.md section 4; epic-breakdown.md section 3; the
decisions.md entries your card names; the scout record your card names; your card's row of
acceptance-and-verification.md section 1, with the short forms above it; workflow-instruction.md sections 4 to 9.
You are the only writer in your own tree. You get one turn.
 1. YouTrack start: get_issue <CODEX-n>. If it is Done, or progress.md "Open blockers" lists your card, stop and tell
    the lead. Else set State = In Progress and comment "Started. Worktree stc52-<key>. Base <short SHA of
    origin/tranche-52>." A tag needs-todd alone does not stop you: the questions O-1 to O-15 carry it, and you work
    on the pick that decisions.md "Open for the operator" names. Never print the key.
 2. Own tree, from the tranche-52 worktree: git fetch origin && git worktree add ../stc52-<key> -b stc52/<key>
    origin/tranche-52. Work only in that tree. Check the base, with an exit code, not by eye:
    git merge-base --is-ancestor origin/tranche-52 HEAD || { echo WRONG BASE; exit 1; }
    Before your first write: git status --porcelain is empty; if it lists a file you did not make, stop and report.
    Never: git stash, git add -A, git add ., a rebase, a push with a force flag (--force, --force-with-lease, -f, a
    '+' refspec), a push to develop, test or main. Never touch another branch or another worktree.
 3. Disk: df -h --output=avail $HOME | tail -1 shows at least 24 G before a cold cargo build; else stop and tell the
    lead.
 4. Cargo: export CARGO_TARGET_DIR=$HOME/cargo-target/stc52-<key> (one folder per agent per tree; never under /tmp;
    never another agent's folder; never $HOME/cargo-target/release-check). Delete it when the card ends:
    rm -rf $HOME/cargo-target/stc52-<key>. At most 3 cargo runs at one time on this host: the door counts them.
 5. Write only the files under "Owned files" of your card, your receipt, your retro event file, one line of
    progress.md (step 17) and, for a new test file, the two test-inventory files (step 11). In a file of
    epic-breakdown.md section 3 you edit only the functions or lines named for your card.
    apps/desktop/src-tauri/src/character_hub.rs has one holder at a time: if your card owns part of it, start on it
    only when the lead's prompt says the file is yours now. A proof that names a file you do not own: stop, report
    the file and the exact change, and wait for the lead. Do not edit it. Stage named paths only.
 6. Test first: write or change the failing test, see it fail for the stated reason, then make the smallest change
    that makes it pass. The receipt shows red and green, with the commands and their exit codes. A docs-only card
    (E5.3, E6.2, E6.3, E6.5) has no red step and says so.
 7. Tests. Start with python3 scripts/affected_tests.py --base origin/tranche-52 and paste its output in the receipt.
    It prints commands and runs nothing; it searches by name and can miss a test. Run what it prints, plus the
    "Tests" lines of your card, plus what you know reads your change.
    Front end: a new worktree has no node_modules. Before your first npm command, once:
    (cd apps/desktop && (test -d node_modules || npm ci --silent)). An npm test or typecheck that fails before
    this install is not a red test: the runner prints FAIL for every file when tsx is missing.
    Where they run:
    - Fast lane, tried first, only for a cargo run that reads no operator sample: commit, then
      LEASE_WAIT=60 ~/.local/bin/stc50-lease <the cargo command> (LEASE_TARGET=desktop for the desktop crate). It
      sends the HEAD commit only to test-01 or test-02; files written there are lost. Exit 75 (no machine) or exit
      255 (the connection dropped): nothing is proven; run the same command at once through the door on this host.
      Never wait for a guest and never lease a second time for that step. Never print the broker token.
    - The host, always valid: scripts/run_tests.sh -- <command>. Every run that reads the druid sample, every screen
      run, every cargo run of the converter (sheet_rule_convert) and every run that is not cargo goes here.
    Not in a card, here or leased: the slow tier (scripts/slow_tier.py), the full set, scripts/verify.sh --release,
    scripts/verify.sh --quick. Exit 3 of the picker names a file most tests read: write the file in the receipt and
    tell the lead; the PR check is that full run. Exit 75 from the door = a cargo slot wait, no test ran: run it
    again. Exit 77 = the door refused a wide run: do not set RUN_TESTS_WIDE_REASON yourself, unless your card's
    "Tests" line gives the reason text. The receipt names, for each run, where it ran.
 8. A screen or print criterion is proven on the built app or the printed page (workflow-instruction.md section 6),
    not by a unit test alone. apps/desktop/scripts/ui-smoke/spec.json is E7.1's: name the rows you break or need in
    your receipt, do not edit the file. One screen run at a time on this host until E4.1 is Done: ask the lead.
 9. The druid sample is the newest file of ls -t "$HOME"/workspace/outbox/codex/samples/*.pcg | head -1. Read it,
    never copy it or its content into the repo, and never write its character's name anywhere: it is "the druid
    sample". PCGen only through $PCGEN_REPO_DIR and $PCGEN_CORPUS_ROOT (bash scripts/fetch-pcgen-oracle.sh), never a
    literal path; a figure from PCGen data names the pin of scripts/pcgen-oracle-pin.env. Converted data is written
    by the program, never by hand.
10. Names. No package number and no card id in code, in a test name or in a file name (STC-52, stc52, CODEX-<n>,
    E2.1). A test file is named by its role. No brand name of another publisher in anything you write; Pathfinder,
    Starfinder and PCGen are allowed; a pack is a "rule pack". The third built-in system is never spelled: "the
    third built-in system". No key, no token, no art, logo, cover or PDF of a publisher.
11. A new, moved, renamed or deleted test file changes its row of docs/testing/test-inventory.tsv in the same
    commit; then python3 scripts/test_inventory.py render && python3 scripts/test_inventory.py check. You merge that
    file yourself at your merge (step 16).
12. Audits on your diff, before your first write and again at the end: workflow-instruction.md section 7. Output
    pasted in the receipt.
13. Every figure you write carries the command that gives it, in the same paragraph, and says what it counts. Count
    with awk or wc, not grep -o. A figure with no command is marked "estimate" in the text. A cause you did not
    prove is written as a guess. Say plainly what your proof does not cover.
14. Retro events at the moment they happen, not at the end: RETRO_ACTOR=stc52-<key> python3 scripts/retro.py <type>
    ... (python3 scripts/retro.py help <type>). A correction needs --verified-by. Every YouTrack step that fails or
    needs a workaround is a note with --tag youtrack. Commit your event file with your work.
15. Receipt: docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_<n>/<card id>_cycle_receipt.md, in the
    form of workflow-instruction.md section 8. Its status is one of three: complete, partial, blocked-escalated.
16. Land by a merge, never a rebase: commit with named paths; then git fetch origin && git merge --no-edit
    origin/tranche-52 && git push origin HEAD:tranche-52. On a rejected push repeat fetch, merge, push, up to 5
    times; then stop and report. A conflict in docs/testing/test-inventory.tsv: take the branch's file
    (git checkout origin/tranche-52 -- docs/testing/test-inventory.tsv), add your row again, render and check
    again. Never merge the rendered page by hand. Commit messages end with the
    Co-Authored-By and Claude-Session lines the lead gives you.
17. progress.md: after a fetch, append one line to "Cycle log": date and time (date -u), your card id, your status,
    your commit SHA, your receipt path. Nothing else in that file is yours.
18. YouTrack end. Only when the receipt says complete and the work is on origin/tranche-52: comment the receipt
    path, the commit SHA and the tests that went red then green; then State = Done. Never Verified (the
    operator's). partial: comment what closed and what remains, each item by cause; State stays In Progress.
19. A ruling only the operator can give: comment on your card the context in 3 sentences, at most 3 options and
    your pick; add tag needs-todd; set State back to Open; write the receipt as blocked-escalated; push; end. Needing
    more time is partial, never blocked-escalated. A bug you find that is not on P1 to P5 and not on the druid
    sample: report it to the lead with the command that shows it; do not fix it.
20. Wait for slow work inside your turn: run it in the foreground, or poll a background job with sleeps. A run that
    can pass 10 minutes (a cold build, sheet_rule_convert -- --check, a screen run) starts with nohup and a log
    file, and you poll it with a time limit and a check that the process still exists. Never end the turn waiting
    to be woken. Commit and push before you end, always, also for a partial result. Delete your CARGO_TARGET_DIR.
    Report to the lead: card, status, files, commit SHAs, audit results, red and green, receipt path, found work.
```

### 2.3 Script shape

```js
export const meta = { name: 'stc-52', description: 'STC-52 Pathfinder fixes and system parts; cards in YouTrack',
  phases: [{title:'E1'},{title:'E2'},{title:'E3'},{title:'E4'},{title:'E5'},{title:'E6'},{title:'E7'}] }
// cards = card-plan.json epics[].cards[] with {id, tier, depends_on, collides_with}; yt = youtrack.md section 2.
// Loop: at each pass, first run section 10 if a checkpoint time has passed. Then pick the ready cards of
// section 2.1, first goal first, up to 8, and run each as
//   agent(prefix(card) + cardText(card), { model: card.tier, label: card.id, phase: epicOf(card) })
// in parallel(). Each agent makes its own worktree (prefix step 2). After each result the lead does section 2.4,
// then picks again. E7.1, E7.2 and E7.3 run one after the other, after the cards they wait for.
// The result is a typed object: { status: 'complete' | 'partial' | 'blocked-escalated', commits: [...],
// receipt: '<path>', found: [...] }. The gate reads result.status and the receipt file, never the prose.
```

The result of each call is checked against the receipt on `origin/tranche-52` and the card in YouTrack (section
2.4), never against the agent's prose. A card whose receipt is `partial` is dispatched again with the remainder as
its task. Not so a card that is `partial` by plan (section 8): E4.3 with only item 5 open is not dispatched again;
its item 5 is done by the lead in E7.3. E3.5 with the pick screen open is not dispatched again before the
operator's answer. A `blocked-escalated` card waits for the operator; the cards that do not depend on it go on.

### 2.4 The lead's reconcile (after every card, and at resume)

1. `date -u`. If a checkpoint time of section 10 has passed and its line in `progress.md`, "Checkpoints", is empty,
   run that checkpoint first.
2. `git fetch origin && git log --oneline origin/tranche-52 -5`: the card's commits are on the branch. A final
   message that names an intention and no commit is a stall, not a result.
3. YouTrack `search_issues`, query `subtask of: <the Epic>`, with State. Against the receipts under `artifacts/`:
   - receipt `complete`, card not `Done`: set the card, log a retro `correction` (`--verified-by` the two reads);
   - card `Done`, no receipt or a receipt that is not `complete`: reopen the card, comment, log a `rework`;
   - card `In Progress` with no live agent: set it back to `Open`; dispatch it again unless "Open blockers" lists it.
4. A card that reported a file it does not own (prefix step 5): the lead gives the turn in the order of
   `epic-breakdown.md`, section 3, or changes the card plan first (`card-plan.json`, then `epic-breakdown.md`, then
   `plan_check.py check`).
5. Found work: section 2.6.
6. Update `progress.md`: the status matrix, "Open blockers", "Discovered". Then dispatch the next ready cards in
   the same turn: a landed card triggers the next dispatch.
7. Disk and trees: `df -h --output=avail $HOME | tail -1` and `git worktree list`. Remove a finished card's
   worktree and build folder once `git log origin/tranche-52..stc52/<key>` prints nothing. Never remove a tree an
   agent still uses.

### 2.5 Ruling needed

Two kinds, and they differ.

- **A question with a pick (O-1 to O-15, `decisions.md`, "Open for the operator").** It is a comment on its card,
  and the card carries the tag `needs-todd` so that the operator sees it. The card is dispatched all the same and
  works on the pick. The receipt and the release notes name the pick. When the operator answers, the lead copies the
  answer into `progress.md`, "Operator replies", with its date, writes it in `decisions.md`, and takes the tag off
  when no other question is open on that card. An answer that differs from the pick after the card is `Done` is a
  new card.
- **A ruling that stops a card (`blocked-escalated`, prefix step 19).** The lead lists the card in `progress.md`,
  "Open blockers", with what blocks, what was tried and the ruling needed. A listed card is not dispatched, and the
  cards that depend on it wait. The others go on. When the operator answers, the lead removes the entry, copies the
  answer, and dispatches the card again.

What holds a card is the list "Open blockers", not the tag.

### 2.6 Found work

A bug found during the run stays in STC-52 only if it is on P1 to P5 or on the druid sample (`decisions.md` D-4).

- **It stays:** `create_issue` project `CODEX`, type `Task`, parent the Epic, state `Open`, summary
  `Found in <card id>: <what>`, description with the command that shows it and its output; on the board; `relates
  to` the card that found it. The lead sets its waits, its owned files and its tier, adds it to `card-plan.json`,
  `epic-breakdown.md`, `youtrack.md` section 7 and `progress.md` "Discovered", and dispatches it like a plan card.
  If it blocks the Definition of Done it is a blocker (section 9), never parked.
- **Every other found bug:** a card of type `Task`, state `Open`, with the tag `STC-53-intake`, not under the Epic
  and not on the board; one line in `progress.md` "Discovered".

## 3. Per-card procedure (inside the dispatched agent)

1. YouTrack start (prefix step 1).
2. Own worktree, base check with an exit code, clean status (prefix step 2).
3. Audits on the empty diff (section 7).
4. Read the card and its scout record. Repeat the scout's steps first: a scout's cause is a reading of code, not a
   proof, and its line numbers are of commit `6e652fbbff3`. If the cause is another, stop and report.
5. Test first: red for the stated reason, then green (prefix step 6).
6. The picker and the tests (prefix step 7). For a screen or print criterion, section 6.
7. Audits on the final diff (section 7); each prints `OK_*` or nothing.
8. The receipt (section 8).
9. Land on `tranche-52` by a merge (section 5); one line in `progress.md`.
10. YouTrack end (prefix step 18). Delete the card's `CARGO_TARGET_DIR`.
11. Report to the lead (prefix step 20).

## 4. Environment and test lanes

The full text is `technical-requirements.md`, "Prerequisites" and "Test lanes".

- **Fast lanes, tried first:** the test guests `test-01` and `test-02`, through the test broker's wrapper
  `~/.local/bin/stc50-lease` (its token is in `~/.config/codex/test-broker.token`; never printed). Only for a cargo
  run that reads no operator sample. `LEASE_WAIT=60` is the lead's pick for the seconds to wait for a machine.
  `LEASE_TARGET` is `root` or `desktop`, the warm build folder. A leased machine gets the HEAD commit only.
- **A guest is never a reason to wait.** Exit 75 (no machine) or 255 (the connection dropped, CODEX-473): the same
  command runs at once through the door on this host.
- **The host is always a valid lane,** through the door, under the limit of 3 cargo runs at one time. The door's own
  guest list is empty on this host
  (`awk -F= '/^RUN_TESTS_GUESTS/{print ($2=="\"\"")?"empty":"set"}' ~/.config/codex/test-guests.env` printed `empty`
  on 2027-01-02), so a run through the door runs here.
- **Host only:** a run that reads the druid sample, a screen run, a converter run, a run that is not cargo.
- **The picker first, in every card:** `python3 scripts/affected_tests.py --base origin/tranche-52`.
- **The wide check is GitHub's:** `.github/workflows/pr-tests.yml` on the pull request into `develop`. No card runs
  the slow tier, the full set or a release check (`AGENTS.md` rule 10).
- **Build folders:** `$HOME/cargo-target/stc52-<key>`, one per agent per tree, never under `/tmp`, deleted at the
  card's end. No agent uses or prunes `$HOME/cargo-target/release-check`.
- **Retro actor:** `RETRO_ACTOR=stc52-<key>` for a card; `RETRO_ACTOR=stc52-lead` for the lead.
- **Node and Rust** through the repo's toolchain. `bash scripts/fetch-pcgen-oracle.sh` sets `PCGEN_REPO_DIR` and
  `PCGEN_CORPUS_ROOT` and checks the pin.

## 5. Landing a card on `tranche-52`

- The card agent lands its own branch: `git fetch origin && git merge --no-edit origin/tranche-52 && git push origin
  HEAD:tranche-52`. A merge, never a rebase, never a force push. On a rejected push, repeat fetch, merge, push, up
  to 5 times; then stop and report.
- Files with more than one owner that are held by turn land in the order of `epic-breakdown.md`, section 3. The
  waits and the "Never at the same time as" lines make that order: the next holder is not dispatched before the
  last one is `Done`.
- Files shared by merge (`docs/architecture/desktop-app.md`, `docs/architecture/testing.md`, the test inventory,
  `progress.md`) have no order. Cards that write them may run at the same time. Each edits only its own lines; the
  card that merges second solves the conflict at its merge and keeps the other card's lines.
- **`docs/testing/test-inventory.tsv` is merged by the card that adds the row,** at its own merge, after a fetch
  (`decisions.md` D-22). It adds its row and runs `python3 scripts/test_inventory.py render` and
  `python3 scripts/test_inventory.py check`. On a conflict it takes the branch's file, adds its row again and renders
  again. The rendered page is never edited by hand.
- `progress.md`: each card appends one line to "Cycle log" at its merge, after a fetch. The lead writes the rest.
- `decisions.md`: one writer at a time. The lead gives the turn to E6.2 and writes nothing there until E6.2 has
  landed.
- After the push: the card branch and its worktree go when `git log origin/tranche-52..stc52/<key>` prints nothing.

## 6. UI evidence

A screen or print criterion is proven on the built app or on the printed page, not by a unit test alone.

- **Screen:** a screen-test run through the door, once per code state, with its result file in the receipt:
  `scripts/run_tests.sh -- bash -c 'cd apps/desktop && (test -d node_modules || npm ci --silent) && RUN_DESKTOP_AGENT=stc52-<key> node scripts/ui-smoke/run.mjs --only <row id>[,<row id>] --out $HOME/smoke-stc52-<key>'`.
  The agent name and the out folder are this package's choice, in the form STC-51 used. A card runs existing rows
  only. No workflow runs the screen tests (`grep -n -E 'ui-smoke' .github/workflows/*.yml` prints nothing), so they
  run here.
- **`spec.json` has one writer, E7.1.** A fix card names in its receipt the rows it breaks and the rows it needs.
  E1.2 breaks the rows that click Create by design; they stay broken until E7.1.
- **Print:** the printed page (PDF) the run makes, named in the receipt. E2.4 renders the druid sample's sheet once
  by hand and writes the page count.
- **The druid sample by hand** (E2.3, E2.4): imported once on the host, read, and the counts written in the receipt
  with their commands. It is a check by eye, not a gate.

## 7. Audits (the dual-audit gate, on the card's diff, before and after)

```bash
BASE=$(git merge-base HEAD origin/develop)
# 1. Bundle-tag leaks (the overlay's token list; no trailing \b on purpose)
git diff --unified=0 "$BASE"...HEAD -- . ':!docs/stc' ':!docs/retro' | grep -nE '^\+.*\b(sd[0-9]+_|SD[0-9]+_|Sd[0-9]+|t_[0-9a-f]{8,})' || echo OK_NO_BUNDLE_TAGS
# 2. No-stub tokens in shipping code (the overlay's token list)
git diff --unified=0 "$BASE"...HEAD -- crates src apps scripts ':!**/*.test.*' | grep -niE '^\+.*\b(STUB|MOCK|placeholder|not yet implemented|todo|fixme|hack)\b' || echo OK_NO_TOKENS
# 3. Package numbers and card ids in code
git diff --unified=0 "$BASE"...HEAD -- crates src apps scripts | grep -nE '^\+.*(STC-?52|stc52|CODEX-[0-9]+|\bE[1-7]\.[0-9]\b)' || echo OK_NO_PACKAGE_NAMES
# 4. Name guard, on this card's own lines
git diff -U0 origin/tranche-52... | python3 scripts/name_term_guard.py --scan-stdin
```

The develop base shows the whole branch, so it also shows every earlier card's lines. Run audits 1 to 3 a second
time with `BASE=origin/tranche-52` for this card's own lines; paste both runs in the receipt. Then the four checks
of `docs/governance/no-stub-mvp-doctrine.md`, "Per-cycle audit", with `"$BASE"` in place of `develop`, output pasted.
A docs-only card runs audits 1 and 4 and says that 2, 3 and the four checks have no code to read.

**Write scope:** `git diff --name-only origin/tranche-52...HEAD` names only the card's owned files, its receipt,
its retro event file, its line of `progress.md` and the two test-inventory files. Any other file fails the card.
The write-scope check of E5.2 is built in this package and first used in STC-53 (`decisions.md` D-28); it does not
guard these cards.

## 8. Receipt

Path: `docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_<n>/<card id>_cycle_receipt.md`, `<n>` from
1 to 7. The first card of each epic makes its folder. The line `- **Status:** <status>` is written exactly so: the
checkpoint commands of section 10 read it.

```markdown
# Cycle <card id> — <epic title>

- **Card ID:** <CODEX-n>
- **Commit SHA:** <sha>
- **Files touched:** <list>
- **Audits:** the four lines of section 7, both bases, and the four no-stub checks, output pasted
- **Acceptance criterion:** <the "Done when" list of epic-breakdown.md section 4, word for word, each item marked held or not>
- **Picker output:** <python3 scripts/affected_tests.py --base origin/tranche-52, pasted>
- **Red then green:** <test names; the failing output and exit code; the passing output and exit code; where each ran>
- **Figures + their re-derive commands:** <every number, with its command and what it counts>
- **Row-count command output:** <the literal output of the count on this card's own artifact; "none" if it has no count>
- **Build scope verified:** <what ran, its result, the SHA it ran at; what was left to the PR check>
- **UI evidence:** <screen-test row and result file, or the printed page; "none: no screen or print criterion">
- **Movement, four buckets:** closure / reclassification / reachability / measurement-correction
- **Operator questions worked on a pick:** <O-n and the pick; or none>
- **YouTrack:** <final state; comments made>
- **Found work:** <what, with its command; or none>
- **Screen-test rows this change breaks or needs:** <row ids, for E7.1; or none>
- **Does not cover:** <the shapes the proof leaves out (AGENTS.md rule 7)>
- **Status:** complete | partial | blocked-escalated
- **Remainder (partial only):** <each remaining item by cause; the parts sum to the stated total>
- **Notes:** <judgment calls>
- **Next-cycle plan:** <what the next card picks up>
```

The three statuses:

| Status | Meaning | Effect |
|---|---|---|
| `complete` | the whole "Done when" list holds | the card goes to `Done` |
| `partial` | part holds, and every remaining item is named by cause, the parts summing to the total | the card stays `In Progress` and is dispatched again |
| `blocked-escalated` | a ruling only the operator may give | the card is listed in "Open blockers"; the cards that depend on it wait |

Needing more time is `partial`, never `blocked-escalated`. A `partial` whose parts do not sum to its total is a
`complete` claim in disguise, and the lead sends it back. Two cards are `partial` by plan until closure: E4.3 (its
last proof needs the package pull request) and E3.5 if its probe finds that a pick screen must be built. Neither is
dispatched again for that remainder (section 2.3). E4.3's planned `partial` meets E7.2's wait (section 2.1). For
E3.5 the lead asks the operator at once, and checkpoint C2 counts it apart (section 10).

## 9. Blockers, and the one planned deferral

A blocker on the Definition of Done has two dispositions: clear it, or raise it (section 2.5) with an entry in
`progress.md`, "Open blockers", that names what blocks, what was tried and the ruling needed
(`docs/governance/blocker-closure-doctrine.md`). The entry pauses the cards that depend on it. It is a request, not
a way to close. A card that rightly refuses to write outside its files has hit such a blocker: it prepares the
change, reports it and stops.

**The one planned deferral is ruling 12.** It was written into the Definition of Done before the run
(`scope-draft.md`, items 8 and 9). At a checkpoint the lead moves the planning to STC-53 as one block (section 10).
It is the operator's own rule, with a revisit that is checked: the moved cards carry the tag `STC-53-intake` and are
the first read of the STC-53 intake. A card of the first goal never moves this way: open at the end, it is a
blocker, and the lead asks the operator.

Self-healable, inline: a dirty tree of the card's own making, a single audit token, a test-inventory merge, exit
75, a moved line number of a scout record. Not self-healable (`blocked-escalated`, or a report to the lead): a tree
that diverged and cannot be merged, two live cards on one file, red and green not kept in the receipt, a fake
success in shipping code, a converter diff that reaches past the kinds the card names with no reason found.

## 10. The ruling-12 checkpoints (the lead)

Operator, ruling 12: *"if it's starting to look like we can't get it done by Sunday, we keep the STC-51 bugs and
kick all the planning to the next sprint"*. The rule is `decisions.md` D-3. All times are UTC; the operator's zone
is 5 hours behind (`date +%z` on the host prints `-0500`).

**When.** The lead reads `date -u` at every reconcile. The first reconcile at or after a checkpoint time runs that
checkpoint before any new dispatch. If no card can land in the hour before a checkpoint, the lead sets a timed wake
for the checkpoint time, so that the call is not made late. The lead may make the call of C1 earlier; it then writes
the count and the time in `progress.md` (`risks-and-open-questions.md` R-18).

**How.** `git fetch origin`, then run the command in the `tranche-52` worktree after `git merge --ff-only
origin/tranche-52`. The receipts are read on the branch, not in a card's tree.

| Checkpoint | Time (UTC) | Command | Passes when |
|---|---|---|---|
| C0 | Saturday 2027-01-02 11:00 | `grep -c -E '^- \*\*Status:\*\* complete' docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_2/E2.1_cycle_receipt.md` | it prints `1` |
| C1 | Saturday 2027-01-02 17:00 | `for c in E1.1 E1.2 E2.1 E2.2 E2.3 E2.4; do grep -l -E '^- \*\*Status:\*\* complete' docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_${c:1:1}/${c}_cycle_receipt.md 2>/dev/null; done \| wc -l` | it prints `4` or more (of the 6 P cards) |
| C2 | Saturday 2027-01-02 23:00 | `for c in E1.1 E1.2 E2.1 E2.2 E2.3 E2.4 E3.1 E3.2 E3.3 E3.4 E3.5; do grep -l -E '^- \*\*Status:\*\* complete' docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_${c:1:1}/${c}_cycle_receipt.md 2>/dev/null; done \| wc -l` | it prints `11` (every card of E1, E2 and E3); or `10`, when the one missing is E3.5 and `grep -c -E '^- \*\*Status:\*\* partial' docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_3/E3.5_cycle_receipt.md` prints `1` (partial by plan) |
| C3 | Sunday 2027-01-03 06:00 | `gh pr list --head tranche-52 --base develop --json number,state` | it lists one open pull request |

**If a checkpoint fails.**

- **C0 fails:** the lead switches E2.1 to the derived rule (`decisions.md` D-8): it dispatches E2.1 again with that
  task, so that E2.2, E2.3 and E2.4 can start. The receipt says so, the limit of the rule is a `shortcut:` comment
  at the function, and the fact way goes to `later_package`.
- **C1 fails (fewer than 4): the lead drops the planning, as one block.** In this order:
  1. No card of E5 or E6 is dispatched any more. A planning agent that still runs is told to commit, push its card
     branch (not `tranche-52`) and end `partial`.
  2. Every card of E5 and E6 that is not `Done` moves to STC-53. So does every E4 card that is not yet `In
     Progress`: that part is the lead's widening of ruling 12, question O-15 (`decisions.md` D-3); if the operator
     has answered "no", no E4 card moves here. An E4 card that is `In Progress` finishes. Work that is merged stays merged. The lead does not pick
     single planning cards to finish.
  3. For each moved card, in one step: off the Epic, off the board, tag `STC-53-intake`, a comment with the
     checkpoint, the count and the branch that holds its work (or "no branch").
  4. An intake card that a moved card served (for example CODEX-521, CODEX-525 or CODEX-178 for an E4 card) is
     opened again and gets the tag `STC-53-intake`.
  5. The lead adds each moved card to `later_package` of `card-plan.json`, takes it out of `epic-breakdown.md` and
     `youtrack.md`, takes it out of every `depends_on` and `collides_with` list that names it (E7.2's waits; E5.2 on
     E4.3's line if E4.3 stays), and runs `plan_check.py check` and `breakdown-check`.
  6. One retro event: `RETRO_ACTOR=stc52-lead python3 scripts/retro.py deferral ...` with the checkpoint as its
     cause (`python3 scripts/retro.py help deferral` for the fields).
  7. One message to the operator: which checkpoint, the count, what moved, what stays.
- **The planning cut-off (a fixed rule; no test has to fail).** In the reconcile in which E7.1's receipt says
  `complete`, before E7.2 is dispatched: the lead runs
  `for c in E5.1 E5.2 E5.3 E5.4 E6.1 E6.2 E6.3 E6.4 E6.5; do grep -q -E '^- \*\*Status:\*\* complete' docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/epic_${c:1:1}/${c}_cycle_receipt.md 2>/dev/null || echo $c; done`.
  Every card it prints moves to STC-53 as one block, by steps 1 to 7 of C1. An E4 card that is not yet `In
  Progress` moves with it (O-15); one that is `In Progress` finishes and E7.2 waits for it. If it prints nothing,
  nothing moves. The lead writes the printed list in `progress.md`, "Checkpoints", row "cut-off".
- **E3.5 `partial` by plan:** when that receipt lands the lead asks the operator at once (tag `needs-todd`, an entry
  in "Open blockers"): build the pick screen in STC-52, or move the rest to STC-53. C2 counts it apart (the table
  above); it does not drop the planning.
- **C2 fails:** no new card starts. The planning is dropped as at C1 if it still runs. A P card that is open keeps
  every free agent until it is `Done`; it never moves. For each open card of E3 the lead asks the operator, with the
  tag `needs-todd` and an entry in "Open blockers": hold the close for it, or move it to STC-53. Until the answer
  comes the card goes on. E7.1 starts on what is merged: the lead takes out of its waits every card that is not
  `Done` and is not a P card.
- **C3 fails:** the lead tells the operator the new time and what is open. For each E4 card that still holds E7.2
  the lead asks the operator (tag `needs-todd`): hold the close for it, or move it.

The lead writes each checkpoint in `progress.md`, "Checkpoints": the time it ran (`date -u`), the printed number,
pass or fail, and what was done. The first goal never moves at a checkpoint.

## 11. Epic wrap-up (after the last card of each epic)

The lead, in the reconcile after the epic's last card:

1. `RETRO_ACTOR=stc52-lead python3 scripts/retro.py summary --since <the date and time the epic's first card
   started>`; read it, and write a short note in the last card's receipt: the counts of incidents, corrections and
   deferrals, and any recurrence key that fired more than once. A key that fired more than a few times needs a
   mechanism, not a warning (`AGENTS.md` rule 8).
2. Remove the epic's finished worktrees and build folders (section 2.4, step 7). Never one that an agent still uses
   or that holds unmerged commits.
3. No pull request here. An epic that a checkpoint moved has no wrap-up; its record is the checkpoint line.

## 12. Closure (E7)

In order; each card waits for the one before.

1. **E7.1:** the scan first. It waits for every card of E1, E2 and E3 and for E4.1. Each is `Done`, found cards
   included; a card that moved at a checkpoint is off the Epic. If a card is short, E7.1 stops and reports with
   the command that shows it; it opens nothing. When E7.1 is `complete` the lead runs the planning cut-off
   (section 10) before it dispatches E7.2. Then the screen-test rows for every changed screen, and the one long local run of the package: the
   changed and new rows once, on the final code (`decisions.md` D-39). It runs in the background with a log file.
2. **E7.2:** it waits for E7.1 and for every card of E4, E5 and E6 that is still in the plan (E4.3 by its planned
   `partial`). So no card lands after the notes are written. Then: the architecture docs against the code; `release-notes.md` of this package, with the seven sections
   the validator wants and, if E6.4 is `Done`, the section `## What changed for a player` with its one block
   `json player-changes` (ruling 10); the version surfaces at `0.52.0` and `docs/stc/current-release.json` on this
   package; `later_package` complete. The notes are written before the pull request opens: the check of the pull
   request reads them. No long run follows it.
3. **E7.3, done by the lead** (it writes no shipping code; the lead may give the branch sweep to a `haiku` or
   `sonnet` agent):
   - the board: every card `Done`, or moved with the tag `STC-53-intake` and off the Epic and the board. The check
     before the pull request opens: the YouTrack search `subtask of: <the Epic> State: -Done` lists E4.3 and
     nothing else;
   - the retrospective `docs/retro/stc-52-pathfinder-fixes-and-system-parts-retrospective.md` from
     `python3 scripts/retro.py summary --since 2027-01-01`, with a section on how the YouTrack steps worked and a
     line for CODEX-473, cited from `references/README.md` in the same commit;
   - the sweep of local and remote `stc52/*` branches, their worktrees and their build folders: save every head id
     to a file first; a branch goes only when it is merged by content; each kept branch is named with its reason;
   - the cross-reference audit: `grep -rn 'docs/[r]elease\|programs/codex/[r]equirements' docs/stc/stc-52-pathfinder-fixes-and-system-parts/*.md`
     prints nothing;
   - the pull request `tranche-52 -> develop`, with the line `Write-scope: lead <reason>` in its body if E5.2 is
     `Done` (`decisions.md` D-28); E4.3's last proof on it (one scratch commit with a failing script test turns the
     check red, then it is reverted); then E4.3's receipt says `complete` and its card goes to `Done`, before the
     merge. That is three runs of the check: green, red, green;
   - the merge by the lead with `scripts/merge_pr.sh <n>` once `gh pr checks <n>` is green. A red check is a
     blocker: the lead reads every failed job by name before it calls a failure environmental;
   - the build watch: `gh run list -w publish-tester-release.yml -L 1`, then `gh run watch <id>`, to green;
   - each served intake card gets a comment that names the alpha that holds its fix. `gh release list --limit 1`
     can print a stable or beta build first: take the alpha made by this merge, not the first row;
   - CODEX-436 gets the measured time of the root job and its command (`decisions.md` D-26);
   - the Epic to `Done`; `HANDOFF.md` and `progress.md` say "closed".

Every wait has an existence check and a time limit. No release check, no slow tier and no full set run locally: the
PR check and the build are the gate (`AGENTS.md` rule 10). Never chain cleanup after a merge with `;`. The lead never
opens or merges `develop -> test` or `test -> main`. No graph refresh, by default; the operator may change it.

## 13. Operator replies

`progress.md`, "Operator replies", is the operator's channel for the go and for answers. A comment on a YouTrack
card counts too; the lead copies it into that section with its date.

## 14. Does not cover

- No step of this file was run as a card. The dispatch prefix is new text for this package; no agent has worked
  from it yet.
- The fast lane was not tried at package build. Whether a guest is free, and whether the broker answers, is not
  known here. The 60 seconds of `LEASE_WAIT` are a pick, not a measured value.
- The limit of 8 lanes is a pick. How the host behaves with 8 agents and 3 cargo runs was not measured.
- The checkpoint times rest on size estimates; no card was timed (`scope-draft.md`, "Time").
- The script shape of section 2.3 is a sketch, not a tested script.
