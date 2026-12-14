---
title: STC-49 — workflow instruction
artifact_type: workflow-instruction
bundle_id: STC-49
date: 2026-12-10
status: launched 2026-12-13
---

# STC-49 — workflow instruction

> **OPERATING METHOD.** A `Workflow` script, run from a live local session by the lead, after the operator's go. One
> agent call per card, in its own worktree, model set on the call. Three lanes at once. **The cards live in YouTrack**
> (§2.6): the agent moves its own card to `In Progress` at the start and to `Done` at the end. The lead never edits
> shipping code. A dispatched agent gets one turn: it commits and pushes before it ends, even a partial result.

## 1. Preflight (E0.1 runs it; the lead runs it again at every resume)

Each line prints its expected output. Paste the output in the receipt.

| # | Check | Expected |
|---|---|---|
| 1 | **First step of every go (operator, 2026-12-11; `decisions.md` D-30).** In the `tranche-49` worktree: `git status --porcelain \| wc -l`, then `git fetch origin && git merge --no-edit origin/develop`; `git rev-parse --abbrev-ref HEAD`; `git merge-base --is-ancestor origin/develop HEAD; echo $?` | `0` before the pull; branch `tranche-49`; merge clean; `0` (develop is inside the branch). **A conflict does not stop the launch (operator, 2026-12-11; D-31):** the lead resolves it itself (keep both sides' rows in the shared files of `risks-and-open-questions.md §4`; this package's folder keeps this branch's text; for any other file, read both sides and keep what `develop` did plus what this branch needs), runs `bash scripts/verify.sh --only doc-links` and the type check if a frontend file was in conflict, commits the merge, logs a retro `incident` that names each file, and goes on |
| 2 | `grep -c 'Operator replies' docs/stc/stc-49-gear-tabs-and-campaign-screens/progress.md` then read the section | a written "go" from the operator |
| 3 | `git status --porcelain \| wc -l` and `git worktree list` | `0`; no `stc49-*` worktree yet, or only known ones |
| 4 | `git push -u origin tranche-49` (first launch only) | branch exists on origin |
| 5 | the overlap command of `risks-and-open-questions.md §4` | the list in that table, or the difference written down |
| 6 | `ls scripts/run_tests.sh apps/desktop/scripts/ui-smoke/run.mjs` | both exist |
| 7 | `df -h --output=avail $HOME \| tail -1` | at least 40 GB (the full check of E6.2 needs about 24 GB) |
| 8 | YouTrack: search `tag: STC-49-intake` and `subtask of: CODEX-53`; compare with `youtrack.md §2–3` | 15 and 27 cards (plus mid-run cards), or the difference written down |
| 9 | YouTrack: the board read of `youtrack.md §6` (`GET` only) | `200`, and the board lists CODEX-53 |
| 10 | `tag: needs-todd #Unresolved` | read every answered question; none unanswered that blocks the next card |

## 2. Orchestration

> 🟡 **UNATTENDED MODE (operator, 2026-12-11; `decisions.md` D-31).** The operator is on the road and cannot answer.
> *"all my answers would be - go figure it out."* So: (1) decide and flag, do not ask; (2) no question waits for the
> operator: where this file or a card says "`needs-todd`, then wait", the lead (or the agent, for its own card)
> picks the option it recommends, writes a comment on the card that starts with
> `Decided without the operator, may be overturned:` and gives the decision, the options and what changes if it is
> overturned, adds the tag **`todd-review`** (D-32; not `needs-todd`), logs it in `progress.md ## DISCOVERED`, and
> **continues**. `needs-todd` is only for a card that **waits** for the operator's answer; never use it for a
> decision already made. The decision also goes into a block at the top of the card's description (the form is in
> `decisions.md` D-32). At each reconcile the lead moves a wrong tag (`tag todd-review untag needs-todd`) and
> writes a missing block; (3) a blocker is cleared by work, not parked; (4) closure is the goal. What
> this does **not** permit: a forced push, a commit on `develop`, `develop → test` or `test → main`, a write in
> another package's files, a secret in any output, or publisher art in the repo. If only one of those would clear
> a blocker, that card stops and the other lanes go on.

### 2.1 Limits
Three lanes at once (`epic-breakdown.md §1`), one card at a time in each. At most 3 cargo lanes on this machine; only
E5.2, E5.3, E6.2 and the closure start cargo. An agent that starts cargo sets
`CARGO_TARGET_DIR=$HOME/cargo-target/stc49-<card>`, one per worktree, deleted when it finishes; never under `/tmp`.
Test lanes: `technical-requirements.md §2`. Tests go through `scripts/run_tests.sh`.

**Exit code 75 is a slot wait, not a result.** A cargo stage that ends with exit code 75 never got a cargo slot. No
tests ran. It is not a failure and not a pass. Run the stage again. Do not open a card for it and do not mark a card
`Done` on it.

### 2.2 Dispatch prefix (every agent prompt starts with this)
1. Your card is `<CODEX-n>` = `<package card>`. Read it in YouTrack first. Then read only: your card in
   `epic-breakdown.md` (and its §2, §3), the `decisions.md` entries it names, the part of `technical-design.md` it
   names, and the intake cards it serves (`youtrack.md §3`), with their comments.
2. Do the YouTrack start step of §2.6 **before any other work**.
3. Work in `.worktrees/stc49-<card>` on branch `stc49/<card>`, cut from `origin/tranche-49`. `git status --porcelain`
   before the first write; if it names a file you did not change, stop. Never `git stash`.
4. Write only your lane's files (`epic-breakdown.md §2`). Never `character_hub.rs`, `equipment_catalog.rs`,
   `spell_catalog.rs`, the UI smoke spec (E6.2 only), or another package's folder.
5. Test first. No stubs. No package or tranche name in code, tests or file names. No third-party game name except PF
   and SF. Screens show the engine's numbers.
6. Your gate: `cd apps/desktop && npm test` and `npm run typecheck`, through `scripts/run_tests.sh`; try `test-01` and
   `test-02` first, local if busy; never wait for a guest. Not the full check. Exit code 75 = run it again.
7. A new test file gets its row in `docs/testing/test-inventory.tsv`; then `python3 scripts/test_inventory.py render`
   and `check`.
8. Every figure carries its command and its denominator. Mark estimates.
9. Log retro events as they happen (`scripts/retro.py`, `RETRO_ACTOR=stc49-<card>`).
10. Write your receipt (§7). Commit and push (§5). Then do the YouTrack end step of §2.6. Then end.

### 2.3 Script shape
```js
export const meta = { name: 'stc-49', description: 'Gear tabs, mannequin, campaign screens; cards in YouTrack',
  phases: [{title:'E0'},{title:'Lanes G, N, C'},{title:'E6'},{title:'E7'}] }
const card = (id, tier) => agent(prompt(id), { model: tier, label: id, phase: ... }) // model on every call
// E0.1; then parallel([laneG, laneN, laneC]) where each lane is a for-loop over its cards, in order;
// laneN awaits E1.1 before E4.1, then runs E4.4; then E6.1, found cards, E6.2; then E7.1 … E7.6 one after the other.
```
After each call the **lead reads the receipt and the card in YouTrack** (§2.7) before it dispatches that lane's next
card. A card whose receipt is not `complete` is dispatched again (`partial`) or waits for the operator
(`blocked-escalated`); its lane does not go past it; the other lanes go on. Models: `epic-breakdown.md §1`. Never omit
`model`.

### 2.4 Waves and the lead's reconcile
A wave is one finished card. After every wave the lead does the reconcile of §2.7, appends one line to `progress.md`,
then dispatches that lane's next card in the same turn. A landed wave triggers the next dispatch; the lead does not
stop to report.

### 2.5 Ruling needed
The agent writes the question in a comment on its card: the context in 3 sentences, at most 3 options, its pick. It
adds the tag `needs-todd`. It sets its own card back to `Open` (a card waiting on an answer is not "in progress"),
writes its receipt as `blocked-escalated`, and ends. Per `decisions.md` D-25, cards that depend on it wait; other lanes
continue. When the operator answers (a comment, or `progress.md ## Operator replies`), the lead removes the tag,
copies the answer into `progress.md`, and dispatches the card again.

### 2.6 YouTrack protocol (every agent, every card)
Tools: the `youtrack` MCP tools (`get_issue`, `update_issue`, `add_issue_comment`, `manage_issue_tags`,
`create_issue`, `link_issues`, `search_issues`). Never print the key. Card map: `youtrack.md`.

1. **Start.** `get_issue` your card. If it is `Done`, stop and tell the lead. Else `update_issue` State =
   `In Progress`. Comment: `Started. Worktree stc49/<card>. Base <short SHA>.`
2. **During.** Comment at each real step (test red for the right reason, test green, pushed), one or two lines. Not a
   diary: the repo holds the proof.
3. **Done.** Only when your receipt says `complete`, every acceptance item holds and your work is pushed to
   `tranche-49`: comment with the receipt path, the commit SHA, and the test names that went red then green; then
   State = `Done`.
4. **Partial.** Comment: what closed, what remains by sub-cause (sums to the total). State stays `In Progress`; the
   lead dispatches again.
5. **Blocked.** §2.5.
6. **Found work.** Work that is not in your criterion but is real:
   - `create_issue`: project `CODEX`, type `Task`, parent `CODEX-53`, summary `Found in <your card>: <what>`,
     description with the evidence command and the output. If it is for a later package instead, type `Feature` with
     the tag of that package's intake, no parent.
   - Add the new `Task` to the board (`youtrack.md §6`) and check it is there.
   - `link_issues` `relates to` your card. Comment on your card with the new ID.
   - Append it to `progress.md ## DISCOVERED` with the same ID.
   - If it blocks your card, your card is `partial` and says so. If it blocks the Definition of Done, it is a blocker
     (§8): attacked, never parked. If it blocks nothing in the package, ask with `needs-todd` whether to do it here.
7. **Log the process.** Each time a YouTrack step works the first time, fails, needs a workaround or costs noticeable
   time: `RETRO_ACTOR=stc49-<card> python3 scripts/retro.py note --tag youtrack --summary "<step, what happened,
   workaround>"` (`decisions.md` D-26). The lead logs its reconcile fixes the same way.
8. **If YouTrack cannot be written** (error, 401, outage): do the repo work, write `YT-PENDING: <card> -> <state>` in
   the receipt, and the lead applies the state change at reconcile. Log an `incident` retro event.

### 2.7 The lead's reconcile (after every wave, and at resume)
This is the control that keeps the board true; the agent's own write is the first line, this is the second.
1. `search_issues` `subtask of: CODEX-53` with State. Compare with the receipts in `artifacts/`:
   - a receipt `complete` and the card not `Done`: fix the card, log a `correction` (`--verified-by` the two reads);
   - a card `Done` and no receipt, or a receipt that is not `complete`: **reopen** the card, comment, log a `rework`;
   - a card `In Progress` with no live agent: set it back to `Open` and dispatch again.
2. Every card of `subtask of: CODEX-53` is on the board (`Board {Codex STC-49}: STC-49`); add any that are not.
3. `tag: needs-todd #Unresolved`: list them in `progress.md`.
4. Add every new card to `youtrack.md §3` (a "Mid-run" table at the end).
5. Write the one-line wave result in `progress.md`.

## 3. Dispatch protocol: one card, one agent
No two agents write in one tree. No agent is dispatched for a card whose dependencies (`youtrack.md §3`) are not
`Done`. No agent is dispatched at one diagnosis twice: a named defect has one owner card.

## 4. Environment
`technical-requirements.md §1–2`. Node and Rust through the repo's toolchain. Never `git stash`.

## 5. Git
- Base: `git fetch origin && git worktree add .worktrees/stc49-<card> -b stc49/<card> origin/tranche-49`. Check the
  base is real: `git merge-base --is-ancestor origin/tranche-49 HEAD` exits 0.
- Commit small; the message names the card (`E1.3`); no package names in code. End each commit message with the
  co-author line the session gives.
- Land on `tranche-49`: `git fetch && git rebase origin/tranche-49 && git push origin HEAD:tranche-49`; on a rejected
  push repeat up to 5 times; **never force-push**. After a rebase that touched `docs/testing/test-inventory.tsv`,
  render and check again before the push. Then delete the card branch and worktree when nothing is unmerged.
- The lead owns `tranche-49`. The lead commits only planning docs (`progress.md`, `youtrack.md`).

## 6. Audits (on the card's diff against `origin/develop`, before and after)
1. Bundle-tag leaks: `git diff origin/develop... -- . ':!docs/stc' | grep -nE '^\+.*\b(sd[0-9]+_|SD[0-9]+_|Sd[0-9]+|t_[0-9a-f]{8,})\b'` prints nothing.
2. No-stub: `git diff origin/develop... -- crates src apps scripts | grep -niE '^\+.*\b(STUB|MOCK|placeholder|not yet implemented|todo|fixme|hack)\b'` prints nothing.
3. Name guard: `git diff origin/develop... | python3 scripts/name_term_guard.py --scan-stdin` exits 0.
4. Wired integration: the four checks of `docs/governance/no-stub-mvp-doctrine.md`, section "Per-cycle audit", output pasted.
5. Write scope: `git diff --name-only origin/tranche-49...` names only files of the card's lane (`epic-breakdown.md §2`).

## 7. Receipt
Path `artifacts/epic_<n>/<card>_cycle_receipt.md`. The chassis schema (Card ID = the CODEX number; Status:
`complete | partial | blocked-escalated`), plus four rows for this package: **YouTrack:** the card's final state and
the comment count; **Found cards:** IDs made; **Smoke rows this change breaks or needs:** ids, for E6.2; **Does not
cover:** what the proof leaves out (AGENTS.md rule 7). A receipt without the test names, the red-then-green evidence,
and the build scope with SHA is a summary, not evidence. `partial` needs its remainder to sum to its total. Needing
more cycles is `partial`, never `blocked-escalated`.

## 8. Blockers and rulings
A blocker on the Definition of Done is cleared or escalated; never parked. Escalate with `needs-todd` (§2.5) **and**
an entry in `progress.md ## Open blockers` (what blocks, what was tried, the ruling needed). The entry pauses what
depends on that card (`decisions.md` D-25). It is a request, not a way to close.

## 9. Resume
After a stop, the lead reruns §1 and §2.7, then in each lane dispatches the first card whose dependencies are `Done`
and which is not. Never replays a `Done` card.

## 10. Operator replies
`progress.md ## Operator replies` is the operator's channel for the go and for rulings. Comments on YouTrack cards
count too; the lead copies each into that section with the date.

## 11. Closure (E7)
In order: E7.1 scan (stops everything if short); E7.2 retrospective (cited from `references/README.md` in the same
commit); E7.3 sweep; E7.4 version, architecture docs, `release-notes.md`, `receipts.md`; E7.5 PR, merge by the lead
when green, watch `publish-tester-release.yml` on `develop` to green; E7.6 graphify last, then `CODEX-53` to `Done`.
Cross-reference audit before E7.5:
`grep -rn --exclude=workflow-instruction.md 'docs/release\|programs/codex/requirements' docs/stc/stc-49-gear-tabs-and-campaign-screens/`
prints nothing, and `bash scripts/verify.sh --only doc-links` passes. The lead never opens or merges
`develop -> test` or `test -> main`.
