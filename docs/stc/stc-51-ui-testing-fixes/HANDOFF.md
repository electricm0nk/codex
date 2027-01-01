---
title: STC-51 handoff
artifact_type: handoff
read_first: true
bundle_id: STC-51
date: 2026-12-27
---

# STC-51 handoff — read this before anything else

> ## OPERATING METHOD
>
> The lead in this session runs the package (D-11). It dispatches every card through a `Workflow` run: one agent per
> card, in its own worktree, with the model of `epic-breakdown.md` §1 set on every call, at most 3 at once. The lead
> never edits shipping code; it writes only this folder's planning docs. The card agent moves its own YouTrack card.
> The procedure is `workflow-instruction.md`.

Owner: the operator (user `todd` in YouTrack).
Status: **CLOSED, 2026-12-31.** Pull request #471 (`tranche-51 -> develop`) is merged at `338a7284eaa`. The build after the merge is green (run 52889614798) and made `alpha-v0.51.209-338a7284`. The record is in `progress.md`, "Closure". The line below is the state before the merge.

Status: **final state at closure, 2026-12-30 (E8.2).** Every work card and E8.1 and E8.2 are complete (`progress.md`, "Status matrix"). What is left is E8.3, the lead's: the board, the sweep of branches and worktrees, the pull request `tranche-51 -> develop`, the build watch, and the alpha that holds each fix. Read `release-notes.md` for what the package changed and what it leaves open, and `docs/retro/stc-51-ui-testing-fixes-retrospective.md` for how it went. The text below is the handoff as written at package build (2026-12-27); its State table is a record of that day, not of now.

## Purpose

Fix what the operator found in UI testing: 16 intake items (`awk '/^\| [0-9]+ \|/' docs/stc/stc-51-intake.md | wc -l`),
2 rulings and 4 answers, plus six waiting cards the operator let in. 9 epics, 29 work cards and 3 closure cards
(`python3 -c "import json;d=json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'));print(len(d['epics']), d['card_count'])"`).

## Start here

1. Work in `.worktrees/tranche-51`, branch `tranche-51` (pushed).
2. Load `stc-bundle-authoring`, then `stc-codex-overlay`.
3. Read `README.md`, then `decisions.md`, `epic-breakdown.md` §1 and §2, `workflow-instruction.md`, `youtrack.md`.
4. The go and the answers are in (D-16, D-17); no card carries tag `needs-todd`. Read the lead rulings D-18 (test lanes:
   the test broker first, `~/.local/bin/stc50-lease`, exit 75 then the door here), D-19 (E2.3's scope), D-20 (files by
   landing order) and D-21 (run 1 is E0 to E7; E8 in a later run).
5. Run the preflight (`workflow-instruction.md` §1) again at every resume. Then dispatch the cards that wait for nothing:
   E0.1, E0.4, E2.2, E3.3, E4.1, E5.1, E6.1, E6.3 (three at a time, §2.1), and the next ready card after each lands.

## State (checked against the live source on 2026-12-27)

| What | Where it stands | Checked by |
|---|---|---|
| Branch | `tranche-51` on origin, `origin/develop` (`95a0a22eb43`) inside it | `git fetch origin && git merge-base --is-ancestor origin/develop origin/tranche-51; echo $?` gives 0 |
| Board | Epic CODEX-439, 32 cards (29 work, 3 closure) CODEX-440 to CODEX-471, all `Open`, on `Codex STC-51` (33 cards), swimlanes off | `youtrack.md` §4; `python3 -c "import json;print(json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'))['card_count'])"` |
| Waiting cards | CODEX-424, CODEX-143, CODEX-135, CODEX-150, CODEX-411, CODEX-412 `Done`, linked to their work cards | `youtrack.md` §3 |
| Rulings | Q-1 to Q-7 answered 2026-12-27 (D-16), the answer commented on CODEX-440, 442, 449, 451, 457, 458; no card carries `needs-todd`; Q-8 closed (E8.2 moves the version, D-9) | YouTrack `tag: needs-todd subtask of: CODEX-439 #Unresolved` returns nothing |
| Environments | cargo runs that read no operator sample: the test broker first, through `~/.local/bin/stc50-lease` (D-18); exit 75 or any other run: this host through the door, whose guest list is empty and which cannot lease | `ls -la ~/.local/bin/stc50-lease ~/.config/codex/test-broker.token` lists both; `grep -n '^RUN_TESTS_GUESTS' ~/.config/codex/test-guests.env` gives `RUN_TESTS_GUESTS=""` |
| Operator samples | 2 `.pcg` files, outside the repo | `ls $HOME/workspace/outbox/codex/samples/*.pcg \| awk 'END{print NR}'` gives 2 |
| Newest alpha | `alpha v0.50.207`, 2026-12-27 | `gh release list --limit 1` |
| Open PRs | none for `tranche-51` | `gh pr list --head tranche-51 --state all` prints nothing |
| Card worktrees and branches | none yet | `git worktree list`; `git ls-remote --heads origin 'stc51/*'` gives nothing |
| Work in other sessions | none on `tranche-51`. The intake tree `.worktrees/stc51-intake` (branch `docs/stc51-intake`) is clean and its head is on `origin/tranche-51`. A board `Codex STC-52` (agile `218-19`, 17 cards) exists for another package; it is not this one | `git -C "$(git rev-parse --git-common-dir)/.."/.worktrees/stc51-intake status --porcelain`; `git branch -r --contains <its head>` |

## Operator rules

- The operator's words are quoted as they stand in `decisions.md`; the lead's readings are marked as the lead's.
- The operator samples and their content never enter the repo; in repo text they are "the first sample
  (Skald 8 / Shifter 1)" and "the second sample (Swashbuckler 10 / Gunslinger 1)" (D-13).
- No package number or card id in code or test names (D-12).
- The lead merges `tranche-51 -> develop` with `scripts/merge_pr.sh`; never `develop -> test` or `test -> main`
  (D-10).
- No graph refresh (D-8). No local full suite, slow tier or release check (AGENTS.md rule 10).

## Traps we already fell into

- The import check passed while the second sample's list held 20 rows marked `fixable`
  (`awk -F'\t' '$5=="fixable"' $HOME/workspace/outbox/codex/samples/parity/explained_desktop.tsv | awk 'END{print NR}'`,
  intake item 9 note): such a row passed the check. E0.1 makes it fail.
- The totals check read only one operator sample: the one with a PCGen export. E0.1 and E0.3 read both.
- On a YouTrack `Depend` link, `INWARD` is "depends on"; a read-back on `OUTWARD` shows a false mismatch
  (`youtrack.md` §5).
- A pack id sent to the core delete returns `ok:true` and keeps the file (E3.1 notes): a pack row never reaches a
  core command.

## Open questions

None open. Q-1 to Q-7 (`risks-and-open-questions.md` §3) were answered on 2026-12-27 (D-16) and Q-8 is closed. Before
the answers, 17 of the 32 cards waited on one of the six tagged cards (15 of them on E0.1); the walk that counts them:
`python3 -c "import json;d=json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'));c={x['id']:x for e in d['epics'] for x in e['cards']};B={'E0.1','E0.3','E2.2','E3.1','E5.3','E5.4'};A=lambda i,s:[A(x,s.add(x) or s) for x in c[i]['depends_on'] if x not in s] and s or s;print(sorted(i for i in c if A(i,set())&B))"`.
