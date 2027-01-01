---
title: STC-48 retrospective
artifact_type: retrospective
bundle_id: STC-48
date: 2026-12-20
status: written at E5.2 (CODEX-34) before the pull request
---

# STC-48 retrospective

Launch: 2026-12-14 (`docs/stc/stc-48-paizo-books-first-ten/progress.md`, "Operator replies"). The window below starts 2026-12-13, one day early,
because `retro.py` takes dates and not hours. The log also holds the STC-49 session's events for the same days.
Every figure carries its command. Any figure without one is marked an estimate.

## 1. Raw tally

Command (all actors, window 2026-12-13 on): `python3 scripts/retro.py summary --since 2026-12-13 --json`.

| Figure | Value | Where it is in the output |
|---|---|---|
| Events, all actors | 432 (agent 323, derived 109) | `events.total`, `events.by_origin` |
| By type, all actors | note 142, verification 109, correction 83, incident 44, rework 38, deferral 16 | `events.by_type` |
| Incidents, minutes lost | 44 incidents, 253 minutes | `incidents.total`, `incidents.time_lost_minutes` |
| Recurring incident keys | `disk-full` 8, `generator-rewrites-held-books` 3, `test-guests-down` 3 | `incidents.recurring` |
| Verification runs | 109, 16 failed (14.7 %) | `verification` |
| Open deferrals | 16 of 16, resolved 0 | `deferrals.open`, `deferrals.resolved` |

STC-48 actors only (actor starts with `stc48`): 367 events: note 115, verification 93, correction 73, incident 36, rework 36, deferral 14.
Command: `python3 scripts/retro.py query --since 2026-12-13 --limit 2000` then count lines whose third column starts with `stc48`,
by the second column. The stc49 events are the other 65.

Corrections by corrector, most first (`corrections.by_corrector`): `stc48-E7.3` 7, `stc48-E2.1` 6, `stc48-E1.2` 5, `stc48-E7.2` 4.
Cards that corrected a figure of the card text or an earlier receipt are the largest source: 78 subjects in `corrections.by_subject`, and the
named ones are mostly `CODEX-n card text`, `CODEX-n receipt` or `E1.x receipt`. This is the same pattern `AGENTS.md` rule 9 describes.

## 2. What worked

- **Cards by function, receipts per card.** Ten book cards (E1.1 to E1.10) landed with a failing test first, a count-pin sweep and a receipt each
  (`artifacts/epic_1/`). The book path (`technical-design.md` §1 to §5) is now written down from those runs and is in
  `docs/architecture/corpus-ingest.md` (E5.4).
- **An independent checker per card.** It found real gaps: for example E1.1 attempts 2 and 3, E1.4 attempt 2 (13 of 13 race rows did not reach the player;
  attempt 3 built the companion lane).
- **Found cards.** Work an agent could not close in its own files became a card with a named owner, not a note
  (section 4). `artifacts/found/` holds one receipt per card.
- **A tag for each meaning.** `needs-todd` (waits) and `todd-review` (decided without the operator) are separate since 2026-12-14. See section 4.
- **The door.** `scripts/run_tests.sh` refused wide runs without a reason. It cut the cost of per-card runs (AGENTS.md rule 10).

## 3. What did not work

Lead mistakes and events, named plainly. Each has its source.

1. **Run 2's script held five cards behind a gate they did not need.** E7.5, E7.6, E7.7, E7.9 and E7.10 waited for E7.2 to be
   "complete". They needed only the files E7.2 owns, and a grant or a found card could have given them those. The result was the repeated
   deferrals in `deferrals.open_items` (E7.5 twice, E7.6 three times: "third dispatch with the same blocker"). Source: `progress.md` cycle log, run 2 lines; retro deferral events of `stc48-E7.5` and `stc48-E7.6`.
2. **Run 2 had no step that ran the cards a partial E2.1 raised.** E2.1 raised CODEX-173 to CODEX-177. The checker was dispatched 3 times before
   those cards ran, and the third attempt "could only re-report". Retro key `checker-redispatched-before-found-cards`
   (`python3 scripts/retro.py query --since 2026-12-13 --grep checker-redispatched-before-found-cards`). Fixed in run 3 with a found-card step before the checker.
3. **The server reboot of 2026-12-17 09:19 EST during run 3.** One agent (found CODEX-170) stopped; its local commit `eca29bd243`
   survived in its tree; one test run on `test-02` was orphaned. No landed work was lost, and the run resumed at the card in work.
   Source: lead incident event of 2026-12-17T14:25:52Z; `progress.md` line "2026-12-17 lead: the server rebooted". After the reboot both test guests
   refused ssh for the rest of the run (`test-guests-down`, 3 events), so picked runs went local; one codex-ingest lib run took 4779 s
   (incident of `stc48-found-CODEX-196`).
4. **Receipts failed the name guard for a pasted command, and receipt header rows went stale.** Audit 3 (the name guard over the whole card diff) found
   hits in three receipts (E7.9, CODEX-170, CODEX-192) because a pasted test command named existing modules; the E4.2 receipt needed a second pass for the same cause.
   Stale header rows (commit and status rows not matching the final attempt) were the other cause. Both cost extra checker rounds.
   Sources: lead correction of 2026-12-20T12:18:37Z; rework of `stc48-E4.2`.
5. **Agents wrote cycle log lines under "## Open blockers" in `progress.md`.** The section holds only the launch-gate sentence. Closed by this card: the lines
   moved up to the end of "## Cycle log", unchanged (the closure commit of E5.2). A warning did not stop it; see the named changes below.
6. **The E2.2 agent ran a multi-hour local `verify.sh` that mostly repeats the pull request check.** This is the `AGENTS.md` rule 10 case: a long run
   on code the pull request check also runs. The rule dates from 2026-12-13; the run happened after it. Source: the lead's report for this card (no E2.2 receipt is in `artifacts/` at this writing); the operator's rule is in `progress.md` ("2026-12-13, Todd").
7. **2026-12-20: the test broker went live.** The two test guests left direct ssh. The door's guest list on the host was set empty. Two proof runs through the
   broker passed (64 tests on a leased machine). The repo door cannot lease yet: `scripts/run_tests.sh` still takes a guest by ssh, so after this date it has no guest and runs local until it learns the broker.
   This is open work, not a closed item.

Other recurring cost: `disk-full` 8 events, `generator-rewrites-held-books` 3 (a read-only check rewrote a tracked file in the lead's tree, reverted at once).

## 4. How the YouTrack process worked and did not

Required section (operator, 2026-12-09; `decisions.md` D-14). Source events: every retro note with tag `youtrack`.
Listing command: `python3 scripts/retro.py query --since 2026-12-13 --type note --tag youtrack --limit 500`.
Count of those notes by STC-48 actors: 77 (`... | awk '$3 ~ /^stc48/' | wc -l`). Of them, 67 say a step "worked" or "worked first time" (`... | awk '$3 ~ /^stc48/ && /first time|worked/' | wc -l`).
The other 24 stc49 notes are the other session's.

**What worked.**
- State changes, comments, reads and tags worked first time, through the MCP tools (`get_issue`, `update_issue`, `add_issue_comment`, `manage_issue_tags`, `create_issue`, `link_issues`) and through REST.
- Read-back after every write. It caught the two lost tags (below).
- One REST command can set Type, "subtask of CODEX-1", "relates to", tag and State together. Found cards were made that way.
- One `commands` call moved 11 cards to the new tag `todd-review` at once.
- The dispatch prompt that named REST worked for agents that had no MCP tools loaded.

**What failed or needed a workaround.**
- A new card from `create_issue` lands in State `Submitted`; a second command sets `Open`. Seen at E1.1, E1.2, E1.9, found CODEX-176.
- MCP has no sprint tool. Every card made mid-run was added to sprint 233-3 by REST.
- A tag set earlier was missing at the Done read-back twice (found CODEX-180, E7.8 on CODEX-97). The agent set it again and read it back. Cause not found: an estimate is that a description write or a State command resets the tag; unproved.
- The E0.1 agent had no YouTrack MCP tools (only sign-in stubs); the card moves were left as `YT-PENDING`, and the lead applied them by REST.
- A command `depends on A B` linked nothing; `depends on A depends on B` works (E7.7).
- Tags named only in text are not applied (E1.2).
- A REST description with an unquoted heredoc ran the backticked commands in it (found CODEX-194); a multi-line bash with quotes in `$(...)` created nothing (E7.2). Writing JSON to a file and posting with `-d @file` (or `jq --rawfile`) fixed both.
- A lead grant arrived as a card comment mid-run, and an agent filed a partial comment before it read the grant (found CODEX-145).
- `needs-todd` carried two meanings. The operator could not tell "waits" from "decided without the operator" on CODEX-95. The lead made `todd-review` for the second meaning.

**Cards made mid-run.** 70 lines in `progress.md` "DISCOVERED" start with a card id:
`awk '/^## DISCOVERED/{f=1;next}/^## Open blockers/{f=0}f&&/^- CODEX-/' docs/stc/stc-48-paizo-books-first-ten/progress.md | wc -l`.
`ls docs/stc/stc-48-paizo-books-first-ten/artifacts/found | wc -l` prints 41 (40 receipts, `ls ... | grep -c receipt`, and the folder `CODEX-145`).
A DISCOVERED line is a card; some are not STC-48 work and sit in later intake.

**Reconcile fixes by the lead.** Events of actor `stc48-lead`: 1 correction (the name-guard claim of three receipts, section 3 item 4), 0 rework,
1 incident (the reboot), 2 notes (`python3 scripts/retro.py query --since 2026-12-13 --actor stc48-lead`). The lead's other fixes were made as card
comments, the tag split above and the grants in `progress.md`; they were not logged as correction or rework events. So the count of lead reconcile fixes is 1 by the events and higher in fact. The true number is not derivable from the log: that is a gap.

**What the board showed the operator.** State per card, the comments of each attempt, the tags `todd-review` and `needs-todd`, and a decision block at the top of
a tagged card. The operator could read what waited and what was decided.

**What the board missed.**
- Which attempt of a card was current: a card goes `Done`, back to `In Progress`, and `Done` again (E1.4 and E1.9 each had 3 attempts).
- A card left open by the package has no mark for "next package" unless the lead sets a tag by hand (CODEX-193 carries `next-package-intake`, CODEX-101 carries `STC-49-intake`; the other open cards carry neither).
- No card shows the run (1, 2 or 3) or the owner agent.
- The sprint add is outside MCP, so a card made by an agent without REST was off the sprint.

**Open questions for the operator.**
1. Should a card made mid-run be made `Open` and on the sprint by a single helper script, so no agent does the three steps by hand?
   Recommended: yes; this is a mechanism, not a warning.
2. Should the lead log every reconcile fix as a `correction` or `rework` event, so the count is derivable? Recommended: yes.
3. Should a tag lost at Done be checked by a script that reads the tags at the end of each card? Recommended: yes, until the cause is found.

## 5. Named changes for the next package

| Change | Kind | Why |
|---|---|---|
| A found-card step in the run script before any checker dispatch | mechanism | section 3 item 2 |
| A card waits on a gate only if its own files need that card; a gate needs a named file | mechanism, in the run script | section 3 item 1 |
| `scripts/card_helper` (or a `retro` subcommand) that makes a found card: Type, parent, link, tag, State `Open`, sprint, read-back | mechanism | section 4 |
| A receipt check that fails a pasted test command naming existing modules, and a header-row check against the last attempt | mechanism | section 3 item 4 |
| A check that fails when `progress.md` holds card lines under "## Open blockers" | mechanism (a warning did not stop it) | section 3 item 5 |
| Brief check: a closure or card step that asks for a long local run must name why the pull request check cannot give it | mechanism | section 3 item 6 |
| Teach `scripts/run_tests.sh` to lease a machine from the broker | work item | section 3 item 7 |
| Log every lead reconcile fix as an event | habit; the log makes it countable | section 4 |

This retrospective does not cover: the quality of the ten books' data (the receipts and the pull request check do), the STC-49 session's own process, and any event
that was never logged (agents log what they notice; `incidents.silent` prints 0, which counts only logged incidents).

## 6. The close, 2026-12-20 to 2026-12-22 (added after the merge)

Raw record first. Pull request 459 merged into `develop` as `9f49c7fb01` on 2026-12-22; build `alpha-v0.49.199-9f49c7fb`
(`gh release list -L 1`); Linux and macOS jobs green, Windows skipped on `develop` as designed
(`gh run view 50964976608 --json jobs`).

What the close cost: four full runs of the pull request check, about 3 to 4 hours each, and three fix rounds.

1. **The long local run (E2.2).** Its agent ran `verify.sh --local` for about 7 hours at `dc8e796196`. That repeats the
   pull request check (AGENTS.md rule 10). The lead's instruction said "read rule 10 and decide"; that was too soft. The
   lead stopped the run. Before that, its log showed one fault that GitHub does not run: the quick stage `token-coverage`
   was red on the branch and green on `develop` (1603 records with no rule file under their old id; CODEX-199). Lesson:
   run the quick stages that no workflow runs (seconds); never the hours that a workflow runs. The card text and the run
   script of the next package hold the fixed list, so no agent chooses.
2. **`verify.sh --quick` is not quick when data changed.** The lead's one "quick" run took 32,921 s (its own printed time).
   Do not use it as a pre-push check; name the stages with `--only`.
3. **58 failed tests on the first full check** (`wc -l` of the failed-test list the lead took from the job logs). Each
   card had run only the tests near its change (the picker), which is the rule; the wide set ran once, at the end. Most
   were pins, census lists and generated files that later cards did not bring along. Two were real product defects: a
   saved choice id with a `|` broke the save line; settled item weights never reached the market tables (CODEX-200).
   One was a real slowdown: an earlier card made each weapon compute the whole chassis again; one test went from about
   8 minutes to more than 4 hours, and a load with 40 items equipped took about 45 s in a debug build. Fixed by reading
   the granted targets once per load.
4. **The root job stops at the first failed test binary.** Three pushes showed one new failure each. The fix was one
   local `cargo test --locked --workspace --no-fail-fast` (213 suites, 9348 passed, 0 failed, CODEX-200 receipt). Change
   for the next package: add `--no-fail-fast` to the root job in `.github/workflows/pr-tests.yml`.
5. **Windows.** The repo had no `.gitattributes`; Windows changed the line ends of the example pack's test form and 24
   pack tests failed there. Fixed with `*.pdf binary` and `docs/packs/example/** -text`.
6. **The picker blocked an agent**: `scripts/affected_tests.py` ran for more than 9 minutes on the last fix. Not diagnosed.
7. **Stale time.** `scripts/slow-tier.tsv` gives the market weapon test 461 s; it now takes most of 880 s (two tests
   together, the fix agent's run). No check reads that column.
8. **E2.2 closed by the pull request check**, not by a full local run; the count floors were not raised (no floor went
   down). Decision block on CODEX-29, tag `todd-review`.
9. **GitHub Actions budget** (operator, 2026-12-20). The repo is public (`gh api /repos/electricm0nk/codex --jq .private`
   prints `false`) and uses only standard runners (`grep -rhn 'runs-on' .github/workflows`). Whether its runs are
   billed is for the operator to read on the billing page. 9 of 12 workflow files have no `cancel-in-progress`
   (`grep -L cancel-in-progress .github/workflows/*.yml | wc -l`). The lead cancelled superseded runs by hand and kept
   to one push per fix round.
10. **Test broker** (source: the test-broker session; the lead ran the proof runs). On 2026-12-20 the two test machines
    left direct ssh; the door's machine list on the host was set empty. Proof runs with the broker client: first a link
    failure (the image had no `mold`), then a reset that left no login keys, then green: 64 tests on a leased machine
    in 55 s. On 2026-12-21 both machines moved to this repo's own test image (user `tester`, warm build, pinned PCGen
    data); the lead has not run a large suite there. The owner's plan (2026-12-20): one thin self-hosted runner pod per
    repo that calls the broker; this repo is not on that list yet. `scripts/run_tests.sh` cannot lease; that is work
    for the next package.
