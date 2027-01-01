# Gear tabs and campaign screens retrospective — STC-49 (tranche-49)

**Package:** `docs/stc/stc-49-gear-tabs-and-campaign-screens/`. **Branch:** `tranche-49`, first package commit
`72fafb0b87` (2026-12-10, authoring); launched 2026-12-13, first card started 2026-12-14 02:22 UTC (the start comment
on CODEX-54).
**Written:** 2026-12-15 by card E7.2 (CODEX-75), from `docs/retro/events/stc49-*.jsonl`, the YouTrack board, the
receipts in the package's `artifacts/` and git, at `origin/tranche-49` = `4990c22b93`.
**State when written:** 41 of 46 cards under CODEX-53 `Done`; E7.2 (this card) `In Progress`; E7.3 to E7.6 `Open`.
The pull request, the merge and the build are E7.5's and are not in this page.

Every figure below carries its command. A figure with no command is marked an estimate.

## 0. How to re-derive the figures

```bash
python3 scripts/retro.py summary --since 2026-12-13 --json   # the whole log since launch, every package (57 events)
# this package only (its cards and its lead write files named stc49-*):
python3 - <<'PY'
import json, glob, collections
ev = [json.loads(l) for f in sorted(glob.glob('docs/retro/events/stc49-*.jsonl')) for l in open(f) if l.strip()]
print(len(ev), collections.Counter(e['type'] for e in ev))
print(collections.Counter(e.get('recurrence_key') for e in ev if e['type'] == 'incident'))
print(sum('youtrack' in (e.get('tags') or []) for e in ev))
PY
# YouTrack (web API, key as the youtrack MCP server holds it; never printed):
#   GET /api/issues?query=subtask of: CODEX-53&fields=idReadable,customFields(name,value(name)),tags(name)
```

The selector is the file name, not the date: STC-47's lead and the test-speed work wrote events in the same window,
so `retro.py summary --since 2026-12-13` counts 57 events, of which 4 are not this package's (53 below).

## 1. Raw tally

| Figure | Value | Command |
|---|---|---|
| Event files of this package | 28 | `ls docs/retro/events/stc49-*.jsonl \| awk 'END{print NR}'` |
| Events | 53 | the Python of section 0, first line |
| By type | note 28, verification 9, correction 7, incident 5, rework 2, deferral 2 | the same |
| Notes tagged `youtrack` | 25 = 21 by card agents (21 actors) + 4 by the lead | the Python of section 0, third line; `e['actor'] != 'stc49-lead'` for the split |
| Incident keys | 5 incidents, 5 different keys (`ui-smoke-first-probe-timeout`, `smoke-reset-ring`, `ui-smoke-cold-build-launch-timeout`, `dev-build-empty-corpus-bundle`, `smoke-click-on-disabled-control`) | the Python of section 0, second line |
| `verify.sh --only` runs on this box | 9, 0 failing | `retro.py summary --since 2026-12-13` VERIFICATION, actors `stc49-*` |
| Cards under CODEX-53 | 46 = 27 work cards (CODEX-54..79, 81) + 19 found Tasks | YouTrack `subtask of: CODEX-53` (46 rows); 27 from `youtrack.md §3` |
| Card states | 41 `Done`, 1 `In Progress` (this card), 4 `Open` (E7.3..E7.6) | the same search, field State |
| Found cards: who found them | lanes 3 (102, 103, 106); E6.1 3 (107, 108, 109); E6.2 9 (122, 126, 128, 129, 138, 139, 140, 141, 148); found cards 3 (109 -> 116, 122 -> 131, 141 -> 142); E7.1 1 (149) | the `Found in` summaries of the same search; `progress.md ## DISCOVERED` |
| Feature cards for a later package | CODEX-150 (made here); CODEX-101 and CODEX-135 retagged here | YouTrack `project: CODEX tag: next-package-intake` (3 rows) |
| Cards tagged `todd-review` (decided without the operator) | 15 | `subtask of: CODEX-53` rows whose tags hold `todd-review` |
| Cards tagged `needs-todd` | 0 | YouTrack `project: CODEX tag: needs-todd` |
| Cycle receipts | 40 | `find docs/stc/stc-49-gear-tabs-and-campaign-screens/artifacts -name '*cycle_receipt.md' \| awk 'END{print NR}'` |
| Workflow runs | 5: `wf_68167c68-f37`, `wf_25b2edc1-8ef`, `wf_b49e9ea5-8a8`, `wf_6efd2be5-d6d`, `wf_8d44b74e-c81` | `progress.md ## Cycle log` |
| Agents per run | 19, 10, 10, 8, not yet counted (run 5 is live while this is written) | the same |
| Commits on the branch, no merges | 131 (62 of them `docs…`) | `git log --no-merges --oneline origin/develop..origin/tranche-49 \| awk 'END{print NR}'` and `awk '$2 ~ /^docs/'` on the same list |
| Size of the change | 169 files, 9,743 lines added, 603 removed; 74 files under `apps/desktop`, 55 under `docs/stc`, 29 under `docs/retro`, 6 under `src/campaign` | `git diff --shortstat origin/develop...origin/tranche-49`; `git diff --name-only … \| awk -F/ '{print $1"/"$2}' \| sort \| uniq -c` |
| Attempts on the two long cards | E6.2 (CODEX-73): 7; E7.1 (CODEX-74): 4 | the `Status:` lines of their receipts |
| Wall time, first card start to E7.1 Done | about 32 h (2026-12-14 02:22 UTC to 2026-12-15 10:07 UTC) | **estimate**: the CODEX-54 start comment and the CODEX-148 `Done` time in the E7.1 receipt |

## 2. What the data says

1. **The lanes were clean; the real app was not.** All 19 cards of the lanes run were `complete` on the first try
   (`progress.md`, cycle log, 2026-12-14). The frontend unit tests and the type check were green on every one. Then
   E6.1 and E6.2 looked at the running app, and that phase and its found cards raised 16 more cards (the 19 found
   Tasks less the 3 the lanes found). Not all 16 are product faults (CODEX-109 hands over checks, CODEX-131 and 148
   were smoke timing, CODEX-138 a wrong row, CODEX-149 a retag), but most changed product code. The unit gate proves the rule in a model file;
   it cannot see the laid-out page, the corpus the app loads, or the time a write takes. `acceptance-and-verification.md
   §4` said this in advance; the count shows how large the gap was.
2. **The largest single cause was outside every card's lane.** CODEX-122: a dev build took the empty `data/corpus`
   folder beside the binary as the repo root, so the app knew only the fixture corpus. 22 smoke rows were red on it,
   on `develop` too, and 16 rows had been written from the design and never seen on a real screen (the incident
   `dev-build-empty-corpus-bundle`). Fixing it (`b6a8f792e8`) loaded the whole corpus, and that exposed three more
   faults (CODEX-138, 140, 141) and the speed card CODEX-139.
3. **Smoke timing produced most of the wrong claims.** Of the 7 corrections, 4 are a card or receipt that read a
   timing or probe effect as a product fault: CODEX-73 attempt 1 (load 45 on the box), CODEX-138 (the probe matched
   whole option text), CODEX-148 (the row waited 4 s for a 4-20 s move), and the three gear rows of CODEX-131
   (incident `smoke-click-on-disabled-control`: the probe's click on a disabled control reports `ok`). Each was
   cleared by a longer wait in the row. **The mechanism was not built:** the probe still clicks a disabled target
   and says `ok` (the incident's own `resolution` field). By `AGENTS.md` rule 8 this is a missing control, not bad
   luck; it is written down in section 6 as a choice not made here.
4. **Two long cards were dispatched again while their blockers were open.** E6.2 attempts 5 and 6 found CODEX-138,
   140 and 141 still `Open`, changed nothing, and ended `partial` (the CODEX-73 receipt, "Attempt 5" and "Attempt
   6"). E7.1 attempts 2 and 3 did the same on CODEX-142 and 148 (the E7.1 receipt). The script retried a `partial`
   card without first reading the state of the cards that held it. `workflow-instruction.md §3` says no card is
   dispatched while its dependencies are not `Done`; the found cards were not written into that dependency list.
5. **AGENTS rule 10 held.** No full local check and no release check ran. The one full UI smoke ran once, at
   `0344d7e6b3`, after the five product cards it waited on; later runs were of single rows, each with its head (the
   CODEX-73 receipt). One deferral (E6.2's) records the wait for that one run.

## 3. What worked

- **Unattended mode (D-31).** The operator could not answer. 15 cards carry `todd-review`, each with a decision
  comment; no card waited. The split of `needs-todd` (waits) and `todd-review` (decided) arrived mid-run (D-32,
   2026-12-14) and the lead moved the 9 cards in one pass.
- **Found work became cards, not notes.** Every gap in `progress.md ## DISCOVERED` carries a YouTrack ID, and every
  found Task is `Done` before closure (E7.1 receipt, row 10).
- **Fix the cause once.** CODEX-122 fixed the corpus root for every dev build and every later smoke run, instead of
  re-pinning 22 rows.
- **Write-scope discipline across packages.** STC-48 ran beside this package; no file under its folders or its three
  book files was written (the audits of `workflow-instruction.md §6` in each receipt).

## 4. What did not work

- **The unit gate is a weak proxy for a screen package** (section 2, item 1). A screen card's own gate never ran the
  app; the first look at the app was E6.1, after all 19 lane cards were `Done`.
- **E6.1 could not do its own job.** Its card asks for the app to be run; `workflow-instruction.md §2.1` bars E6.1
  from cargo. It handed the in-app checks to a found card (CODEX-109). A text conflict in the package itself
  (`note`, tag `process`, actor `stc49-E6.1`).
- **The push loop skipped render and check once.** E1.1 rebased onto E4.3, pushed, and `tranche-49` carried a stale
  `test-inventory.md` for one commit (`6dfbe1a61c`; `rework`, actor `stc49-E1.1`).
- **A layout rule tested by style values, not by the page.** CODEX-116's first layout pinned `flex-shrink` weights in
  a unit test; the money row sat in another column and never yielded; the figure stayed cut at 1024x600 (`rework`,
  actor `stc49-CODEX-116`).
- **Debug-build smoke is slow and loaded.** Two incidents are launch waits on this box (first probe at load 45-52;
  cold Tauri build under load 24). CODEX-109 measured a first window paint of about 8 minutes on an unoptimized
  debug build (`note`, tag `desktop-run`).
- **A guest without `npm ci` fails every test file silently** (0 of 5, no error text; `note`, tag `gate`, actor
  `stc49-E4.4`).

## 5. How the YouTrack process worked and did not

This section is required by `decisions.md` D-26. It is built from the 25 `youtrack` notes (the Python of section 0)
and from reads of the board on 2026-12-15.

**How the run used YouTrack.** The lanes ran **unattended**: one Workflow run (`wf_68167c68-f37`) dispatched E0.1
and the three lanes, each card's agent moved its own card (`In Progress` at the start, `Done` at the end) and
commented, and nobody watched between cards. The lead did **not** do the reconcile of `workflow-instruction.md §2.7`
after each card, as §2.3 and §2.4 describe: a Workflow script cannot stop for the lead between cards, so the lead
did its reconcile **once, when the lanes ended**, and once at the end of each later run (`progress.md`, cycle log,
2026-12-13 run-shape line and each run's line). The agent's own write was therefore the only control on the board
for the length of a run.

**What worked.**
- The MCP tools for the start step, comments, tags and `Done` worked the first time on every card that logged a
  note: 20 of the 21 agent notes say "first time" or "no workaround" (regex `first time|no workaround` over the
  summaries); the 21st is E6.2's `Submitted` note below. Two of the 20 also record a worktree made in the wrong place.
- Building the package's cards by REST in one script (epic, 26 work cards, type, state, parent, relates, sprint):
  every call `200` the first time (lead note, 2026-12-11). CODEX-80 and CODEX-81 were added the same way.
- The end-of-run reconcile caught every drift it was built for. At the lanes' end: 3 found cards left in
  `Submitted` (CODEX-102, 103, 106), set `Open`; no card missing from the board. At later reconciles: the
  `needs-todd`/`todd-review` sort, the missing D-32 block on CODEX-122.
- The board held every card at each reconcile (59, then 62 on the sprint; `progress.md`).
- At the end, the board is true: 41 `Done` under CODEX-53, each with a receipt that says `complete`; `needs-todd`
  empty; `STC-49-intake` all `Done`.

**What did not work.**
- **`create_issue` makes a card in `Submitted`, not `Open`.** The protocol (`§2.6` step 6) does not say to set the
  state. Agents that knew set `Open` themselves (E6.1, E6.2 attempt 4); the lanes did not, and the lead fixed 3 at
  reconcile. Two Feature cards are still `Submitted` (CODEX-101, CODEX-150; `project: CODEX tag: next-package-intake`).
- **The MCP tools have no board call.** Every found card's board add went through the web API of `youtrack.md §6`
  (notes of E2.1, E4.4, E6.1, CODEX-109, CODEX-141, E6.2).
- **The decision was hard to find.** The operator could not find the decision on CODEX-73: it sat inside a long
  comment. The lead added the TODD REVIEW block at the top of the description and wrote it on 9 cards (lead note,
  2026-12-14 13:53). D-32 was then extended so every agent writes it.
- **`needs-todd` was used for decisions already made.** Until D-32 (2026-12-14) agents tagged decided cards
  `needs-todd`, as `§2.5` said; 9 cards were moved by the lead.
- **The start comment is not on every card.** 7 started cards have no comment starting `Started` (CODEX-62, 66, 68,
  103, 126, 128, 149) (`GET /issues/<id>/comments` for the 46 cards, regex `^Started`; 34 of 46 match; the other 5
  are E7.3..E7.6, not started, and CODEX-131, closed by CODEX-122). The state change happened on those cards; the
  comment did not.
- **The `youtrack` note was not logged by every agent.** 28 actors wrote events; notes tagged `youtrack` come from
  22 of them (21 card agents and the lead) (`grep -l youtrack docs/retro/events/stc49-*.jsonl | awk 'END{print NR}'`). No events file at all
  exists for E3.2, E4.1, E4.2, E4.3, E5.1, E5.2, E7.1, CODEX-102, 103, 126, 128, 142, 149 (the file list against
  the card list). So the "first time" figure above is of the agents that wrote a note, not of all cards.
- **Retry without reading the blockers' state** (section 2, item 4): the board held the answer (the blocking cards
  were `Open`), and the script did not read it before dispatching E6.2 and E7.1 again.
- **Two agents made their worktree under the lead's tree** (a relative `.worktrees` path from the lead's cwd) and
  moved it with `git worktree move` before any write (notes of E5.4 and CODEX-108). Not a YouTrack step, but logged
  under that tag.

**Net.** As a card store and a status board for an unattended run, YouTrack worked: every card's state is true at
the end, and the reconcile was enough to fix what agents left wrong. As a control during a run, it was only as good
as each agent's own write, because the lead reconciled at the end of runs, not after each card.

## 6. Changes for the next package

1. Write the state into the found-card step: `create_issue`, then `update_issue` State = `Open` (or one command with
   the state), then read it back. The same for a Feature.
2. In the Workflow script, before a retry of a `partial` card, read the state of the cards its receipt names as
   holding it; dispatch only when they are `Done`. This is the mechanism for item 4 of section 2.
3. Put a reconcile step inside the Workflow script (a read-only agent after each wave that compares receipts and the
   board), since the lead cannot do it between cards.
4. Give a screen package's cards one in-app check before `Done` (a smoke row run on a guest), or make E6.1 a card
   that may start the app. E6.1's card and `§2.1` must not contradict each other.
5. The UI probe should refuse a click on a disabled control so the runner retries. **Not built here**, by choice: it
   is harness code outside this card's scope; recorded so the next package can take it (AGENTS rule 8).
6. Put `npm ci` in the guest gate command, and render plus check inside the push retry loop.

## 7. Not covered

- Events a test guest wrote on the guest itself are not in the repo log; the 9 verification runs are of this box only.
- The five-run picture is from `progress.md`, not from the run journals; run 5 is live while this is written.
- The "worked first time" figure is self-reported by the agents that wrote a note (21 card agents of 27); no agent's
  claim was checked against the YouTrack activity log.
- Card state history (when each card went `In Progress` and `Done`) was not read; only the final state and the
  comments.
- The sort of corrections by cause (section 2, item 3) is a reading of free-text `subject` fields: an estimate.
