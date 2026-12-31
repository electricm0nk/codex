---
title: STC-51 retrospective
artifact_type: retrospective
bundle_id: STC-51
date: 2026-12-30
status: written at E8.2 (CODEX-470) before the pull request
---

# STC-51 retrospective

Window: 2026-12-27 to the closure card, 2026-12-30. `retro.py` takes dates, so the window is whole days. The log also
holds other sessions' events on those days. Every figure carries its command. The log keeps growing while closure runs:
a re-run later than 2026-12-30 gives higher totals.

## 1. Raw tally

Command: `python3 scripts/retro.py summary --since 2026-12-27` (and `--json` for the same figures as fields).

| Figure | Value | Where it is in the output |
|---|---|---|
| Events, all actors | 141 (agent 138, derived 3) | `events.total`, `events.by_origin` |
| By type | correction 50, incident 44, note 22, rework 17, deferral 5, verification 3 | `events.by_type` |
| Incidents, minutes lost | 44 incidents, 364 minutes | `incidents.total`, `incidents.time_lost_minutes` |
| Recurring incident keys (count of 2 or more) | `lease-guest-dropped` 3, `ui-smoke-cold-build-launch-timeout` 3, `lease-connection-closed` 3, `test-broker-connection-closed` 3, `lease-machine-dropped` 2, `lease-connection-dropped` 2, `lease-from-wrong-cwd` 2, `lease-no-machine` 2 | `incidents.recurring` |
| Open deferrals | 5 of 5, resolved 0 | `deferrals.open`, `deferrals.resolved` |
| Corrections where the wrong party was `stc51-author` | 20 of 50 | `corrections.who_was_wrong` |
| Corrections that had already propagated when caught | 5 of 50 | the "had already propagated" line of the summary |

## 2. What recurred (AGENTS.md rule 8: a key that fires more than a handful of times is a missing mechanism)

- **The test broker's lease dropped mid-run.** Seven recurring keys start with `lease` or `test-broker`: a leased run lost
  its machine or its connection (`lease-guest-dropped`, `lease-connection-closed`, `test-broker-connection-closed`,
  `lease-machine-dropped`, `lease-connection-dropped`, `lease-no-machine`) or was started from the wrong folder
  (`lease-from-wrong-cwd`); 17 incidents in all. Count: `python3 scripts/retro.py summary --since 2026-12-27
  --json | python3 -c "import json,sys;d=json.load(sys.stdin);print(sum(r['count'] for r in d['incidents']['recurring'] if r['recurrence_key'].startswith(('lease','test-broker'))))"`.
  The package kept CODEX-473 open for it (no card, D-31). Every one ended with the same fallback, run the command at once
  through `scripts/run_tests.sh` on the host (the rule of the dispatch prefix, step 7), so no result was lost; the cost is
  the minutes of the leased attempt. The mechanism that is missing is in the broker, not in a card.
- **A cold desktop build ran past the screen run's 900 s launch budget** (`ui-smoke-cold-build-launch-timeout`,
  `cold-build-launch-timeout`, `screen-test-launch-timeout`, `lease-cold-build-timeout`): the first launch after a fresh
  build folder timed out, no row ran, and the run was repeated. A budget that a cold build cannot meet is a missing
  mechanism: the harness should build before it starts the clock.
- **Two screen-run agent names shared one display** (`run-desktop-display-hash-collision`, CODEX-521): the second run
  drove the first agent's app. Filed as a found card; not fixed in this package.
- **A branch rebased, then force-pushed** (`card-branch-force-push`, `force-push-card-branch-after-rebase`,
  `wip-commit-landed-force-push`, `squash-onto-moved-remote`, `soft-reset-onto-moved-base`): five keys, one habit. The
  rule of step 20 of the dispatch prefix (a merge, never a rebase, D-69) was written in response; the log holds no such
  event dated 2026-12-30 (`python3 scripts/retro.py query --since 2026-12-30 --limit 3000 | grep -ci 'force'` prints 0).

## 3. What was wrong most often: our own plan text

20 of the 50 corrections are `stc51-author` (the planning pass), and several more name a card's text or an
epic-breakdown row as the wrong party (`python3 scripts/retro.py summary --since 2026-12-27`, "who was wrong"). The shape repeated: a card stated a cause or a
command as fact, and the card's own proof found otherwise (E9.5, E9.7, E9.4, E7.7, E7.8, E2.3). The plan kept each
unproven cause as a guess whose card proves it first; that is why most of those corrections were caught at the card and
only 5 of 50 had propagated.

The costliest one: the receipt of E2.3 said the create form asks for a weapon feat's weapon under Feats; it did not
(`manageItems.ts` marked every weapon feat as not qualified), and it was found only by E8.1's screen run (CODEX-520).
A unit test does not stand for the built screen. This is why a screen criterion is proven on the screen (workflow
instruction §6).

## 4. Rework and deferrals

- 17 rework events (`rework` in the summary). The largest group is a card that closed `complete` while its own "Does not
  cover" held part of the criterion, or measured one thing and fixed another (E7.2, E7.9, E9.26).
- 5 open deferrals, four of them a file or a cause another open card owned (`character_hub.rs`, `skillsModel.test.ts`, the converter), one a
  Starfinder converter shortcut (revisit: CODEX-507): the claim rule (prefix step 5a, D-40) was added in answer. None is
  resolved in the log (`deferrals.resolved` 0); the work of each was placed on a card by the lead (`decisions.md`).

## 5. How the YouTrack steps worked

- **Reads and writes by the MCP tools worked** for the card's own state: `get_issue`, `update_issue` (State),
  `add_issue_comment`, `create_issue`, `link_issues`, `search_issues`.
- **The board is REST only.** Adding a found card to the board `Codex STC-51` needs the REST token; the MCP tools have no
  board call and a card agent has no Vault login. Three agents logged it (`stc51-e0-3`, `stc51-e7-4`, `stc51-e9-26`):
  `python3 scripts/retro.py query --since 2026-12-27 --limit 3000 | grep -i youtrack`. The lead adds the card at
  reconcile (workflow instruction §2.4 step 3). It works, at the cost of a lag between filing and the board.
- **A transient refusal:** `add_issue_comment` and `update_issue` returned "read-only transaction" errors four times over
  about five minutes (E9.17) and passed after a wait of three minutes. The step of the prefix "a failing YouTrack step is
  a note with `--tag youtrack`" caught it.
- **Depend links:** on a `Depend` link `INWARD` is "depends on"; reading back on `OUTWARD` shows a false mismatch
  (`youtrack.md` §5, HANDOFF "Traps").
- **A card set back to `Open` with no new ruling was dispatched again** (`redispatch-on-unanswered-ruling`, E1.3 attempt
  3): no code could change. The tag `needs-todd` is what stops a redispatch; a write-scope wait with no tag did not.
  Rule for the next package: a card stopped on a scope wait carries the tag, as for a ruling.

## 6. What the package changed in the way of work

- One writer per tree, one `CARGO_TARGET_DIR` per card: no logged event names two writers in one tree in this window
  (`python3 scripts/retro.py query --since 2026-12-27 --limit 3000 | grep -ci 'shared tree\|two writers'` prints 0; a name search, so an event worded otherwise is not counted).
- The claim rule (prefix 5a) and the file-level Owns lines of `epic-breakdown.md` §2 resolved most scope waits without the
  operator; the five open deferrals are the ones they could not.

## 7. Does not cover

The log holds what agents wrote. A defect that nobody logged is not here. The window includes events of other sessions
on the same days. The minutes lost are the agents' own estimates.
