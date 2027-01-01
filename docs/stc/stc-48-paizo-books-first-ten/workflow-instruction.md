---
title: STC-48 — workflow instruction
artifact_type: workflow-instruction
bundle_id: STC-48
date: 2026-12-09
status: authored, not launched
---

# STC-48 — workflow instruction

> **OPERATING METHOD.** A `Workflow` script, run from a live local session by the lead, after the operator's go. One agent call
> per card, in its own worktree, model set on the call. **The cards live in YouTrack** (§2.6). The lead never edits shipping
> code. A dispatched agent gets one turn: it commits and pushes before it ends, even a partial result.

## 0. The go command (operator says "go"; the lead does these in order)

| Step | Do | Expected |
|---|---|---|
| 1 | **Pull `develop` into this worktree.** `git status --porcelain \| wc -l` first; if it is not `0`, the lead commits its own planning-doc changes and goes on (a file the lead did not change is another writer: find it with `git worktree list` and the reflog before any write). Then `git pull --no-rebase origin develop`; then `git rev-list --count HEAD..origin/develop` | the pull is clean, or **the lead resolves the conflict itself and goes on** (rule below); `0` |
| 2 | Write the go in `progress.md ## Operator replies`, with the date and the `develop` SHA of step 1 (`git rev-parse --short origin/develop`) | one new line |
| 3 | Run the preflight of §1 | every check prints its expected output |
| 4 | Write the `Workflow` script (§2.3) and start it | E0.1 is dispatched |

**The operator is away after the go (operator, 2026-12-11: *"address it autonomously, and then start the run ... all my answers would be - go figure it out"*; `decisions.md` D-22).** The lead asks nothing at the go. It fixes what it finds and starts the run.

- **The away rule never overturns a ruling the operator already made** (operator, 2026-12-14, after a 500 MB ruling was replaced by an agent's pick). A ruling written in a hand-over, a card, `decisions.md` or `progress.md` stands, in whatever words it is recorded. If you think it is wrong, build it as ruled and say why in a `todd-review` block.
- **A merge conflict in step 1:** the lead resolves it. In a package doc under `docs/stc/stc-48-paizo-books-first-ten/`: keep this branch's text and take the other side's new facts. In any other file: take `develop`'s side (this branch has changed only package docs and retro events before launch; check with `git diff --name-only origin/develop...HEAD`). Then `bash scripts/verify.sh --only doc-links`, commit the merge, and log a retro `incident` with the files and the choice made.
- **A preflight check that fails in step 3:** the lead fixes the cause and runs the check again. It logs what it did.
- **The one thing the lead cannot fix:** STC-47 not merged (check 2). Then the run does not start; the lead says so and waits for the merge. It does not ask.

## 1. Preflight (E0.1 runs it; the lead runs it again at every resume)

Each line prints its expected output. Paste the output in the receipt.

| # | Check | Expected |
|---|---|---|
| 1 | `grep -c 'Operator replies' docs/stc/stc-48-paizo-books-first-ten/progress.md` then read the section | a written "go" from the operator |
| 2 | `git fetch origin && git merge-base --is-ancestor 7da9ca6a6a origin/develop; echo $?` | `0` (STC-47's book tools are in `develop`) |
| 3 | `git rev-list --count HEAD..origin/develop` on `tranche-48` (the pull is step 1 of §0; at a resume, pull again the same way); `git rev-parse --abbrev-ref HEAD` | `0`; branch `tranche-48` |
| 4 | `ls scripts/book_onboarding_check.py scripts/book_inventory_producer.py scripts/book_census.py` | all three exist |
| 5 | `bash scripts/verify.sh --only preflight-oracle` | exit 0; `PCGEN_ORACLE_SHA` equals `scripts/pcgen-oracle-pin.env` |
| 6 | `df -h --output=avail $HOME \| tail -1` | at least 60 GB |
| 7 | `git status --porcelain \| wc -l` and `git worktree list` | `0`; no worktree of this package yet, or only known ones |
| 8 | `git push -u origin tranche-48` (first launch only) | branch exists on origin |
| 9 | YouTrack: search `tag: STC-48-intake` and `subtask of: CODEX-1`; compare with `youtrack.md §2–3` | 15 and 43 cards since the E6.6 design step of 2026-12-14 (plus mid-run cards), or the difference is written down |
| 10 | YouTrack: sprint add of `youtrack.md §6` on a throwaway read (`GET` only) | `200` |
| 11 | `project: CODEX tag: needs-todd #Unresolved` | read every answered question; none unanswered that blocks the next card |

If check 2 fails, **stop**: the package is not launchable. Say so in `progress.md ## Open blockers`; do not work around it.

## 2. Orchestration

### 2.1 Limits
At most 3 cargo lanes at once. Book cards run one at a time (`epic-breakdown.md §1`), so in practice: one book card, plus E3.1 and one E6 card beside it (3 lanes, the limit).
Each agent sets `CARGO_TARGET_DIR=$HOME/cargo-target/stc48-<card>`, one per worktree, deleted when it finishes.
Test lanes: `technical-requirements.md §2`. Tests go through `scripts/run_tests.sh`.

**Exit code 75 is a slot wait, not a result.** It is merged and read (E0.1, `grep -n '75\|slot wait' scripts/verify.sh scripts/run_tests.sh scripts/compile-cache.sh`). Every cargo start is counted against `RUN_TESTS_MAX_CARGO` (3); a start that finds no slot within `CARGO_LIMIT_WAIT` (2400 s = 40 minutes, polled every 5 s; `scripts/compile-cache.sh` `cargo_slot_wait`) exits 75 and no tests ran. The text differs by door: `scripts/compile-cache.sh` prints `cargo: 3 or more cargo processes ran for 2400 s; not started`; `scripts/run_tests.sh` (its own wait before it starts, `RUN_TESTS_LOCAL_WAIT`, 2400 s) dies with `this box kept 3+ cargo processes for 2400 s; nothing was run`, exit 75; only a `scripts/verify.sh` stage prints `cargo slot wait ran out` (`stage_fail`, and the summary line `slot wait ran out: <stages>`). So **the exit code 75 is the test, not the sentence**: any of the three messages with exit 75 is a slot wait. It is not a failure and it is not a pass. Run the stage again. Do not open a card for it, do not hunt for a defect, and do not mark your card `Done` on it. Source: the STC-46 lead's note of 2026-12-09 on STC-46 card E7.1; merged in `develop` (STC-46, PR #440); corrected here by E0.1 (the earlier text named only the `verify.sh` sentence and said the code was not merged).

### 2.2 Dispatch prefix (every agent prompt starts with this)
1. Your card is `<CODEX-n>` = `<package card>`. Read it in YouTrack first. Then read only `epic-breakdown.md` (your card and the book criterion), `technical-design.md`, and what they cite.
2. Do the YouTrack steps of §2.6 first (move to `In Progress`).
3. Work in `.worktrees/stc48-<card>` on branch `stc48/<card>`, cut from `origin/tranche-48`. `git status --porcelain` before the first write; if it names a file you did not change, stop.
4. Test first. No stubs. No package or tranche name in code, tests or file names. No third-party game name except PF and SF.
5. Every figure carries its command and its denominator. Mark estimates.
6. Run tests through `scripts/run_tests.sh`, with your own `CARGO_TARGET_DIR`; try `test-01` and `test-02` first, local if busy; never wait for a guest. Exit code 75 = no cargo slot, no tests ran: run it again (§2.1). **Run only the tests that read what you changed (operator, 2026-12-14; `AGENTS.md` rule 10, bullet "A batch runs the tests that read what it changed", PR #451, read it with `git show origin/docs/rule-10-affected-tests:AGENTS.md | sed -n 98,113p` until it is in `develop`).** Start with the picker (in the branch since 2026-12-15, PR #454): `python3 scripts/affected_tests.py --base origin/tranche-48` prints the test commands for your changed files and runs nothing; exit 3 means a file most tests read changed (say so in the receipt; the PR check is the full run). The picker searches by name and misses a test that reaches your code through another module, so add what you know reads it. List your changed files (`git diff --name-only origin/tranche-48...HEAD`); run the unit tests of each file's module, the test files that name it, and the `verify.sh --only <stage>` stages that read it; write the file list and the commands in the receipt. Do not run `scripts/slow_tier.py run` or the full set in a card: they run in the PR check. A book card's gate set (`acceptance-and-verification.md §3`) stands as written. The one full local run of the package is E2.2.
7. Log retro events as they happen (`scripts/retro.py`, `RETRO_ACTOR=stc48-<card>`).
8. Write your receipt (§7). Move your card (§2.6). Commit and push (§5). Then end.
9. **E6 cards only:** read `technical-design.md §8` and `technical-requirements.md §5` first. The pack is "Pack A". No publisher file, art, font or field name enters the repo. Write only the files of `decisions.md` D-20. Run audit 6 of §6.

### 2.3 Script shape
```js
export const meta = { name: 'stc-48', description: 'Ten Paizo books, cards in YouTrack',
  phases: [{title:'E0'},{title:'E1 books'},{title:'E2'},{title:'E4'},{title:'E5'}] }
// E3.1 starts at the same time as E0.2 and joins before E5.1.
// The E6 chain (E6.1..E6.5, a for loop) starts after E0.1, runs beside E1, and joins before E2.2.
const card = (id, tier, ...) => agent(prompt(id), { model: tier, label: id, phase: ... }) // model on every call
```
Phase order: E0.1, E0.2; then the E1 cards in the order of `epic-breakdown.md` (a `for` loop, never `parallel`); E2.1, E2.2; E4.1, E4.2; E5.1 to E5.6. E3.1 runs inside the E1 phase as one extra `agent()` call. The E6 cards run inside the E1 phase as one more serial chain; E2.2 is not dispatched until E6.5 is `Done`. If E6.1 is waiting on the operator when E2.1 ends, the lead stops there and says so (`decisions.md` D-11): E2.2 depends on E6. After each call the **lead reads the receipt and the card in YouTrack** (§2.7) before it dispatches the next. Models: `epic-breakdown.md` and `decisions.md` D-8. Never omit `model`.

### 2.4 Waves and the lead's reconcile (§2.7)
A wave is one card (or E3.1 beside one). After every wave the lead does the reconcile of §2.7, appends one line to `progress.md`, then dispatches the next card in the same turn. A landed wave triggers the next dispatch; the lead does not stop to report.

### 2.5 Ruling needed
The agent writes the question in a comment on its card: the context in 3 sentences, at most 3 options, its pick. It adds the tag `needs-todd`. It sets its own card back to `Open` (a card waiting on an answer is not "in progress"), writes its receipt as `blocked-escalated`, and ends. Per `decisions.md` D-11, cards that depend on it wait; cards that do not continue. When the operator answers (comment or `progress.md ## Operator replies`), the lead removes the tag, copies the answer into `progress.md`, and re-dispatches the card.

**Two tags, two meanings (operator, 2026-12-14).** `needs-todd` = the card **waits** for the operator's answer; the comment holds a question. `todd-review` = the agent **decided without the operator** (away rule); the comment starts with `Decided without the operator, may be overturned:` and says the decision, the options, and what changes if it is overturned. Work goes on. Never use `needs-todd` for a decision already made. **The decision must be the first thing the operator sees (operator, 2026-12-14: a tag with the decision lost among the comments does not work).** Whoever sets `todd-review` also puts a block at the **top of the card's description**, in plain short sentences: `> **TODD REVIEW: decided without you (<date>). Work goes on.**`, then `**Decision:**`, `**Other options:**`, `**If you overturn it:**`, and the line `**To agree:** remove the tag. **To overturn:** write a comment.` One block per card; a second decision on the same card is added to the same block. A `needs-todd` card gets the same block with the title `TODD: this card waits for your answer` and `**Question:**`, `**Options:**`, `**My pick:**`. Both tags are shared with user `todd`.

### 2.6 YouTrack protocol (every agent, every card)
Tools: the `youtrack` MCP tools (`get_issue`, `update_issue`, `add_issue_comment`, `manage_issue_tags`, `create_issue`, `link_issues`, `search_issues`). Never print the key. Card map: `youtrack.md`.

1. **Start.** `get_issue` your card. If it is `Done`, stop and tell the lead. Else `update_issue` State = `In Progress`. Comment: `Started. Worktree stc48/<card>. Base <short SHA>.`
2. **During.** Comment at each real step (data written, gate red, gate green), one or two lines. Not a diary: the repo holds the proof.
3. **Done.** Only when your receipt says `complete` and every acceptance command printed its expected output: comment with the receipt path, the commit SHA, and the three or four key figures with their commands; then State = `Done`.
4. **Partial.** Comment: what closed, what remains by sub-cause (sums to the total). State stays `In Progress`; the lead re-dispatches.
5. **Blocked.** §2.5.
6. **Found work.** Work that is not in your criterion but is real (a checker gap, a stale doc, a fault in another package's file, a book-specific oddity):
   - `create_issue`: project `CODEX`, type `Task`, parent `CODEX-1`, summary `Found in <your card>: <what>`, description with the evidence command and the output. If it is for a later package instead (new publisher, new system, new tool), type `Feature` with tag `STC-49-intake`, **no parent**, and no board.
   - Add the new `Task` to the sprint (`youtrack.md §6`) and check it is on the board.
   - `link_issues` `relates to` your card. Comment on your card with the new ID.
   - Append it to `progress.md ## DISCOVERED` with the same ID.
   - If it blocks your card, your card is `partial` (not `Done`) and says so. If it blocks the Definition of Done, it is a blocker (§8): it is attacked, never parked. If it does not block anything in the package, ask with `needs-todd` whether to do it here or move it to STC-49.
7. **Log the process.** Every time a YouTrack step works the first time, fails, needs a workaround or costs noticeable time, log one retro event: `RETRO_ACTOR=stc48-<card> python3 scripts/retro.py note --tag youtrack --summary "<step, what happened, workaround>"`. This is the raw material of the retrospective's YouTrack section (`decisions.md` D-14). The lead logs its reconcile fixes the same way.
8. **If YouTrack cannot be written** (error, 401, outage): the agent does the repo work, writes `YT-PENDING: <card> -> <state>` in its receipt, and the lead applies the state change at reconcile. A card is never marked `complete` in a receipt and left `In Progress` in YouTrack at the end of a wave (§2.7 catches it). Log an `incident` retro event.

A new intake card made mid-run (`STC-49-intake`) needs no work card until a package is built for it; it stays `Open`. An intake card made for this package after launch gets work cards from the lead the same way as the first 13 and is closed with a comment naming them.

### 2.7 The lead's reconcile (after every wave, and at resume)
1. `search_issues` `subtask of: CODEX-1` with State. Compare with the receipts in `artifacts/`:
   - a receipt `complete` and the card not `Done`: fix the card, log a `correction` (`--verified-by` the two reads);
   - a card `Done` and no receipt, or a receipt that is not `complete`: **reopen** the card, comment, log a `rework`;
   - a card `In Progress` with no live agent: set it back to `Open` and re-dispatch.
2. Every card on `subtask of: CODEX-1` is on the board (`Board {Codex STC-48}: STC-48`); add any that are not.
3. `project: CODEX tag: needs-todd #Unresolved`: list them in `progress.md`.
4. Add every new card to `youtrack.md §3` (a "Mid-run" table at the end).
5. Write the one-line wave result in `progress.md`.

## 3. Dispatch protocol: one card, one agent
No two agents write in one tree. No agent is dispatched for a card whose dependencies (`youtrack.md §3`) are not `Done`. No agent is dispatched at one diagnosis twice: a named defect has one owner card.

## 4. Environment
`technical-requirements.md §1–2`. Rust through the repo's toolchain. Never `git stash`. Never `--write` of `sheet_rule_convert`.

## 5. Git
- Base: `git fetch origin && git checkout -b stc48/<card> origin/tranche-48`, in `.worktrees/stc48-<card>`. Check the base is real: `git merge-base --is-ancestor origin/tranche-48 HEAD` exits 0.
- Commit small; message names the card (`E1.3`), no package names in code. End each commit message with the co-author line the session gives.
- Push the card branch, then land on `tranche-48` with `git fetch && git rebase origin/tranche-48 && git push origin stc48/<card>:tranche-48`; on a rejected push repeat up to 5 times; **never force-push**. Then delete the card branch and worktree when nothing is unmerged.
- The lead owns `tranche-48`. The lead commits only planning docs (`progress.md`, `youtrack.md`).

## 6. Audits (run on the card's diff against `origin/develop`, before and after)
1. Bundle-tag leaks: `git diff origin/develop... -- . ':!docs/stc' | grep -nE '^\+.*\b(sd[0-9]+_|SD[0-9]+_|Sd[0-9]+|t_[0-9a-f]{8,})\b'` prints nothing.
2. No-stub: `git diff origin/develop... -- crates src apps scripts | grep -nE '^\+.*\b(STUB|MOCK|placeholder|not yet implemented|todo|fixme|hack)\b'` prints nothing (case-insensitive variant too).
3. Name guard: `git diff origin/develop... | python3 scripts/name_term_guard.py --scan-stdin` exits 0.
4. PI: `bash scripts/verify.sh --only pi-sweep` and `--only declared-pi-audit` pass; the per-record `license` and `pi_marker` rules of the overlay hold for every new record.
5. Wired integration: the four checks of `docs/governance/no-stub-mvp-doctrine.md`, section "Per-cycle audit", output pasted.
6. **E6 cards: no foreign PDF.** `git diff --name-only --diff-filter=A origin/develop... | grep -i '\.pdf$'` lists only forms a repo script builds (the receipt names the script for each), and `git diff --name-only --diff-filter=A origin/develop... | grep -i '\.pdf$' | xargs -r ls -l | awk '$5>200000'` prints nothing. Any other line fails the card (`decisions.md` D-17).

## 7. Receipt
Path `artifacts/epic_<n>/<card>_cycle_receipt.md`. The chassis schema (Card ID = the CODEX number; Status: `complete | partial | blocked-escalated`), plus three rows for this package: **YouTrack:** the card's final state and the comment count; **Found cards:** IDs made; **Does not cover:** what the proof leaves out (AGENTS.md rule 7). A receipt without figures, commands, row-count output, and build scope with SHA is a summary, not evidence. `partial` needs its remainder to sum to its total. Needing more cycles is `partial`, never `blocked-escalated`.

## 8. Blockers and rulings
A blocker on the Definition of Done is cleared or escalated; never parked. Escalate with `needs-todd` (§2.5) **and** an entry in `progress.md ## Open blockers` (what blocks, what was tried, the ruling needed). The entry pauses what depends on that card (`decisions.md` D-11). It is a request, not a way to close.

## 9. Resume
After a stop, the lead reruns §1 and §2.7, then dispatches the first card whose dependencies are `Done` and which is not. Never replays a `Done` card.

## 10. Operator replies
`progress.md ## Operator replies` is the operator's channel for the go and for rulings. Comments on YouTrack cards count too; the lead copies each into that section with the date.

## 11. Closure (E5)
In order: E5.1 scan (stops everything if short); E5.2 retrospective (cited from `references/README.md` in the same commit); E5.3 sweep; E5.4 architecture docs, `release-notes.md`, `receipts.md`; E5.5 PR, merge by the lead when green, watch `publish-tester-release.yml` on `develop` to green; E5.6 graphify last, then `CODEX-1` to `Done`. Cross-reference audit before E5.5: `grep -rn --exclude=workflow-instruction.md --exclude=README.md 'docs/release\|programs/codex/requirements' docs/stc/stc-48-paizo-books-first-ten/` prints nothing, and `bash scripts/verify.sh --only doc-links` passes. The lead never opens or merges `develop -> test` or `test -> main`.
