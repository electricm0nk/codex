---
title: STC-51 — workflow instruction
artifact_type: workflow-instruction
bundle_id: STC-51
date: 2026-12-27
---

# STC-51 — workflow instruction

> **OPERATING METHOD.** The lead in this session (D-11) dispatches every card through a `Workflow` run: one agent
> call per card, in the card's own git worktree, with the model set on the call. The lead never edits shipping code;
> it writes only this package's planning docs (`progress.md`, `youtrack.md`, the docs of this folder). **The cards
> live in YouTrack** (`youtrack.md`): the card agent moves its own card `Open` -> `In Progress` -> `Done`. A
> dispatched agent gets one turn: it waits for slow work inside the turn, and it commits and pushes before it ends,
> even a partial result.

## 0. Package at a glance

- **Branch:** `tranche-51`, cut from `origin/develop`. Cards land on it; the lead merges it into `develop` at closure.
- **Board:** `Codex STC-51` (agile `218-22`), Epic CODEX-439, work cards CODEX-440 to CODEX-471 and the found cards
  from CODEX-472 on (`youtrack.md` §7).
- **Cards:** 29 work cards and 3 closure cards in 9 epics
  (`python3 -c "import json;d=json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'));print(len(d['epics']), d['card_count'])"`).
- **Map:** `epic-breakdown.md` §1 (waits and tiers) and §2 (files with more than one owner, and their order).
- **Version:** `0.51.<build>` (D-9). The newest alpha at package build is `alpha v0.50.207`
  (`gh release list --limit 1`, 2026-12-27). Card E8.2 moves the version surfaces to `0.51.0` (D-9).
- **Limit on a run:** a `Workflow` run that would go past 7 days is re-planned before it starts.
- **No graph card** (D-8).

## 1. Preflight (the lead, at go and at every resume)

Each line names its expected output. The lead writes the output in `progress.md` at go. A failed line stops the go.

| # | Check | Expected (2026-12-27, at package build) |
|---|---|---|
| 1 | In the `tranche-51` worktree: `git status --porcelain`; `git fetch origin && git status -sb` | empty; no ahead, no behind |
| 2 | `git merge-base --is-ancestor origin/develop origin/tranche-51; echo $?` | `0` (develop is inside the branch) |
| 3 | `git worktree list` | no `stc51-*` worktree, or only known ones |
| 4 | `df -h --output=avail $HOME \| tail -1` | at least 24 G (779 G at package build) |
| 5 | `bash scripts/fetch-pcgen-oracle.sh` | exit 0 (sets `PCGEN_REPO_DIR`, `PCGEN_CORPUS_ROOT`, checks the pin) |
| 6 | `ls $HOME/workspace/outbox/codex/samples/*.pcg \| awk 'END{print NR}'` | `2` |
| 7 | `ls scripts/run_tests.sh scripts/affected_tests.py scripts/test_inventory.py scripts/merge_pr.sh apps/desktop/scripts/ui-smoke/run.mjs` | all five exist |
| 8 | `command -v Xvfb xdotool node java` | four paths |
| 9 | YouTrack `search_issues` query `subtask of: CODEX-439` | 32 cards, plus found cards in `youtrack.md` §7 |
| 10 | YouTrack `search_issues` query `tag: needs-todd subtask of: CODEX-439 #Unresolved` | nothing (Q-1 to Q-7 answered 2026-12-27, D-16; at package build it listed CODEX-440, CODEX-442, CODEX-449, CODEX-451, CODEX-457, CODEX-458). A card with the tag is not dispatched (§2.3), and nor is a card that waits on it |
| 11 | `progress.md` "Operator replies" | the operator's go |

## 2. Orchestration

### 2.1 Limits

- **Lanes:** at most 3 card agents at once (lead's pick: it matches the cargo limit). One card per agent.
- **Ready:** a card is dispatched only when every card in its `depends_on` is `Done` in YouTrack and it carries no
  tag `needs-todd` (§2.5). The waits of the plan
  already hold the order of each file with more than one owner (`epic-breakdown.md` §2), except the test inventory,
  `decisions.md` and `progress.md`, which go by landing order (§5).
- **Models:** the tier column of `epic-breakdown.md` §1 (`opus`, `sonnet`). Every `agent()` call sets
  `model`; an omitted model inherits the lead's.
- **Cargo:** at most 3 cargo processes on this host. The door enforces it
  (`grep -n 'MAX_CARGO=' scripts/run_tests.sh` gives `MAX_CARGO=${RUN_TESTS_MAX_CARGO:-3}`). **Exit 75 is a slot
  wait, not a result:** no test ran; run the step again. (Exit 75 from the broker wrapper means no machine: run the
  same command through the door here, prefix step 7.) **Exit 77** is the door refusing a wide run: that is the rule.

### 2.2 Dispatch prefix (every card agent's prompt starts with this)

```text
STC-51, card <card id> = <CODEX-n>. Package: docs/stc/stc-51-ui-testing-fixes/. Read AGENTS.md first. Then read only:
your card in YouTrack and in epic-breakdown.md §3, epic-breakdown.md §2, the decisions.md entries your card names,
the files under "Reads" of your card, and workflow-instruction.md §5 to §9.
 1. YouTrack start: get_issue <CODEX-n>. If it is Done, or carries tag needs-todd, stop and tell the lead. Else set State = In Progress and
    comment "Started. Worktree stc51-<key>. Base <short SHA of origin/tranche-51>." Never print the key.
 2. Own tree: git fetch origin && git worktree add .worktrees/stc51-<key> -b stc51/<key> origin/tranche-51
    (<key> = the card id in lower case with '-' for '.', e.g. e2-2). Check the base:
    git merge-base --is-ancestor origin/tranche-51 HEAD || { echo WRONG BASE; exit 1; }
    Before your first write: git status --porcelain is empty; if it lists a file you did not make, stop and report.
    One writer per tree. Never git stash. Never force-push. Never commit on develop.
 3. Disk: df -h --output=avail $HOME | tail -1 shows at least 24 G before a cargo build; else stop and tell the lead.
 4. Cargo: export CARGO_TARGET_DIR=$HOME/cargo-target/stc51-<key> (one per agent per tree; never under /tmp).
    Delete it when the card ends: rm -rf $HOME/cargo-target/stc51-<key>.
 5. Write only your card's "Owns" files. A file another card owns: stop and report, the lead sets the order.
    Stage named paths only; never git add -A or git add .
 5a. Claim rule (D-40). When you have proven your cause in a file outside your Owns, you may take that file if both hold:
    (i) no other card that is not Done lists it in Owns in epic-breakdown.md §3 (a folder in an Owns line counts for
        every file below it; read each such card's State in YouTrack);
    (ii) you claim it first, in a tree of its own so no other commit rides along:
        git fetch origin && git worktree add --detach $HOME/stc51-claim-<key> origin/tranche-51
        then, in that tree: append one line "<file><TAB><card id><TAB><date>" to
        docs/stc/stc-51-ui-testing-fixes/artifacts/claims.tsv, commit that file alone, and
        git push origin HEAD:tranche-51. A rejected push means: git fetch origin, git reset --hard origin/tranche-51
        (in that claim tree only), read claims.tsv again, and if another card now claims the file, wait for that
        card or stop; else append and push again. Never force-push. Then git worktree remove the claim tree and
        merge origin/tranche-51 into your card branch (step 20).
    Your receipt lists each claimed file. Never claimable, whatever (i) says: a file most tests read (the book loader,
    Cargo.toml, Cargo.lock, scripts/verify.sh, a shared fixture). For those, and for a file another open card owns,
    stop and report.
 6. Test first: write or change the failing test of "Test first", see it fail for the stated reason, then the
    smallest change that makes it pass. The receipt shows red and green.
 7. Tests: start with python3 scripts/affected_tests.py --base tranche-51 and put its output in the receipt. Run what
    it prints, plus what you know reads your change, and your card's "Runs" lines (D-14, D-18):
    - A cargo run that reads no operator sample goes to the test broker first: commit, then
      ~/.local/bin/stc50-lease <the cargo command> (LEASE_TARGET=desktop for the desktop crate; LEASE_WAIT is the
      wait for a machine, default 600 s). It sends the HEAD commit only, and files written there are lost. Exit 75 =
      no machine, nothing ran: run the same command at once through scripts/run_tests.sh on this host; never wait or
      lease again for that step. Never print the broker token.
    - A run that reads an operator sample stays on this host: RUN_TESTS_GUESTS= scripts/run_tests.sh -- ... (a leased
      machine has no samples and would pass as SKIPPED). So does every screen-test run and every run that is not cargo.
    No slow tier, no full set, no verify.sh --release, no verify.sh --quick in a card, on this host or leased. Exit 3 of
    the picker names a file most tests read: tell the lead; the full set then runs once with RUN_TESTS_WIDE_REASON set.
    The one case you run yourself (D-64): the picker answers FULL because your card regenerates data that most tests
    read (a record tree your Owns names as regenerated whole). Then run the full set once, on your final code state:
    RUN_TESTS_WIDE_REASON='<the file the picker names>: regenerated by <card id>' scripts/run_tests.sh -- <the full-set
    command the picker prints>. The receipt holds the reason, the file and where the run ran.
    Exit 75 from the door = no test ran (cargo slot wait): run it again, it is not a result. Exit 77 = the door refused
    a wide run: outside the case of D-64 do not set RUN_TESTS_WIDE_REASON yourself; tell the lead. The receipt names, for each run, where it ran.
 8. A screen or print criterion is proven on the built app or the printed page (workflow-instruction.md §6), not by a
    unit test alone. apps/desktop/scripts/ui-smoke/spec.json is E8.1's: name the rows you break, do not edit it.
 9. The operator samples ($HOME/workspace/outbox/codex/samples) stay outside the repo: read them, never copy them or
    their content into the repo. In repo text they are "the first sample (Skald 8 / Shifter 1)" and "the second
    sample (Swashbuckler 10 / Gunslinger 1)", never a character name. PCGen only through $PCGEN_REPO_DIR and
    $PCGEN_CORPUS_ROOT (bash scripts/fetch-pcgen-oracle.sh), never a literal path.
 9a. The lists outside the repo (D-52): explained.tsv and explained_desktop.tsv in the samples' parity folder. Every
    edit of one is a single command under the lock, which reads and writes the list inside it:
    flock "$HOME/workspace/outbox/codex/samples/parity/.lists.lock" <the edit command>
    First copy the list to <list>.pre-<key> (inside the lock too) when that copy does not exist. Never write back a
    copy you read earlier. Delete or add only your own card's rows. The lists never enter the repo.
10. Names: no package number or card id in code, test names or file names (STC-51, stc51, CODEX-<n>, E2.2). No
    third-party game brand other than Pathfinder, Starfinder and PCGen in new repo text; a pack is a "rule pack"
    ("Pack A" in tests).
11. A new test file adds its row to docs/testing/test-inventory.tsv in the same commit; then
    python3 scripts/test_inventory.py render && python3 scripts/test_inventory.py check.
12. Audits on your diff, before the first write and again at the end: workflow-instruction.md §7 (the two token
    greps and the four checks of docs/governance/no-stub-mvp-doctrine.md "Per-cycle audit"). Output in the receipt.
13. Every figure carries the command that gives it and its denominator. Count with awk or wc, not grep -o. A cause
    you did not prove is written as a guess.
14. Retro events as they happen: RETRO_ACTOR=stc51-<key> python3 scripts/retro.py <type> ... (python3 scripts/retro.py
    help). Every YouTrack step that fails or needs a workaround is a note with --tag youtrack.
15. Receipt: docs/stc/stc-51-ui-testing-fixes/artifacts/epic_<n>/<card id>_cycle_receipt.md (§8).
16. Land: workflow-instruction.md §5. Commit messages end with the Co-Authored-By and Claude-Session lines the lead
    gives you.
17. YouTrack end: only when the receipt says complete, the criterion holds and the work is on origin/tranche-51:
    comment the receipt path, the commit SHA and the tests that went red then green; then State = Done. Never
    Verified (the operator's). partial: comment what closed and what remains by sub-cause; State stays In Progress.
18. A ruling needed: comment on your card the context in 3 sentences, at most 3 options and your pick; add tag
    needs-todd; set State back to Open; write the receipt as blocked-escalated; end.
19. Wait for slow work inside your turn. Never end the turn waiting to be woken. Commit and push before you end.
20. Never rebase a branch you have pushed, and never push with a force flag (--force, --force-with-lease, -f, a '+'
    refspec). To take in tranche-51: git fetch origin && git merge origin/tranche-51, in your card branch (D-69).
```

### 2.3 Script shape

```js
export const meta = { name: 'stc-51', description: 'STC-51 fixes and improvements from UI testing; cards in YouTrack',
  phases: [{title:'E0'},{title:'E1'},{title:'E2'},{title:'E3'},{title:'E4'},{title:'E5'},{title:'E6'},{title:'E7'},{title:'E8'}] }
// cards = card-plan.json epics[].cards[] with {id, tier, depends_on}; yt = the CODEX-n of youtrack.md §2.
// Loop: pick up to 3 cards whose depends_on are all Done, that are not Done, and that carry no tag needs-todd
// (YouTrack: subtask of: CODEX-439 tag: -needs-todd); run each as
//   agent(prefix(card) + cardText(card), { model: card.tier, label: card.id, phase: epicOf(card) })
// in parallel() (each agent makes its own worktree, prefix step 2). After each result the lead does §2.4,
// then picks again. Run 1 dispatches E0 to E7 and their found cards only (D-21). E8.1, E8.2, E8.3 start in a
// later run, after the lead has read run 1 and dispatched E0.3's found cards, and run one after the other.
```

The result of each call is checked against the receipt and the card in YouTrack (§2.4), never against the agent's
prose. A card whose receipt is `partial` is dispatched again; `blocked-escalated` waits for the operator; the cards
that do not depend on it go on.

### 2.4 The lead's reconcile (after every card, and at resume)

1. `search_issues` `subtask of: CODEX-439` with State. Against the receipts under `artifacts/`:
   - receipt `complete`, card not `Done`: set the card, log a `correction` (`--verified-by` the two reads);
   - card `Done`, no receipt or a receipt not `complete`: reopen the card, comment, log a `rework`;
   - card `In Progress` with no live agent: set it back to `Open`, and dispatch it again only if it carries no tag
     `needs-todd` (a card set back to `Open` by prefix step 18 waits for its answer).
2. Check that the card's commits are on `origin/tranche-51`: `git fetch origin && git log --oneline origin/tranche-51 -5`.
3. Every card of `subtask of: CODEX-439` is on the board; add a found card that is not (`youtrack.md` §5).
4. `tag: needs-todd subtask of: CODEX-439 #Unresolved`: list them in `progress.md` "Open blockers".
5. Append one line to the cycle log of `progress.md` (only the lead writes it during the run). Then dispatch the next
   ready card in the same turn: a landed card triggers the next dispatch.
6. Disk and trees: `df -h --output=avail $HOME | tail -1` and `git worktree list`; remove a finished card's worktree
   and build folder once its branch is on `tranche-51` and nothing in it is unmerged.

### 2.5 Ruling needed

The agent's side is prefix step 18. The lead's side: a card with tag `needs-todd` is not dispatched, and the cards
that depend on it wait; the others go on (D-11). At package build more than half the cards wait on one of the tagged
cards, most of them on E0.1 alone (the list and the walk over `depends_on` are in `HANDOFF.md` "Open questions"), so
the go asks the operator for Q-1 to Q-7 too. When the operator answers (a comment on the card, or `progress.md` "Operator replies"), the lead removes the tag
`needs-todd`, copies the answer into `progress.md` with its date, and dispatches the card again. The seven rulings of
`risks-and-open-questions.md` §3 (Q-1 to Q-7) were posted on their cards at package build (`youtrack.md` §1). The
operator answered all seven on 2026-12-27 (D-16); the answers are on the cards and the tag is off all six.

One stated exception, for one attempt (D-72, 2026-12-30): E9.25 (CODEX-509) is dispatched in run 9 with the tag
`needs-todd` on. The tag stands for Q-19 only; the attempt does the row of D-71 and leaves the tag on. Prefix step
1's stop on the tag does not hold for that attempt, and for no other card.

### 2.6 Found work

Real work outside a card's criterion: `create_issue` project `CODEX`, type `Task`, parent CODEX-439, summary
`Found in <card id>: <what>`, description with the command that shows it and its output; add it to the board
(`youtrack.md` §5); `link_issues` `relates to` the card; add it to `youtrack.md` §7 and `progress.md` "Discovered"
(the lead does both at reconcile). If it blocks the Definition of Done it is a blocker (§9), never parked.

The found cards E0.3 files for open rows that no card names are Definition-of-Done work (scope-draft.md DoD 2): the
lead sets each one's `depends_on` (E0.3, plus the last plan card of every shared file it must write, by
`epic-breakdown.md` §2), its owned files and its tier, writes them in its YouTrack description, and dispatches it like
a plan card. E8.1 does not start while one is open (its scan in §11 counts every subtask of CODEX-439).

## 3. Per-card procedure (inside the dispatched agent)

1. YouTrack start (prefix step 1).
2. Own worktree, base check, clean status (prefix step 2).
3. Audits on the empty diff (§7). The develop-based run shows what the branch already holds; the run with
   `BASE=origin/tranche-51` shows what this card adds, and is empty here.
4. Read the card's "Reads" and prove the card's guessed cause first where the card says so. A proof that names a file
   outside "Owns" stops the card (prefix step 5), unless the card may claim the file (prefix step 5a, D-40).
5. Test first: red for the stated reason, then green (prefix step 6).
6. The picker and the tests (prefix step 7). For a screen or print criterion, §6.
7. Audits on the final diff (§7); all must print `OK_*` or nothing.
8. The receipt (§8).
9. Land on `tranche-51` (§5).
10. YouTrack end (prefix step 17). Delete the card's `CARGO_TARGET_DIR`.
11. Report to the lead: card, files, commit SHAs, audit results, red and green, receipt path, card id, found work.

## 4. Environment

`technical-requirements.md` "Prerequisites" and "Test lanes"; D-14 and D-18. Node and Rust through the repo's
toolchain. The test broker owns the two test machines. A cargo run that reads no operator sample goes to the broker
first through the wrapper STC-50 made (STC-50 D-17), `~/.local/bin/stc50-lease <command>`, with its token in
`~/.config/codex/test-broker.token` (both checked on 2026-12-27:
`ls -la ~/.local/bin/stc50-lease ~/.config/codex/test-broker.token`). Its header names `LEASE_WAIT` (seconds to wait
for a machine, default 600), `LEASE_TARGET` (`root` or `desktop`, the warm build folder) and exit 75 (no machine,
nothing ran). A leased machine gets the HEAD commit only and has no operator samples. On exit 75 the same command runs
at once through `scripts/run_tests.sh` on this host, never waiting. Runs that read an operator sample, screen-test
runs and runs that are not cargo stay on this host through the door.

## 5. Landing a card on `tranche-51`

- The card agent lands its own branch: `git fetch origin && git merge origin/tranche-51 && git push origin HEAD:tranche-51`
  (a merge, never a rebase: the branch is already pushed; prefix step 20, D-69).
  On a rejected push, repeat up to 5 times; then stop and report `CLAIM-EXISTS`. Never force-push.
- Files with more than one owner land in the plan's order (`epic-breakdown.md` §2). The waits make that order: the
  next owner is not dispatched before the last one is `Done`.
- `docs/testing/test-inventory.tsv`: after the merge, keep both sides' rows, then
  `python3 scripts/test_inventory.py render && python3 scripts/test_inventory.py check` before the push. Never merge
  `test-inventory.md` by hand.
- `decisions.md`: E2.2, E5.3 and E5.4 append below D-15, in landing order (D-15).
- After the push: delete the card branch and worktree when `git log origin/tranche-51..stc51/<key>` prints nothing.

## 6. UI evidence

A screen or print criterion is proven on the built app or on the printed page, not by a unit test alone. The proof
is a screen-test run through the door, once per code state, with its result in the receipt:
`scripts/run_tests.sh -- bash -c 'cd apps/desktop && (test -d node_modules || npm ci --silent) && RUN_DESKTOP_AGENT=stc51-<key> node scripts/ui-smoke/run.mjs --only <row id>[,<row id>] --out $HOME/smoke-stc51-<key>'`
(the form the STC-49 receipts used; the door gives a screen run a virtual display, `grep -n 'NEEDS_DISPLAY=1' scripts/run_tests.sh`); for print, the printed page (PDF) the run
makes, named in the receipt. The screen tests run here only: no workflow runs them
(`grep -n -E 'ui-smoke' .github/workflows/*.yml` prints nothing). A card does not edit `spec.json` (E8.1's); it may
run an existing row, or rows of its own spec file where it owns one (`tab-timing.json`, E0.4 and E7.7). E8.1 runs
the whole set once on the final code.

## 7. Audits (on the card's diff, before and after)

```bash
BASE=$(git merge-base HEAD origin/develop)
# 1. Bundle-tag leaks (overlay token list; no trailing \b on purpose)
git diff --unified=0 "$BASE"...HEAD -- . ':!docs/stc' ':!docs/retro' | grep -nE '^\+.*\b(sd[0-9]+_|SD[0-9]+_|Sd[0-9]+|t_[0-9a-f]{8,})' || echo OK_NO_BUNDLE_TAGS
# 2. No-stub tokens in shipping code
git diff --unified=0 "$BASE"...HEAD -- crates src apps scripts ':!**/*.test.*' | grep -niE '^\+.*\b(STUB|MOCK|placeholder|not yet implemented|todo|fixme|hack)\b' || echo OK_NO_TOKENS
# 3. Package numbers and card ids in code (D-12)
git diff --unified=0 "$BASE"...HEAD -- crates src apps scripts | grep -nE '^\+.*(STC-?51|stc51|CODEX-[0-9]+|\bE[0-8]\.[0-9]\b)' || echo OK_NO_PACKAGE_NAMES
# 4. Name guard
git diff "$BASE"...HEAD | python3 scripts/name_term_guard.py --scan-stdin
```

The develop base checks the whole branch's leak, and so it also shows every earlier card's lines. Run audits 1 to 3 a
second time with `BASE=origin/tranche-51` for this card's own lines; paste both runs in the receipt. Then the four
checks of `docs/governance/no-stub-mvp-doctrine.md` §"Per-cycle audit", run with `"$BASE"` in place of `develop`,
output pasted. Write scope: `git diff --name-only origin/tranche-51...HEAD` names only the card's "Owns"
files, the files it claimed (prefix step 5a; each is a line of `artifacts/claims.tsv`), its receipt and its retro file.

## 8. Receipt

Path: `docs/stc/stc-51-ui-testing-fixes/artifacts/epic_<n>/<card id>_cycle_receipt.md` (`<n>` = the epic digit,
`epic_0` to `epic_8`). A card that also owns a named receipt (E0.3, E0.4, E7.6, E7.7, E7.8, E7.9: under `artifacts/E0/` and `artifacts/E7/`,
folders those cards make) writes that one too. The `epic_<n>` folders are made by the first card of each epic.

```markdown
# Cycle <card id> — <epic title>

- **Card ID:** <CODEX-n>
- **Commit SHA:** <sha>
- **Files touched:** <list>
- **Audits:** the four lines of §7 and the four no-stub checks, output pasted
- **Acceptance criterion:** <verbatim from epic-breakdown.md §3>
- **Picker output:** <python3 scripts/affected_tests.py --base tranche-51, pasted>
- **Red then green:** <test names; the failing output; the passing output>
- **Figures + their re-derive commands:** <every number, with its command and its denominator>
- **Row-count command output:** <the literal output of the count on this card's own artifact>
- **Build scope verified:** <what ran, its result, the SHA it ran at>
- **UI evidence:** <screen-test row and result, or printed page; "none: no screen or print criterion">
- **Movement, four buckets:** closure / reclassification / reachability / measurement-correction
- **YouTrack:** <final state; comments made>
- **Found cards:** <ids, or none>
- **Screen-test rows this change breaks or needs:** <row ids, for E8.1>
- **Does not cover:** <the shapes the proof leaves out (AGENTS.md rule 7)>
- **Status:** complete | partial | blocked-escalated
- **Remainder (partial only):** <each remaining item by sub-cause; the parts sum to the stated total>
- **Notes:** <judgment calls>
- **Next-cycle plan:** <what the next card picks up>
```

The three statuses: `complete` (the whole criterion holds; the card closes), `partial` (part holds and every
remaining item is named by sub-cause, the parts summing to the total; the card stays `In Progress` and is dispatched
again), `blocked-escalated` (a ruling only the operator may give; the cards that depend on it wait). Needing more
cycles is `partial`, never `blocked-escalated`.

## 9. Blockers

A blocker on the Definition of Done has two dispositions: clear it, or escalate it (§2.5) with an entry in
`progress.md` "Open blockers" that names what blocks, what was tried and the ruling needed
(`docs/governance/blocker-closure-doctrine.md`). The entry pauses the cards that depend on it. It is a request, not a
way to close. A card that rightly refuses to write outside its files has hit such a blocker: it prepares the change,
reports it and stops.

Self-healable, inline: a dirty tree of its own making, a single audit token, a test-inventory merge, exit 75. Not
self-healable (`blocked-escalated`): a tree that diverged and needs a manual rebase, two live cards on one file, red
and green not kept in the receipt, a fake success in shipping code.

## 10. Epic wrap-up (after the last card of each epic)

The lead, in the reconcile after the epic's last card:

1. `RETRO_ACTOR=stc51-lead python3 scripts/retro.py summary --since <the epic's first card's start date>`; read it and
   write a short note (incidents, corrections, deferrals, any key that fired more than once) in that card's receipt.
2. Remove the epic's finished worktrees and build folders (§2.4 step 6).
3. No pull request here.

## 11. Closure (E8)

In order; each card waits for the one before.

1. **E8.1 (CODEX-469):** the scan first: every work card `Done`, found cards included
   (`search_issues` `subtask of: CODEX-439 State: -Done, -Verified` returns only the three closure cards, CODEX-501,
   which E8.2 closes (D-49), and CODEX-473, which has no card (D-31)). If it is
   short, the card stops and reports; it opens nothing. Then the screen-test rows for every changed screen, and the
   one long local run of the package: the whole screen-test set once, on the final code (AGENTS.md rule 10).
2. **E8.2 (CODEX-470):** architecture docs, `progress.md`, `decisions.md`, `release-notes.md`, `HANDOFF.md`; the
   retrospective `docs/retro/stc-51-ui-testing-fixes-retrospective.md` from
   `python3 scripts/retro.py summary --since 2026-12-27`, with a section on how the YouTrack steps worked, cited from
   `references/README.md` in the same commit; the version move of D-9 (`0.51.0`, `docs/stc/current-release.json`);
   the name guard on the whole branch at 0 hits, which closes CODEX-501 (D-49; the command is in the card). The
   retrospective holds CODEX-473 (D-31). No long run follows it.
3. **E8.3 (CODEX-471), done by the lead and not dispatched in a run (D-51, D-65):** the board (every card `Done`; the board shows only `Done` and `Verified`); the sweep of local
   and remote branches and worktrees of the package (`stc51/*`, `.worktrees/stc51-*`): save every head id to a file
   first; a branch goes only when it is merged by content (its commits' changes are on `tranche-51` or `develop`), and
   each kept branch is named with its reason; the cross-reference audit of the package folder
   (`grep -rn 'docs/[r]elease\|programs/codex/[r]equirements' docs/stc/stc-51-ui-testing-fixes/`
   prints nothing); the pull request `tranche-51 -> develop`; the lead merges it with `scripts/merge_pr.sh <n>` once
   `gh pr checks <n>` is green; the build watch (`gh run list -w publish-tester-release.yml -L 1`, then
   `gh run watch <id>`) to green; each served card's comment names the alpha that holds its fix
   (`gh release list --limit 1`); CODEX-439 to `Done`. Every wait has an existence check and a time limit.

No release check and no local full suite at closure: the PR check and the build are the gate (AGENTS.md rule 10).
Never chain cleanup after a merge with `;`. The lead never opens or merges `develop -> test` or `test -> main`
(D-10).

## 12. Operator replies

`progress.md` "Operator replies" is the operator's channel for the go and for rulings. A comment on a YouTrack card
counts too; the lead copies it into that section with its date.
