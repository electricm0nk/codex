---
canonical: true
bundle_id: STC-46
slug: rule-packs
canonical_branch: tranche-46
target_version: 0.46.0
date: 2026-12-05
status: closed 2026-12-10 (PR #440 merged as 9eb6b6cbec; launched 2026-12-06)
---

# STC-46 Progress

## Summary

| Epic | Cards | Complete | Status |
|---|---|---|---|
| C package and chores | 2 | 2 | complete |
| E0 instruments | 12 | 12 | complete (E0.7 discovered by E4.MC; E0.8, E0.9 by E3.MC; E0.10 by E2.11) |
| E1 the pack rules | 8 | 8 | complete |
| E2 the checker | 12 | 12 | complete (E2.8 discovered by E3.1, E2.9 by E4.1; E2.10 by E3.MC; E2.11 by the lead's return check) |
| E3 the formula-sheet engine | 8 | 8 | complete (E3.6 discovered by E3.MC; E3.7 by the lead's return check) |
| E4 Pack A meets the rules | 5 | 5 | complete (E4.4 discovered by E4.MC, complete in run `rC2`; Pack A `v0.2.1`) |
| E5 the app gets packs | 12 | 12 | complete (E5.7, E5.8, E5.9, E5.10 discovered by E5.MC; E5.11 by E5.7) |
| E6 a character from a pack | 9 | 9 | complete (E6.MC complete 2026-12-09; E6.6 discovered by E6.3; E6.7 and E6.8 discovered by E6.MC, complete 2026-12-09 in run `rC6`) |
| E7 closure | 5 | 5 | complete (PR #440 merged 2026-12-10 as `9eb6b6cbec`; publish run 180 green; build `0.46.180`) |

Re-derive: `awk -F'|' '$2 ~ /^ (C|E)[0-9]/ {gsub(/ /,"",$2); split($2,a,"."); g=(a[1] ~ /^C/)?"C":a[1]; n[g]++; if ($5 ~ /^ complete *$/) c[g]++} END {for (e in n) print e, n[e], c[e]+0}' kanban.md | sort`.

## Run handle

(The lead writes the Workflow run id and `artifacts/cycle_0/workflow.js` here the moment each run starts. A run
with parallel lanes is never resumed; a new run starts with `START=<card>`.)

| Run | Started | Script | Cards | Workflow run id |
|---|---|---|---|---|
| 0 (`runTag: r0`) | 2026-12-06 (the launch date) | `artifacts/cycle_0/workflow.js` at `f4d0a9a817` | C1, E0.1, E2.1, E0.4, E0.3, E0.MC; E0.2 beside it | `wf_9570959d-bfd` |
| A (`runTag: rA`) | 2026-12-06, after the Run 0 PR #439 merged as `354fa5e310` | `artifacts/cycle_0/workflow.js` at this commit | E0.5, E0.P, E1.1 to E1.7, E1.MC, E2.2 to E2.6, E2.MC | `wf_da655485-642` |
| A, second run (`runTag: rA2`) | 2026-12-06, after `wf_da655485-642` returned (14 complete; E1.MC blocked-escalated) | `artifacts/cycle_0/workflow.js` at this commit | E0.6, E2.7 (the two cards E1.MC found) | `wf_5bd7cc8f-c60` |
| A, third run (`runTag: rA3`) | 2026-12-06, after the operator's second ruling | `artifacts/cycle_0/workflow.js` at this commit | E2.MC | `wf_2483adb3-304` |
| B (`runTag: rB`) | 2026-12-07, a new session, `START=E3.1`; Q-1 and Q-2 answered | `artifacts/cycle_0/workflow.js` at `9e58865fe6` | E3.1 to E3.5, E3.MC (lane `engine`); E4.1 to E4.3, E4.MC (lane `packa`); E5.1 to E5.6, E5.MC (lane `import`) | `wf_46ded78e-a0a` |
| B, second run (`runTag: rB2`) | 2026-12-07, beside `rB` (E5.MC still running there) | `artifacts/cycle_0/workflow.js` at `fccdfb31fd` | E2.8 (found by E3.1), E2.9 (found by E4.1); lane `checker` | `wf_7f9e21b9-5f2` |
| B, third run (`runTag: rB3`) | 2026-12-07, after the operator's ruling (a) on E4.1; `START=E4.1` | `artifacts/cycle_0/workflow.js` at `85c33efde2` | E4.1 to E4.3, E4.MC (lane `packa`); E3.5, E3.MC (lane `engine`, after E4.1) | `wf_826a4587-a43` |
| B, fourth run (`runTag: rB4`) | 2026-12-07, after `rB2` returned (E2.8 complete at `ee939b858a`, checked by the lead; E2.9 declined 3 times: each agent took a chat message as its task and did no work) | `artifacts/cycle_0/workflow.js` at `85c33efde2` | E2.9, with a note that the dispatch is the task | `wf_3de979cb-6ce` |
| C (`runTag: rC`) | 2026-12-07, a new session, `START=E6.1`; the 1.5 rule reply recorded (`## Operator replies`) | `artifacts/cycle_0/workflow.js` at `e9b9cb7746` | E6.1 to E6.5, E6.MC (lane `character`); E5.7 to E5.10 (lane `import`); E0.7 to E0.9 (lane `main`); E2.10 (lane `checker`); E3.6 (lane `engine`); E4.4 (lane `packa`) | `wf_c797e04e-618` |
| C, second run (`runTag: rC2`) | 2026-12-07, after the operator's ruling (a) on E4.4; beside `rC`, which does not dispatch E4.4 again | `artifacts/cycle_0/workflow.js` at `5e0914c84d` | E4.4 (lane `packa`) | `wf_c2377e2c-e2c` |
| C, third run (`runTag: rC3`) | 2026-12-09, after the pause; the operator: "Continue the run"; the six REDs run again, each exit 1 | `artifacts/cycle_0/workflow.js` at `ff930fb9aa` | E5.10, E5.11 (lane `import`); E6.2, E6.6, E6.5, E6.MC (lane `character`) | `wf_ee40a3e4-ada` |
| C, fourth run (`runTag: rC4`) | 2026-12-09, beside `rC3` (no shared card, no shared lane) | `artifacts/cycle_0/workflow.js` at `da223f9c89` | E2.11 (lane `checker`), E3.7 (lane `engine`): the two cards of the lead's return check | `wf_a30d8c57-96d` |
| C, fifth run (`runTag: rC5`) | 2026-12-09, after `rC4` returned (E2.11, E3.7 `complete`, checked by the lead); beside `rC3` | `artifacts/cycle_0/workflow.js` at `2771dc46e2` | E0.10 (lane `main`; found by E2.11) | `wf_0f0e7aa7-c84` |
| C, sixth run (`runTag: rC6`) | 2026-12-09, after `rC3` and `rC5` returned (E0.10, E5.10, E5.11, E6.2, E6.6, E6.5, E6.MC `complete`; return check `OK` on each card's own commits, by the lead) | `artifacts/cycle_0/workflow.js` at `2ac48f50ac` | E6.7, E6.8 (lane `character`; found by E6.MC) | `wf_e589aec7-014` |
| D (`runTag: rD`) | 2026-12-09, a new session, `START=E7.1`; the five REDs each exit 1 (`## Dispatch log`); one lane, `main`, serial; each card carries a lead's note (E7.1: the 4 standing return-check refusals, the incident key `frontend-test-unsettled-top-level-await`, the full verify on a guest first) | `artifacts/cycle_0/workflow.js` at `9bc2dca94d` | E7.1 to E7.5 (lane `main`) | `wf_b7e33d55-be7` |

**Run D, lead ruling 1 (2026-12-09; for E7.1, on E5.6's return check). The E7.1 agent, and any agent that takes E7.1 after it, reads this as part of its dispatch note.** The agent asked: E5.6's last refusal is one test file whose path holds a guarded word; `files_you_own.py` lists it only as a redaction line, and `receipt_return_check.py` compares plain paths. Its options: (a) the check reads the redaction line's hash; (b) leave 1 refusal and return `partial`; (c) accept 3 `OK` of 4. **Ruling: (a).** The words "never the checker" in the E7.1 note are the lead's; they are lifted for this one change. (c) is refused. Conditions, all binding: (1) test first in `scripts/tests/test_receipt_return_check.py`; quote the failing line. (2) The match is exact: the full 12-character sha256 prefix of the plain path equals the hash on a redaction line of the card's own `files_you_own.txt`; no other list, no shorter prefix, no pattern. (3) Three tests: a file on a redaction line is owned; a file on no line is still refused; a redaction line with a different hash does not own the file. (4) Regression proof in the receipt, with commands: the check still prints `OK` on the 11 cards of `artifacts/epic_0/run-plan.md §10.1`, and E0.10's RED case still behaves as E0.10's receipt says. (5) The two script files are on E7.1's `files_you_own.txt` before the write, or are named as a fence exit with its incident. (6) "Does not cover" says: the change trusts the listing script's redaction line. (7) The guarded path or word is never written; counts only. If a condition cannot hold: (b).

**Run D, lead ruling 2 (2026-12-09; for E7.1, on E0.8's open gap: a cargo start inside a verify run is not counted). The E7.1 agent, and any agent that takes E7.1 after it, reads this as part of its dispatch note.** The agent reported 4 cargo processes at 14:06 (3 STC-47 lanes and its release check; incident key `cargo-limit`), stopped its release check, and gave options: (a) fix it in E7.1, test first; (b) a found card E0.11 and `partial`; (c) rule it outside the Definition of Done. **Ruling: (a).** (c) is refused: the 3-cargo limit is a rule of this box, and a key that fired this often gets its mechanism (`AGENTS.md` rule 8). Conditions, all binding: (1) Write scope: `scripts/verify.sh`, `scripts/cargo_shards.py`, `scripts/tests/test_cargo_slot_gate.py`, the test inventory. They go on E7.1's `files_you_own.txt` before the write. If the fix needs a file outside that list, stop and do (b). (2) `scripts/verify.sh` is a `gate` file: take the lock folder first (`mkdir /home/ubuntu/cargo-target/stc46-locks/gate.lock`, holder file `E7.1 rD`), and remove it before you return. (3) Test first; quote the failing line. Tests: a cargo stage that starts when 3 cargo processes run waits, and after the limit ends with exit 75 and starts no cargo; the shard tool's own parallel starts are each counted, so one run can never put the box over 3; a run on a guest and a run in CI are not held by this box's count; `CARGO_SLOT_HELD=1` no longer lets a later stage start uncounted. (4) A stage that ends with exit 75 is reported by name as a slot wait that ran out, never as a test failure. (5) Receipt: the count of uncounted cargo start sites before and after, with the awk command; E0.8's "Does not cover" then names E7.1 as the card that closed the gap. (6) After the change: the full verify from the start, on a guest first; then `bash scripts/verify.sh --release` from the start. A stage red with exit 75 behind STC-47 is run again once the slots are free; it is not a scan failure and not a pass: the stage must end green. (7) Count `pgrep -c -x cargo` before every local cargo command, as before. Never wait for STC-47; never write in its trees. **Also noted:** the Pack A branch `pack-rules-1` is not merged; it stays; the receipt gives the count and the command.

**Run D, lead ruling 3 (2026-12-09; for E7.1, on the same gap outside a verify run). The E7.1 agent, and any agent that takes E7.1 after it, reads this as part of its dispatch note.** The agent asked to widen ruling 2's write scope by `scripts/compile-cache.sh` and `scripts/run_tests.sh`: a door run that chains cargo commands is counted once, and `CARGO_SLOT_HELD=1` lets the later ones start uncounted. **Ruling: (a), widen.** It is the same gap of E0.8. The design told for ruling 2 (a `cargo` stand-in first on PATH for a verify run, written in the run's log folder; exit 75 named "cargo slot wait ran out"; the shard tool stops at the first exit 75 and leaves the rest not-run) is accepted. Conditions, all binding, on top of ruling 2's: (1) The two files go on E7.1's `files_you_own.txt` before the write; ruling 2's `gate` lock covers them. (2) Two starts at the same moment must not both take the one free slot: the count and the start are one step under a lock (the stand-in and the function use the same one). Prove it with a test: 2 starts at the same time with 2 cargo processes running, and at most 1 starts. If you cannot make that hold, say so in "Does not cover" with the measured window; do not call the gap closed. (3) A door run that itself holds the box's count must not wait on itself, and a verify run under the door must not count its own stand-in twice: one test each. (4) A run on a guest and a run in CI are not held by this box's count (ruling 2, condition 3, still binds; the stand-in and the function both). (5) Every place that reads or sets `CARGO_SLOT_HELD` is found with `python3 scripts/files_you_own.py CARGO_SLOT_HELD` and a count by awk, before and after; the receipt gives both. Report each doc line that still describes the old behaviour (this package's `workflow-instruction.md §2.1` is one; it is the lead's to fix after the card lands; do not edit another package's docs). (6) If the change needs a file outside the list of rulings 2 and 3: stop and return `partial` with a found card, as ruling 2's condition (1) says.

**Run A closed 2026-12-06** (E2.MC `complete`, `d3016afe29`; checked by the lead from `git log origin/tranche-46`, the receipt and the board). Report, the 1.5 rule and the 7-day rule: `artifacts/epic_0/run-plan.md §8` (no stop). Resume receipt: `artifacts/epic_2/runA_resume_receipt.md`. Next: Run B, a new session, a new run, `START=E3.1`; lane `packa` waits for Q-1 and Q-2 (Q-1 given 2026-12-07: lane `packa` starts with E4.1).

**Run B closed 2026-12-07** (E3.MC, E4.MC, E5.MC `complete`; 19 of 19; checked by the lead from `git log origin/tranche-46`, the receipts, the board and the lane trees). Report, the 1.5 rule and the 7-day rule: `artifacts/epic_0/run-plan.md §9`. **The 1.5 rule fires (Run C: 6 → 16 cards): dispatch is stopped until the operator replies** (`## Operator questions`). Resume receipt: `artifacts/epic_3/runB_resume_receipt.md`. Next: Run C, a new session, a new run, `START=E6.1`.

**Run C PAUSED 2026-12-07 at 20:45 by the operator** ("pause this run. WE are about out of fable credits. we will resume on Wednesday morning"). See `## Pause`.

## Pause

**RESUMED 2026-12-09 by the operator ("Continue the run"): run `rC3`, `wf_ee40a3e4-ada`, in the same lead session.** Was: Run C is paused, not closed. Resume: Wednesday 2026-12-09, a new session, a new Workflow run (`runTag: rC3`), `START=E5.10`.

- **Stopped:** the lead stopped run `rC` (`wf_c797e04e-618`) with the task stop. It is never resumed. Run `rC2`
  (`wf_c2377e2c-e2c`) had returned: E4.4 `complete`.
- **Board:** 12 of 18 Run C cards `complete`; open: E5.10, E5.11, E6.2, E6.5, E6.6, E6.MC
  (`awk -F'|' '$10 ~ /^ C *$/ {n++; if ($5 ~ /^ complete *$/) c++; else o=o $2} END{print c" of "n"; open:"o}' docs/stc/stc-46-rule-packs/kanban.md`).
  Run C went from 16 to 18 cards (E5.11 found by E5.7, E6.6 by E6.3): 1.13, under 1.5. `origin/tranche-46` at `ff930fb9aa` plus this commit.
- **E5.10 was stopped in the middle of its turn.** Lane tree `.worktrees/stc46-import` holds its work: 1 local commit
  that is not pushed (`57ac2a3646`, the driver's launch wait) and 1 folder that is not tracked
  (`docs/stc/stc-46-rule-packs/artifacts/epic_5/e5.10/`, 12 files: RED and GREEN logs, 3 smoke runs, `verify_quick.log`).
  No receipt, no board row. The lead did not write in that tree. The next E5.10 agent keeps that work, checks it,
  runs what is not finished (the quick verify was running through the door on a guest when the stop came), writes
  the receipt and pushes. The 5 other lane trees: 0 dirty lines, 0 commits not pushed
  (`git -C .worktrees/stc46-<lane> status --porcelain | awk 'END{print NR}'`; `git -C .worktrees/stc46-<lane> rev-list --count origin/tranche-46..HEAD`).
- **Order at resume** (the board holds it): lane `import`: E5.10, then E5.11. Lane `character`: E6.2 (after E5.10),
  E6.6, E6.5 (pulls Pack A `v0.2.1`; holds `gate`), E6.MC (after every other Run C card). The `only` list:
  E5.10, E5.11, E6.2, E6.6, E6.5, E6.MC. The REDs of all six are in `reds.json`; re-run them before the dispatch.
- **Owed by the lead:** the return check (`workflow-instruction.md §2.2`; `python3 scripts/receipt_return_check.py`)
  on 11 of the 12 complete cards; only E4.4 was checked. Then, at the Run C close: the Run C report, the Run D
  estimate, the two rules, the resume receipt, the memory note.
- **Left on the box:** the lock folder `$HOME/cargo-target/stc46-locks` is empty; build folders kept:
  `stc46-character`, `stc46-import`, `stc46-main` (`ls $HOME/cargo-target | awk '/stc46/'`); 0 cargo processes at the stop.
- **On Wednesday STC-47 starts again too:** it shares the 3 cargo slots and both guests.
- **Does not cover:** the lead ran no test; the 12 `complete` rows are the cards' own claims except E4.4. The 1.5 rule
  reply for Run C is still the lead's reading of the launch prompt (`## Operator replies`).

## Run C closed (the lead, 2026-12-09)

Run C is `complete`: 23 of 23 cards
(`awk -F'|' '$10 ~ /^ C *$/ {n++; if ($5 ~ /^ complete *$/) c++} END{print c" of "n}' docs/stc/stc-46-rule-packs/kanban.md`).
The report and the Run D estimate: `artifacts/epic_0/run-plan.md §10`. The resume receipt:
`artifacts/epic_6/runC_resume_receipt.md`. The 1.5 rule and the 7-day rule do not fire. Next: Run D in a new
session, `START=E7.1` (E7.1 – E7.5, lane `main`). No run is live.

## Run D closed, the package closed (the lead, 2026-12-10)

Run D is `complete`: 5 of 5 cards, run `rD` (`wf_b7e33d55-be7`), one attempt each. The board is 73 of 73
(`awk -F'|' '$2 ~ /^ (C|E)[0-9]/ {n++; if ($5 ~ /^ complete *$/) c++} END{print c" of "n}' docs/stc/stc-46-rule-packs/kanban.md`).

- **Checked by the lead, not taken from a card's message:** PR #440 `MERGED` as `9eb6b6cbec`, 9 of 9 checks green
  (`gh pr view 440 --json state,mergeCommit,statusCheckRollup`); publish run 180 on that commit, 6 of 6 jobs
  `success` on linux, windows and macos (`gh run view 48464863651 --json jobs`); the 8 card commits are ancestors of
  `origin/develop` (`git merge-base --is-ancestor <sha> origin/develop`); `python3 scripts/receipt_return_check.py`
  prints `OK` on the own commits of E7.1 to E7.5 (5 of 5) and on the 4 old refusals E0.8, E0.9, E2.10, E5.6 (4 of 4);
  each receipt has the rows `closure check`, `RED`, `Does not cover`; each card's `files_you_own.txt` is in its first
  own commit or before it; the name guard on `dab6614489..ed4377d227` exits 0.
- **Lead rulings in the run:** 3, all for E7.1 (`## Run handle`): the return check reads a redaction line; every
  cargo start is counted (2 rulings). The operator was told of each and did not object.
- **This commit** closes E7.5's row and receipt (the card committed them before the PR, as §11 step 7 says, and the
  merge removed the remote branch), corrects 3 gate texts and 2 doc lines, and reaches `develop` by a second,
  docs-only PR.
- **Gate text corrected (`acceptance-and-verification.md`):** G-1 named 2 smoke rows that do not exist by those ids:
  the file add is the row `settings-tab-packs-add-example-pack-from-file`; the GitHub add is card E5.8's run on the
  real screen and the CI job "Pack key and pull tests" (a smoke row cannot type a key; E5.8's receipt). G-7 named
  `v0.2.0`; the release is `v0.2.1` (E4.4). G-K's third range is empty since Run 0 merged.
- **Open, for the operator (not a card of this package):** (1) the graph of E7.4 was re-clustered only: 58767 nodes
  before and after, 0 nodes for this package's code; a true refresh is a paid semantic run or `graphify update`,
  which the standing rule forbids. (2) The Pack A branch `pack-rules-1` is 2 commits ahead of that repo's default
  branch; it was not removed. (3) STC-47 and older packages' docs still describe `CARGO_SLOT_HELD`.
- **Open item (1) closed, 2026-12-10 (operator: "Do the graph run now"):** the lead rebuilt the graph over the tree of
  `develop` at `0edbb211cc`. 58767 -> 62801 nodes; nodes whose `source_file` holds `codex-pack` or `rule-packs`: 0 -> 708
  (both: a `python3` count over `nodes` of `graphify-out/graph.json` in the main checkout). 857 new or changed documents
  were read by 42 sonnet agents (Workflow run `wf_8a7d6221-51f`, 3,262,487 tokens: the run's `subagent_tokens`); 4,799
  documents came from the cache (`graphify.cache.check_semantic_cache` over 5,656 documents: 857 uncached); the code scan
  read 4,110 code files. `data/` and images are not in the graph, as on 2026-12-03. No `--force` and no
  `graphify update` ran. The old set is in `graphify-out/2026-12-10-pre-refresh/`. The graph folder is ignored by git,
  so nothing of it is in this commit. Does not cover: the 4,799 cached documents were extracted under an older
  extraction prompt; the group names are automatic and were not read.
- **Does not cover:** the lead ran no test and started no installer; test counts are the cards' own. E7.3's claims
  critic ran inside the same agent, not as a second agent. The full verify and the release check ran before the
  last 23 docs-only files changed. macOS and Windows: the publish built them; nothing clicked a pack screen there.

## Dispatch log

(One row per dispatched card: card, time, the RED command, its exit code and failing line.)

| Card | When run | RED command | Exit | Line |
|---|---|---|---|---|
| C1 | 2026-12-06 C0 | `test "$(node -p "require('./apps/desktop/package.json').version")" = 0.46.0` | 1 | (no output: the thing the check looks for is absent) |
| E0.1 | 2026-12-06 C0 | `test -f scripts/name_term_guard.py && grep -q 'name-terms' scripts/verify.sh` | 1 | (no output: the thing the check looks for is absent) |
| E2.1 | 2026-12-06 C0 | `test -f crates/codex-pack/Cargo.toml` | 1 | (no output: the thing the check looks for is absent) |
| E0.4 | 2026-12-06 C0 | `grep -q 'packs-full' scripts/verify.sh && grep -q 'packs-full' .github/workflows/pr-tests.yml` | 1 | (no output: the thing the check looks for is absent) |
| E0.3 | 2026-12-06 C0 | `test -s docs/stc/stc-46-rule-packs/artifacts/epic_0/baseline.md` | 1 | (no output: the thing the check looks for is absent) |
| E0.MC | 2026-12-06 C0 | `test -s docs/stc/stc-46-rule-packs/artifacts/epic_0/E0.MC_cycle_receipt.md` | 1 | (no output: the thing the check looks for is absent) |
| E0.2 | 2026-12-06 C0 | `test -f scripts/pack_shape_census.py && test -s docs/stc/stc-46-rule-packs/artifacts/epic_0/pack_a_shape.tsv` | 1 | (no output: the thing the check looks for is absent) |
| E0.P | 2026-12-06 C0 | `test -s docs/stc/stc-46-rule-packs/artifacts/epic_0/run-plan.md` | 1 | (no output: the thing the check looks for is absent) |
| E1.1 | 2026-12-06 C0 | `test -f docs/packs/schema/manifest.schema.json && test -f docs/packs/schema/record.schema.json` | 1 | (no output: the thing the check looks for is absent) |
| E1.2 | 2026-12-06 C0 | `test -f docs/packs/formulas.md` | 1 | (no output: the thing the check looks for is absent) |
| E1.3 | 2026-12-06 C0 | `test -f docs/packs/schema/kinds/creation_step.schema.json && test -f docs/packs/build-steps.md` | 1 | (no output: the thing the check looks for is absent) |
| E1.4 | 2026-12-06 C0 | `test -f docs/packs/schema/layout.schema.json && test -f docs/packs/sheet-layout.md` | 1 | (no output: the thing the check looks for is absent) |
| E1.5 | 2026-12-06 C0 | `test -f docs/packs/example/MANIFEST.json` | 1 | (no output: the thing the check looks for is absent) |
| E1.6 | 2026-12-06 C0 | `test -f docs/packs/README.md && test -f docs/packs/ai-start-here.md && test -f docs/packs/versions.md && test -f docs/packs/safety.md` | 1 | (no output: the thing the check looks for is absent) |
| E1.7 | 2026-12-06 C0 | `grep -qi '^#.*rule packs' README.md` | 1 | (no output: the thing the check looks for is absent) |
| E1.MC | 2026-12-06 C0 | `test -s docs/stc/stc-46-rule-packs/artifacts/epic_1/E1.MC_cycle_receipt.md` | 1 | (no output: the thing the check looks for is absent) |
| E2.2 | 2026-12-06 C0 | `grep -rqs 'fn manifest_' crates/codex-pack` | 2 | (no output: the thing the check looks for is absent) |
| E2.3 | 2026-12-06 C0 | `grep -rqs 'fn records_' crates/codex-pack` | 2 | (no output: the thing the check looks for is absent) |
| E2.4 | 2026-12-06 C0 | `grep -rqs 'fn links_' crates/codex-pack` | 2 | (no output: the thing the check looks for is absent) |
| E2.5 | 2026-12-06 C0 | `grep -rqs 'Fix:' crates/codex-pack/src` | 2 | (no output: the thing the check looks for is absent) |
| E2.6 | 2026-12-06 C0 | `grep -qs 'codex-pack-check' crates/codex-pack/Cargo.toml` | 2 | (no output: the thing the check looks for is absent) |
| E2.MC | 2026-12-06 C0 | `test -s docs/stc/stc-46-rule-packs/artifacts/epic_2/E2.MC_cycle_receipt.md` | 1 | (no output: the thing the check looks for is absent) |
| E0.P | 2026-12-06 Run A | `test -s docs/stc/stc-46-rule-packs/artifacts/epic_0/run-plan.md` | 1 | (no output: the thing the check looks for is absent) |
| E1.1 | 2026-12-06 Run A | `test -f docs/packs/schema/manifest.schema.json && test -f docs/packs/schema/record.schema.json` | 1 | (no output: the thing the check looks for is absent) |
| E1.2 | 2026-12-06 Run A | `test -f docs/packs/formulas.md` | 1 | (no output: the thing the check looks for is absent) |
| E1.3 | 2026-12-06 Run A | `test -f docs/packs/schema/kinds/creation_step.schema.json && test -f docs/packs/build-steps.md` | 1 | (no output: the thing the check looks for is absent) |
| E1.4 | 2026-12-06 Run A | `test -f docs/packs/schema/layout.schema.json && test -f docs/packs/sheet-layout.md` | 1 | (no output: the thing the check looks for is absent) |
| E1.5 | 2026-12-06 Run A | `test -f docs/packs/example/MANIFEST.json` | 1 | (no output: the thing the check looks for is absent) |
| E1.6 | 2026-12-06 Run A | `test -f docs/packs/README.md && test -f docs/packs/ai-start-here.md && test -f docs/packs/versions.md && test -f docs/packs/safety.md` | 1 | (no output: the thing the check looks for is absent) |
| E1.7 | 2026-12-06 Run A | `grep -qi '^#.*rule packs' README.md` | 1 | (no output: the thing the check looks for is absent) |
| E1.MC | 2026-12-06 Run A | `test -s docs/stc/stc-46-rule-packs/artifacts/epic_1/E1.MC_cycle_receipt.md` | 1 | (no output: the thing the check looks for is absent) |
| E2.2 | 2026-12-06 Run A | `grep -rqs 'fn manifest_' crates/codex-pack` | 1 | (no output: the thing the check looks for is absent) |
| E2.3 | 2026-12-06 Run A | `grep -rqs 'fn records_' crates/codex-pack` | 1 | (no output: the thing the check looks for is absent) |
| E2.4 | 2026-12-06 Run A | `grep -rqs 'fn links_' crates/codex-pack` | 1 | (no output: the thing the check looks for is absent) |
| E2.5 | 2026-12-06 Run A | `grep -rqs 'Fix:' crates/codex-pack/src` | 1 | (no output: the thing the check looks for is absent) |
| E2.6 | 2026-12-06 Run A | `grep -qs 'codex-pack-check' crates/codex-pack/Cargo.toml` | 1 | (no output: the thing the check looks for is absent) |
| E2.MC | 2026-12-06 Run A | `test -s docs/stc/stc-46-rule-packs/artifacts/epic_2/E2.MC_cycle_receipt.md` | 1 | (no output: the thing the check looks for is absent) |
| E0.5 | 2026-12-06 Run A | `python3 scripts/files_you_own.py docs/stc/stc-46-rule-packs/kanban.md \| sed 's/^/+/' \| python3 scripts/name_term_guard.py --scan-stdin >/dev/null 2>&1` | 1 | (no output: the thing the check looks for is absent) |
| E0.6 | 2026-12-06 Run A, second run | `test -n "$(ls "$(git rev-parse --git-common-dir)/hooks" \| grep -v sample)"` | 1 | (no output: the thing the check looks for is absent) |
| E2.7 | 2026-12-06 Run A, second run | `test -s docs/stc/stc-46-rule-packs/artifacts/epic_2/E2.7_cycle_receipt.md` | 1 | (no output: the thing the check looks for is absent) |
| E2.MC | 2026-12-06 Run A, third run | `test -s docs/stc/stc-46-rule-packs/artifacts/epic_2/E2.MC_cycle_receipt.md` | 1 | (no output: the thing the check looks for is absent) |
| E3.1 | 2026-12-07 Run B | `test -f crates/formula-sheet/Cargo.toml` | 1 | (no output: the thing the check looks for is absent) |
| E3.2 | 2026-12-07 Run B | `grep -rqs "fn effect_" crates/formula-sheet` | 2 | (no output: the thing the check looks for is absent) |
| E3.3 | 2026-12-07 Run B | `grep -rqs "fn track_" crates/formula-sheet` | 2 | (no output: the thing the check looks for is absent) |
| E3.4 | 2026-12-07 Run B | `grep -rqs "fn gear_" crates/formula-sheet` | 2 | (no output: the thing the check looks for is absent) |
| E3.5 | 2026-12-07 Run B | `test -f docs/packs/example/expected_rows.json` | 1 | (no output: the thing the check looks for is absent) |
| E3.MC | 2026-12-07 Run B | `test -s docs/stc/stc-46-rule-packs/artifacts/epic_3/E3.MC_cycle_receipt.md` | 1 | (no output: the thing the check looks for is absent) |
| E4.1 | 2026-12-07 Run B | `grep -qs rules_version "$(cat ~/.config/codex/pack_a_dir)"/src/MANIFEST.json` | 1 | (no output: the thing the check looks for is absent) |
| E4.2 | 2026-12-07 Run B | `test -f "$(cat ~/.config/codex/pack_a_dir)"/src/layout/sheet.json` | 1 | (no output: the thing the check looks for is absent) |
| E4.3 | 2026-12-07 Run B | `git -C "$(cat ~/.config/codex/pack_a_dir)" rev-parse -q --verify refs/tags/v0.2.0 >/dev/null 2>&1` | 1 | (no output: the thing the check looks for is absent) |
| E4.MC | 2026-12-07 Run B | `test -s docs/stc/stc-46-rule-packs/artifacts/epic_4/E4.MC_cycle_receipt.md` | 1 | (no output: the thing the check looks for is absent) |
| E5.1 | 2026-12-07 Run B | `test -f apps/desktop/src-tauri/src/packs/store.rs` | 1 | (no output: the thing the check looks for is absent) |
| E5.2 | 2026-12-07 Run B | `grep -rqs "tauri::command" apps/desktop/src-tauri/src/packs` | 2 | (no output: the thing the check looks for is absent) |
| E5.3 | 2026-12-07 Run B | `grep -rqs "releases/latest" apps/desktop/src-tauri/src/packs` | 2 | (no output: the thing the check looks for is absent) |
| E5.4 | 2026-12-07 Run B | `grep -qs "^keyring" apps/desktop/src-tauri/Cargo.toml` | 1 | (no output: the thing the check looks for is absent) |
| E5.5 | 2026-12-07 Run B | `test -d apps/desktop/src/packs` | 1 | (no output: the thing the check looks for is absent) |
| E5.6 | 2026-12-07 Run B | `grep -qi pack apps/desktop/src/characterHub/LandingScreen.tsx` | 1 | (no output: the thing the check looks for is absent) |
| E5.MC | 2026-12-07 Run B | `test -s docs/stc/stc-46-rule-packs/artifacts/epic_5/E5.MC_cycle_receipt.md` | 1 | (no output: the thing the check looks for is absent) |
| E2.8 | 2026-12-07 Run B, second run | `grep -qs "no die" docs/packs/formulas.md` | 1 | (no output: the thing the check looks for is absent) |
| E2.9 | 2026-12-07 Run B, second run | `grep -rqs "printed sentence" crates/codex-pack` | 1 | (no output: the thing the check looks for is absent) |
| E4.1 | 2026-12-07 Run B, third run | `test "$(cd "$(cat ~/.config/codex/pack_a_dir)" && /home/ubuntu/cargo-target/stc46-engine/debug/codex-pack-check src 2>&1 \| awk -F: '$1=="derived_value.json"' \| awk 'END{print NR}')" = 0` | 1 | (no output; the count of `derived_value.json` checker lines is 14, not 0) |
| E3.5 | 2026-12-07 Run B, third run | `test "$(cd "$(cat ~/.config/codex/pack_a_dir)" && /home/ubuntu/cargo-target/stc46-engine/debug/codex-pack-check src 2>&1 \| awk -F: '$1=="derived_value.json"' \| awk 'END{print NR}')" = 0` | 1 | (no output; the count of `derived_value.json` checker lines is 14, not 0) |
| E6.1 | 2026-12-07 Run C | `test -f apps/desktop/src-tauri/src/packs/character.rs` | 1 | (no output: the thing the check looks for is absent) |
| E6.2 | 2026-12-07 Run C | `test -d apps/desktop/src/packs/build` | 1 | (no output: the thing the check looks for is absent) |
| E6.3 | 2026-12-07 Run C | `grep -rqs "example_expected_rows" apps/desktop/src` | 1 | (no output: the thing the check looks for is absent) |
| E6.4 | 2026-12-07 Run C | `grep -rqs "fn pack_print" apps/desktop/src-tauri/src` | 1 | (no output: the thing the check looks for is absent) |
| E6.5 | 2026-12-07 Run C | `grep -qs "PACK_A_TOKEN" .github/workflows/pr-tests.yml` | 1 | (no output: the thing the check looks for is absent) |
| E6.MC | 2026-12-07 Run C | `test -s docs/stc/stc-46-rule-packs/artifacts/epic_6/E6.MC_cycle_receipt.md` | 1 | (no output: the thing the check looks for is absent) |
| E5.7 | 2026-12-07 Run C | `grep -qs "packs::" .github/workflows/*.yml` | 1 | (no output: the thing the check looks for is absent) |
| E5.8 | 2026-12-07 Run C | `test -s docs/stc/stc-46-rule-packs/artifacts/epic_5/E5.8_cycle_receipt.md` | 1 | (no output: the thing the check looks for is absent) |
| E5.9 | 2026-12-07 Run C | `test -z "$(awk '/type RuleSetId/ && /\x27/' apps/desktop/src/characterHub/LandingScreen.tsx)"` | 1 | (no output: the thing the check looks for is absent) |
| E5.10 | 2026-12-07 Run C | `test -s docs/stc/stc-46-rule-packs/artifacts/epic_5/E5.10_cycle_receipt.md` | 1 | (no output: the thing the check looks for is absent) |
| E0.7 | 2026-12-07 Run C | `grep -rqs "needs no card" scripts` | 1 | (no output: the thing the check looks for is absent) |
| E0.8 | 2026-12-07 Run C | `grep -qs "cargo-limit" docs/stc/stc-46-rule-packs/workflow-instruction.md` | 1 | (no output: the thing the check looks for is absent) |
| E0.9 | 2026-12-07 Run C | `grep -qs "out of disk" scripts/run_tests.sh` | 1 | (no output: the thing the check looks for is absent) |
| E2.10 | 2026-12-07 Run C | `grep -qsE "die stands only\|only in a derived value" docs/packs/formulas.md` | 1 | (no output: the thing the check looks for is absent) |
| E3.6 | 2026-12-07 Run C | `grep -qs 'part("cap"' crates/formula-sheet/src/rows.rs` | 1 | (no output: the thing the check looks for is absent) |
| E4.4 | 2026-12-07 Run C | `test -s docs/stc/stc-46-rule-packs/artifacts/epic_4/E4.4_cycle_receipt.md` | 1 | (no output: the thing the check looks for is absent) |
| E4.4 | 2026-12-07 Run C, second run | `git -C "$(cat ~/.config/codex/pack_a_dir)" rev-parse -q --verify refs/tags/v0.2.1 >/dev/null 2>&1` | 1 | (no output: the thing the check looks for is absent) |
| E5.11 | 2026-12-07 Run C, third and fourth runs | `grep -qs "cfg(unix)" apps/desktop/src-tauri/tests/packaged_resources.rs` | 1 | (no output: the thing the check looks for is absent) |
| E6.6 | 2026-12-07 Run C, third and fourth runs | `test "$(grep -rl PackSheetTab apps/desktop/src \| grep -v "PackSheetTab\." \| wc -l)" != 0` | 1 | (no output: the thing the check looks for is absent) |
| E2.11 | 2026-12-09 Run C, fourth run | `test -s docs/stc/stc-46-rule-packs/artifacts/epic_2/E2.11_cycle_receipt.md` | 1 | (no output: the thing the check looks for is absent) |
| E3.7 | 2026-12-09 Run C, fourth run | `test -s docs/stc/stc-46-rule-packs/artifacts/epic_3/E3.7_cycle_receipt.md` | 1 | (no output: the thing the check looks for is absent) |
| E0.10 | 2026-12-09 Run C, fifth run | `python3 scripts/receipt_return_check.py docs/stc/stc-46-rule-packs/artifacts/epic_2/E2.10_cycle_receipt.md 071495d4b4^ 071495d4b4` | 1 | REFUSED: file outside the closure list and not named as a fence exit: docs/packs/safety.md |
| E6.7 | 2026-12-09 Run C, sixth run | `grep -rqs "'pack_print'" apps/desktop/src --include=*.ts --include=*.tsx` | 1 | (no output: the thing the check looks for is absent) |
| E6.8 | 2026-12-09 Run C, sixth run | `grep -rqs "'pack_load_character'" apps/desktop/src --include=*.ts --include=*.tsx` | 1 | (no output: the thing the check looks for is absent) |
| E7.1 | 2026-12-09 Run D | `test -f docs/retro/rule-packs-retrospective.md && grep -qs rule-packs-retrospective docs/stc/stc-46-rule-packs/references/README.md` | 1 | (no output: the thing the check looks for is absent) |
| E7.2 | 2026-12-09 Run D | `test "$(awk '/STC-46 INTERIM NOTES/' docs/stc/stc-46-rule-packs/release-notes.md \| awk 'END{print NR}')" = 0` | 1 | (no output; the count of sentinel lines is 1, not 0) |
| E7.3 | 2026-12-09 Run D | `test -f docs/architecture/rule-packs.md` | 1 | (no output: the thing the check looks for is absent) |
| E7.4 | 2026-12-09 Run D | `test -s docs/stc/stc-46-rule-packs/artifacts/epic_7/E7.4_cycle_receipt.md` | 1 | (no output: the thing the check looks for is absent) |
| E7.5 | 2026-12-09 Run D | `test -s docs/stc/stc-46-rule-packs/artifacts/epic_7/E7.5_cycle_receipt.md` | 1 | (no output: the thing the check looks for is absent) |

## Operator replies

- 2026-12-05: *"Use the stc skill to build the package bit do not start it."* Package authored; not launched.
- 2026-12-06 (the launch prompt; recorded by C0):
  - **P-10:** the scope is ACCEPTED.
  - **Q-7:** YES. Merge Run 0 into `develop` early, at E0.MC.
  - **Q-3 to Q-6:** the defaults stand.
  - **Q-1 / P-4** (the Pack A write grant, D-4) and **Q-2 / P-5 / P-6** (`PACK_A_REPO`, `PACK_A_TOKEN`): NOT given
    yet. They do not block launch. They hold only E4.1 and E6.5.
  - **§1 item 9 (worktrees):** `stc-46-intake`, `stc45-main` and `tranche-45` are known leftovers (STC-45 is
    merged). Named exceptions; not removed.
  - **Session plan:** this session does C0, Run 0 and Run A, then stops and hands over a prompt for Run B.
  - **After E0.MC:** the lead opens and merges the Run 0 PR, watches the `develop` publish, makes
    `.worktrees/stc-47-intake` from `origin/develop`, and notifies the operator. The run never writes in that tree.
- 2026-12-06 (after Run 0, E0.MC's blocker): the operator answered **"1"** = ruling **(a) Accept**. Commit
  `66b71cbd2c` stays in history; the Run 0 PR merges as planned. The 6 lines are copies of paths `develop` already
  holds (lead check: 6 of 6 hit lines are paths in `git ls-tree -r --name-only origin/develop`). The lead set the
  E0.MC row to `complete` and re-worded G-K (`acceptance-and-verification.md`) to leave that one commit out; both
  halves of the new G-K command exit 0.
- 2026-12-06, Run 0 merged (Q-7): PR #439 merged as `354fa5e310`; `publish-tester-release.yml` run 179 on that SHA is green
  (`gh run view 47693629615 --json conclusion` gives `success`; tag `alpha-v0.46.179-354fa5e3`).
  - **STC-47 MAY CUT FROM develop AT 354fa5e310acdc9f494972edb72f8d2a3d06674d**
  - **STC-47 WORKTREE: .worktrees/stc-47-intake AT 354fa5e310acdc9f494972edb72f8d2a3d06674d**
  - The lead never writes in that tree and does not wait for STC-47.
- 2026-12-06 (after Run A, E1.MC's blocker): the operator answered **"1"** = **Accept** for commit `bcc55d4581`
  too. It stays in history. Lead check: 163 of 166 non-empty lines of the `develop` README are in the stored line,
  so the 4 hits are text `develop` already holds. G-K now leaves out both accepted commits; its three ranges each
  exit 0. E1.MC's second condition is met: E2.7 is complete and
  `awk -F'\t' '$8=="NO"' artifacts/epic_2/e2.7/doc_rule_probe.tsv | wc -l` prints 0 (of 39 rows). The lead set
  the E1.MC row to `complete`.
- 2026-12-06: the STC-47 lead session asked for two shared-list entries and the pointer rule; added in
  `epic-breakdown.md §0` (commit `20e3962f84`). A peer request, not an operator ruling.
- 2026-12-06, on the merge order of STC-46 and STC-47 (the pointer rule of `epic-breakdown.md §0`): the operator
  said *"If it looks like 47 will finish first we will add scope"*. The lead's reading (not the operator's
  words): STC-47 gets more scope so that STC-46 merges first and 0.46 ships before 0.47. The lead tells the
  operator when the STC-47 board looks likely to close first; the lead adds no scope itself.
- **2026-12-07, Q-1 (P-4, D-4): YES.** The operator, verbatim: "That repo is already created and yes you may write to it." The write scope is D-4's list and no more (`decisions.md` D-4; R-17). E4.1 is no longer held by Q-1. Q-2 (the two key values) is still open: it holds E6.5.
- **2026-12-07, Q-2, the CI half (P-6): set.** The operator: "Q-2 CI secrets are set". Checked by the lead: `gh secret list | awk '$1=="PACK_A_REPO"||$1=="PACK_A_TOKEN"' | awk 'END{print NR}'` → 2. The local half (P-5) is not set: it waits for E5.4's key store and still holds E6.5.
- **2026-12-07, Q-2, the local half (P-5): the operator saved the read-only Pack A key in the lab vault.** The operator: "the token has been saved to the vault". Checked by the lead with a scratch script that prints no value: the entry is at version 2, its key field is 93 characters and is not the stub text, and a read of the Pack A repo and of its latest release with that key each return HTTP 200. The vault path is not written in this repo; the lead gives it to a card in the dispatch note. The key is not in a file on this box. E6.5 reads it from the vault at run time (and through E5.4's key store where the test needs the app path); no card writes the value to a file, a log or a receipt. Q-2 is answered in full.
- **2026-12-07, the E4.1 blocker: the operator answered "1" = ruling (a), widen D-4 for E4.1.** The options were given in chat as: 1 widen D-4 a little, 2 a rules 1.0 minor change, 3 accept text only. The grant, in the blocker's own words: Pack A may add the records that name these values (a `derived_value` or `track` for the threat level set at creation; one `slot_container` for worn armor, with Pack A's armor given `slot` and `values`), and the 4 context names become text-only. No book re-reading; no other new record. `decisions.md` D-4 holds the same text. E4.MC checks the Pack A diff against D-4 as widened. This clears the E4.1 entry of `## Open blockers`; E3.5 runs again after E4.1 (the lead's ruling (a) there).
- **2026-12-07, the 1.5 rule for Run C: the lead reads the launch as answer 1 (all 16 cards in Run C).** The operator
  started the Run C session with the prepared prompt. Its answer field still held the template text
  ("WRITE YOUR ANSWER HERE: 1 = all 16 cards in Run C"); the operator typed no number. The same prompt names all 16
  cards as the work of Run C and orders `START=E6.1`. This is the lead's reading, not the operator's words; the lead
  tells the operator so in the Run C report. Options 2 and 3 run or cut the same cards later; a stop order from the
  operator ends the run at the next card boundary.
- **2026-12-07, the E4.4 blocker: the operator answered "1" = ruling (a), widen D-4 for E4.4.** The options were given in chat as: 1 widen D-4 (one record gets a rules 1.0 `add`, Pack A release `v0.2.1`, the 2 others stay text), 2 all 3 stay text, 3 the operator's own. `decisions.md` D-4 holds the grant. E4.4 is dispatched again in a new run (`rC2`).

## Operator questions

The pre-launch questions are `risks-and-open-questions.md §2` (Q-1 to Q-7). Q-3 to Q-7 are answered (see
`## Operator replies`). **Q-1 (P-4) answered yes on 2026-12-07. Q-2's CI secrets (P-6) set on 2026-12-07. Q-2's local value (P-5) is in the lab vault since 2026-12-07. No pre-launch question is open.** When the keys
come, the operator runs (the real repo value is given in chat only, never written here):
`gh secret set PACK_A_REPO --body "$PACK_A_REPO"` and `gh secret set PACK_A_TOKEN --body "$PACK_A_TOKEN"`.

**CLOSED 2026-12-07: answer 1, all 16 cards in Run C, by the lead's reading of the Run C launch prompt (`## Operator replies`, last entry). Was: OPEN, 2026-12-07, the 1.5 rule (`workflow-instruction.md §12.2`).** Run C went from 6 cards to 16 (2.67 times): the three merge checks of Run B found 10 cards for it (E0.7, E0.8, E0.9, E2.10, E3.6, E4.4, E5.7, E5.8, E5.9, E5.10). Looked up first: each is on the board with its section in `epic-breakdown.md`; each closes a gap a receipt listed under "Does not cover"; the projection with them is 366 – 1110 min for Runs C and D, under 7 days (`artifacts/epic_0/run-plan.md §9`). **The question:** may Run C start with all 16 cards? Options: (1) yes, all 16 in Run C, six lanes (the lead's pick); (2) Run C is E6 only, and the 10 found cards are a run of their own before Run D; (3) stop and cut scope. Dispatch waits for the reply.

**CLOSED 2026-12-07: answer 1 = ruling (a) (`## Operator replies`). Was: OPEN, 2026-12-07, the E4.4 ruling (run `rC`; the blocker's full text is in `## Open blockers`).** Looked up first: the
E4.4 receipt and `artifacts/epic_4/e4.4/sort_text_kept.txt`; the card changed nothing in the Pack A repo (the lead: 0
dirty lines there, head still `9714c6ed2af1`). 22 of 25 effects cannot be held at creation; 3 can. **The question:**
(1) widen D-4: one record gets a rules 1.0 `add`, Pack A release `v0.2.1`, the 2 others stay text (the lead's pick);
(2) all 3 stay text, no record change, no release; (3) the operator's own. E4.4 and E6.MC wait for the reply; the
other Run C lanes go on.

## Cycle log

| Card | Date | Status | SHA | Receipt |
|---|---|---|---|---|
| C0 | 2026-12-06 | complete | `f4d0a9a817` | `artifacts/cycle_0/C0_cycle_receipt.md` |
| E0.2 | 2026-12-06 | complete | (this commit) | `artifacts/epic_0/E0.2_cycle_receipt.md` |
| C1 | 2026-12-06 | complete | (this commit) | `artifacts/cycle_0/C1_cycle_receipt.md` |
| E2.1 | 2026-12-06 | complete | `b8b7641e3e` | `artifacts/epic_2/E2.1_cycle_receipt.md` |
| E0.1 | 2026-12-06 | complete | `38ad1246ea` + (this commit) | `artifacts/epic_0/E0.1_cycle_receipt.md` |
| E0.4 | 2026-12-06 | complete | `d12f4da26f` + (this commit) | `artifacts/epic_0/E0.4_cycle_receipt.md` |
| E0.3 | 2026-12-06 | complete | (this commit) | `artifacts/epic_0/E0.3_cycle_receipt.md` |
| E0.MC | 2026-12-06 | blocked-escalated | (this commit) | `artifacts/epic_0/E0.MC_cycle_receipt.md` |
| E0.5 | 2026-12-06 | complete | (this commit) | `artifacts/epic_0/E0.5_cycle_receipt.md` |
| E0.6 | 2026-12-06 | complete | (this commit) | `artifacts/epic_0/E0.6_cycle_receipt.md` |
| E0.P | 2026-12-06 | complete | (this commit) | `artifacts/epic_0/E0.P_cycle_receipt.md` |
| E1.1 | 2026-12-06 | complete | (this commit) | `artifacts/epic_1/E1.1_cycle_receipt.md` |
| E2.2 | 2026-12-06 | complete | `b2b0435df0` + `0b759915eb` | `artifacts/epic_2/E2.2_cycle_receipt.md` |
| E2.3 | 2026-12-06 | complete | `f0b438d0d2` + (this commit) | `artifacts/epic_2/E2.3_cycle_receipt.md` |
| E1.2 | 2026-12-06 | complete | `61e67f175f` + (this commit) | `artifacts/epic_1/E1.2_cycle_receipt.md` |
| E1.3 | 2026-12-06 | complete | `ec42a7be2f` + (this commit) | `artifacts/epic_1/E1.3_cycle_receipt.md` |
| E1.4 | 2026-12-06 | complete | `c51a96ea1b` + (this commit) | `artifacts/epic_1/E1.4_cycle_receipt.md` |
| E2.4 | 2026-12-06 | complete | `dbeff55585` + (this commit) | `artifacts/epic_2/E2.4_cycle_receipt.md` |
| E2.5 | 2026-12-06 | complete | `02671dcaff` + (this commit) | `artifacts/epic_2/E2.5_cycle_receipt.md` |
| E1.5 | 2026-12-06 | complete | `af6aee7bd5` + (this commit) | `artifacts/epic_1/E1.5_cycle_receipt.md` |
| E2.6 | 2026-12-06 | complete | `20363d3621` + (this commit) | `artifacts/epic_2/E2.6_cycle_receipt.md` |
| E1.6 | 2026-12-06 | complete | `f9f44faaa0` + (this commit) | `artifacts/epic_1/E1.6_cycle_receipt.md` |
| E1.7 | 2026-12-06 | complete | (this commit) | `artifacts/epic_1/E1.7_cycle_receipt.md` |
| E1.MC | 2026-12-06 | blocked-escalated | (this commit) | `artifacts/epic_1/E1.MC_cycle_receipt.md` |
| E2.7 | 2026-12-06 | complete | `173847cf45` + (this commit) | `artifacts/epic_2/E2.7_cycle_receipt.md` |
| E2.MC | 2026-12-06 | complete | `307e94f939` + `25d3032a7a` + (this commit) | `artifacts/epic_2/E2.MC_cycle_receipt.md` |
| E3.1 | 2026-12-07 | complete | `8d1734da14` + (this commit) | `artifacts/epic_3/E3.1_cycle_receipt.md` |
| E3.2 | 2026-12-07 | complete | `68c9c36be5` + (this commit) | `artifacts/epic_3/E3.2_cycle_receipt.md` |
| E5.1 | 2026-12-07 | complete | `8b6aa43bf5` + (this commit) | `artifacts/epic_5/E5.1_cycle_receipt.md` |
| E3.3 | 2026-12-07 | complete | `9c490c878a` + (this commit) | `artifacts/epic_3/E3.3_cycle_receipt.md` |
| E3.4 | 2026-12-07 | complete | `a6b2b765c2` + (this commit) | `artifacts/epic_3/E3.4_cycle_receipt.md` |
| E5.2 | 2026-12-07 | complete | `99543cf820` + (this commit) | `artifacts/epic_5/E5.2_cycle_receipt.md` |
| E3.5 | 2026-12-07 | partial | `cb348d8f74` + (this commit) | `artifacts/epic_3/E3.5_cycle_receipt.md` |
| E3.5 (attempt 2) | 2026-12-07 | blocked-escalated | (this commit) | `artifacts/epic_3/E3.5_cycle_receipt.md` §Attempt 2 |
| E5.4 | 2026-12-07 | complete | `07642d8186` + (this commit) | `artifacts/epic_5/E5.4_cycle_receipt.md` |
| E5.3 | 2026-12-07 | complete | `3a3f7750e9` + (this commit) | `artifacts/epic_5/E5.3_cycle_receipt.md` |
| E4.1 | 2026-12-07 | blocked-escalated | (this commit); Pack A `pack-rules-1` `a64b8fd02f50` | `artifacts/epic_4/E4.1_cycle_receipt.md` |
| E5.5 | 2026-12-07 | complete | `08ff4f4961` + (this commit) | `artifacts/epic_5/E5.5_cycle_receipt.md` |
| E5.6 | 2026-12-07 | complete | (this commit) | `artifacts/epic_5/E5.6_cycle_receipt.md` |
| E2.8 | 2026-12-07 | complete | `ee939b858a` + (this commit) | `artifacts/epic_2/E2.8_cycle_receipt.md` |
| E2.9 | 2026-12-07 | complete | `a301e0491d` + (this commit) | `artifacts/epic_2/E2.9_cycle_receipt.md` |
| E4.1 (attempt 2) | 2026-12-07 | complete | (this commit); Pack A `pack-rules-1` `5dd72b0fc782` | `artifacts/epic_4/E4.1_cycle_receipt.md` §Attempt 2 |
| E3.5 (attempt 3) | 2026-12-07 | complete | (this commit); no code change; Pack A `pack-rules-1` `5dd72b0fc782` read only | `artifacts/epic_3/E3.5_cycle_receipt.md` §Attempt 3 |
| E4.2 | 2026-12-07 | complete | (this commit); Pack A `pack-rules-1` `125fe6a53698` | `artifacts/epic_4/E4.2_cycle_receipt.md` |
| E4.3 | 2026-12-07 | complete | (this commit); Pack A `main` and tag `v0.2.0` `9714c6ed2af1` | `artifacts/epic_4/E4.3_cycle_receipt.md` |
| E5.MC | 2026-12-07 | complete | `d44189ba90` + (this commit) | `artifacts/epic_5/E5.MC_cycle_receipt.md` |
| E4.MC | 2026-12-07 | complete | (this commit); Pack A read only at `v0.2.0` `9714c6ed2af1`. Audits after the local commit: OK_NO_BUNDLE_TAGS; OK_NO_TOKENS · OK_NO_NOOP_HANDLERS · OK_NO_MOCK_LEAKS · OK_NO_WOULD_STRINGS; `name-terms` PASS; push-guard scan exit 0 | `artifacts/epic_4/E4.MC_cycle_receipt.md` |
| E3.MC | 2026-12-07 | complete | (this commit); no code change; full verify at `47aab7f89a` | `artifacts/epic_3/E3.MC_cycle_receipt.md` |
| E4.4 | 2026-12-07 | blocked-escalated | (this commit); Pack A read only at `v0.2.0` `9714c6ed2af1`, nothing written. Audits after the local commit: OK_NO_BUNDLE_TAGS; OK_NO_TOKENS · OK_NO_NOOP_HANDLERS · OK_NO_MOCK_LEAKS · OK_NO_WOULD_STRINGS; `name-terms` PASS; push-guard scan exit 0 | `artifacts/epic_4/E4.4_cycle_receipt.md` |
| E2.10 | 2026-12-07 Run C | complete | `071495d4b4` + (this commit) | `artifacts/epic_2/E2.10_cycle_receipt.md` |
| E2.11 | 2026-12-09 Run C | complete | `1b4cb77262` | `artifacts/epic_2/E2.11_cycle_receipt.md` |
| E3.6 | 2026-12-07 | complete | `55962d2133` + (this commit). Audits after the local commit: OK_NO_BUNDLE_TAGS; OK_NO_TOKENS · OK_NO_NOOP_HANDLERS · OK_NO_MOCK_LEAKS · OK_NO_WOULD_STRINGS; `name-terms` PASS; push-guard scan exit 0 | `artifacts/epic_3/E3.6_cycle_receipt.md` |
| E6.1 | 2026-12-07 Run C | complete | `7db4d2359a` + `14acf52d88` + (this commit); audits after the local commit: OK_NO_BUNDLE_TAGS; OK_NO_TOKENS · OK_NO_NOOP_HANDLERS · OK_NO_MOCK_LEAKS · OK_NO_WOULD_STRINGS; `name-terms` PASS; push-guard scan exit 0 | `artifacts/epic_6/E6.1_cycle_receipt.md` |
| E4.4 (run `rC2`) | 2026-12-07 | complete | `802e56cbcf` + (this commit); Pack A `pack-rules-1` `8a31c1ad2e52` = tag `v0.2.1` (one `.codexpack` asset). Audits after the local commit: see the receipt | `artifacts/epic_4/E4.4_cycle_receipt.md` |
| E6.3 | 2026-12-07 Run C | complete | `0cc8031435` + (this commit); frontend typecheck + 234/234 test files passed on guest test-02; audits after the local commit: OK_NO_BUNDLE_TAGS; OK_NO_TOKENS · OK_NO_NOOP_HANDLERS · OK_NO_MOCK_LEAKS · OK_NO_WOULD_STRINGS; R-7 added-line audit OK; `name-terms` PASS; push-guard scan exit 0; discovered E6.6 | `artifacts/epic_6/E6.3_cycle_receipt.md` |
| E6.4 | 2026-12-07 Run C | complete | `69a429ae15` + `e0ad9f9e18` + (this commit); desktop full 1606 passed 0 failed and the 30 print goldens incl. ignored on guest test-01; audits after the local commit: OK_NO_BUNDLE_TAGS; OK_NO_TOKENS · OK_NO_NOOP_HANDLERS · OK_NO_MOCK_LEAKS · OK_NO_WOULD_STRINGS; R-7 added-line audit OK; `name-terms` PASS; push-guard scan exit 0 | `artifacts/epic_6/E6.4_cycle_receipt.md` |
| E6.MC | 2026-12-09 Run C | complete | `1ef6c8e958` + (this commit); full verify on guest test-01 at `d4face9b3e`: 52 PASS of 53, `frontend-test` red once (235/236, one file, 236/236 in the re-run); 30 of 30 print goldens; audits after the local commit: see the receipt and the return; discovered E6.7, E6.8 | `artifacts/epic_6/E6.MC_cycle_receipt.md` |
| E7.1 | 2026-12-09 Run D | complete | (this commit; code in `0d367a4301`, `64c2f931da`, `c7cc90e417`) | `artifacts/epic_7/E7.1_cycle_receipt.md` |
| E7.2 | 2026-12-09 Run D | complete | `0654f253cb` | `artifacts/epic_7/E7.2_cycle_receipt.md` |
| E7.3 | 2026-12-09 Run D | complete | `0662967bcc` + (this commit); docs only, no cargo command; audits after the local commit: OK_NO_BUNDLE_TAGS; OK_NO_TOKENS · OK_NO_NOOP_HANDLERS · OK_NO_MOCK_LEAKS · OK_NO_WOULD_STRINGS; `name-terms` PASS; push-guard scan exit 0 | `artifacts/epic_7/E7.3_cycle_receipt.md` |
| E7.4 | 2026-12-09 Run D | complete | `ce7600ec50`; no cargo command; gate `graphify-update.sh` exit 0, 58767 -> 58767 nodes (cluster-only, no re-extraction); name-terms PASS | `artifacts/epic_7/E7.4_cycle_receipt.md` |
| E7.5 | 2026-12-09 Run D | in-progress | (this commit); the closure scan re-run (73 rows, 72 complete, E7.5 the 1 left; 0 open blockers; `name-terms`, `doc-links`, `test-inventory` PASS); no cargo command; the PR, the merge and the publish come after this commit and are in the card's return | `artifacts/epic_7/E7.5_cycle_receipt.md` |

## Epic reports

### E0 / Run 0 (E0.MC, 2026-12-06; base `adff8a3519`)

- **Cards:** Run 0 has 7 (C0, C1, E0.1, E2.1, E0.4, E0.3, E0.MC): 6 complete, E0.MC `blocked-escalated` on one
  operator ruling (`## Open blockers`). Epic E0 has 7 cards (E0.5 was discovered here): 4 complete; E0.5 and E0.P
  are Run A cards. Command: the Re-derive awk under `## Summary`.
- **On `tranche-46` after Run 0:** version 0.46.0 on every surface and the pointer (C1); the name guard and the
  `name-terms` stage (E0.1); the `codex-pack` reader, 14 tests (E2.1); the `packs-full` stage and its PR step
  (E0.4); the baseline, 53 stages PASS and 30 of 30 print goldens (E0.3).
- **Re-verified at the tip** (commands and result lines in `artifacts/epic_0/E0.MC_cycle_receipt.md`): the C1
  version and pointer; the guard's and the stage's self-tests (38 tests OK); `packs-full` (`codex-pack: 14 passed
  across 2 suites`) and its failure with no crate; the quick verify (41 PASS of 41 stages, `RESULT: PASS`; `root-lib 3284 passed`, `frontend-test 231/231
  files`); test inventory 1372 = 1372; package names PASS; the
  identifier and four-check audits over the whole Run 0 diff (every `OK_*`); 0 token-shaped lines in the history.
  The full verify was not run again: the tip differs from E0.3's SHA by package docs only.
- **Not passing:** G-K's command exits 1: 7 guarded-word hits, all in commit `66b71cbd2c` (C1's closure listing).
  The tree is clean after E0.MC's commit; the history is not.
- **Merge state:** `origin/develop` is 3 docs-only commits past the merge base; `git merge-tree` reports no conflict.
- **Retro:** 13 events before this card (correction 4, incident 4, derived verification 5); 0 deferrals, 0 rework.
  One class happened in 5 of 6 cards but was logged once (the closure listing copies guarded paths): card E0.5.
- **Measured timings (guest test-01, the door's result files):** full verify 6,255 s; quick verify 1,545 s and 1,437 s;
  `packs-full` 4 – 9 s. Run A (16 cards not complete) is projected at 3.5 h to 7.5 h on its long path (an estimate;
  E0.P writes `artifacts/epic_0/run-plan.md`).
- **Sweep:** none; every `stc46-*` lane tree has cards left.

### E1 (E1.MC, 2026-12-06; base `bcc55d4581`)

- **Cards:** 8 (E1.1 – E1.7, E1.MC): 7 complete; E1.MC `blocked-escalated` (`## Open blockers`). Command: the
  Re-derive awk under `## Summary`.
- **On `tranche-46` after E1:** `docs/packs/` (72 files: 7 pages, 11 schemas, 44 example pieces, the 10-file
  example pack; `find docs/packs -type f`), the README's Rule packs section, 6 new test files under `scripts/tests/` — 79 files, 3,864 added
  lines (`git diff --stat 031c5084b4...bcc55d4581 -- docs/packs README.md 'scripts/tests/test_pack_*.py' | tail -1`).
- **R-18, the checker's side (every check is in the docs): holds.** 37 checker errors, 37 named by the 38 rule rows
  of `safety.md` (35) and `versions.md` (3), 37 named in the crate's tests; two counts agree (Python and awk).
- **R-18, the docs' side (every rule has a check): does not hold.** Of 39 planted doc-rule cases run on the built
  checker, 15 that a page says are refused pass with `0 errors`: `formulas.md` 11, `build-steps.md` 3,
  `sheet-layout.md` 1 (`artifacts/epic_1/e1.mc/doc_rule_probe.tsv`). Card **E2.7** (lane `checker`) holds them; E1.MC
  and E2.MC wait on it.
- **Name guard:** the `name-terms` stage passes (82 files, 0 hits) and the 31 commit messages since the merge base `031c5084b4`
  have 0 hits, but G-K's history scan exits 1: 4 hits on 1 line of `artifacts/epic_1/e1.7/red.txt` in the pushed
  commit `bcc55d4581` (a copy of the repo README's text; 0 key shapes). The tip is redacted. Card **E0.6** builds
  the push check.
- **Verified:** the 7 pack test files (6 of E1, 1 of E0.2), `Ran 36 tests`, `OK (skipped=2)` on guest test-01; the 2 skipped (they read
  Pack A) run here, `Ran 9 tests`, `OK`; stages `name-terms`, `doc-links`, `test-inventory` (1383 = 1383) and
  `package-name-guard` PASS on guest test-01; the identifier and four-check audits over the whole branch diff (every
  `OK_*`). No cargo command was run (the card holds no slot): the quick and full verify are E2.MC's.
- **Retro:** 33 events since E1.1 started, before this card's (verification 28, all PASS; correction 2; rework 2;
  resolution 1); 0 incidents, 0 deferrals. This card adds 3 incidents and 1 correction. No key fired more than once
  in the window; the guarded-copy class has now reached a pushed commit twice in the package (E0.MC, here).
- **Sweep:** none; lane `rules` has E1.MC left. Its `CARGO_TARGET_DIR` was never made.

### E2 / Run A (E2.MC, 2026-12-06; base `bad917cf3a`)

- **Cards:** epic E2 has 8 (E2.1 – E2.7, E2.MC): 8 complete. Run A has 19: 19 complete (2 of them, E0.6 and E2.7,
  were discovered inside the run by E1.MC). Three workflow runs (`rA`, `rA2`, `rA3`). Command: the Re-derive awk
  under `## Summary`, and the per-run awk in `artifacts/epic_2/E2.MC_cycle_receipt.md`.
- **On `tranche-46` after Run A:** the pack rules `docs/packs/` (rules 1.0), the checker crate `codex-pack` and its
  binary `codex-pack-check` (43 errors, 81 tests; 11 files, 3,758 added lines, `git diff --stat
  031c5084b4...HEAD -- crates Cargo.lock | tail -1`), stage `packs-full` at 81, the push hook, the run plan.
- **R-18 holds both ways.** Every check is in the docs: 43 checker errors, 43 named by the 44 rule rows of
  `safety.md` (41) and `versions.md` (3); awk and Python agree; `test_every_checker_check_is_in_the_docs` ok. Every
  rule has a check: 0 `NO` of 58 planted cases (E1.MC's 39 and 19 more, `artifacts/epic_2/e2.mc/`).
- **Found and fixed by this card:** (1) one doc rule with no check: an effect's `when` with no comparison passed
  (1 `NO` of the 19 new cases); the checker now refuses it (`307e94f939`, a test, the `safety.md` row). E2.7's
  receipt had listed it under "Does not cover" with no card. (2) Stage `doc-links` was red since `60d94f68c8`
  (7 relative links copied into the E1.MC receipt); repointed. (3) Stage `test-inventory` was red at `bad917cf3a`
  (two lanes' rows joined by a rebase, one lane's rendered page kept); rendered.
- **Verified:** the full verify at `bad917cf3a` on guest test-01: 51 PASS, 2 FAIL of 53 stages (the two above, both
  fixed after it), 0 `test result: FAILED` lines; `root-lib 3284`, `root-full 6969`, `ingest-full 1856`, `desktop
  1578`, `slow` 99 + 277, `frontend-test 231/231`, `clippy` 0 warnings, each at its baseline floor. After the fix:
  the crate suite and `packs-full` (81 passed), crate clippy (0 warnings), the 7 pack script test files with
  Pack A (36 OK), `doc-links`, `name-terms`, `test-inventory`, `package-name-guard` (PASS on the final tree). The
  other 49 stages were not re-run after the fix: it changes only `crates/codex-pack`, one rule row, the inventory
  and package docs. The identifier and four-check audits over the whole branch diff: every `OK_*`. G-K's three
  ranges: 0 hits.
- **Pack A (counts only):** the checker's report is 1,685 lines (1,684 at E2.7); the one new line is an effect
  `when` with no comparison. E4's.
- **Retro:** 48 events in Run A's window before this card's last three (verification 34, incident 6, correction 5,
  rework 2, resolution 1; 0 deferrals). This card adds 4 incidents and 1 correction. Two keys have fired twice,
  none more: `discovery-noted-without-a-card` (E1.MC, E2.MC) and `fence-exit` (the same two). No check is built at
  two; the check a third firing makes due is named in the receipt.
- **Measured timings** (the door's result files, 62 rows for this package since `2026-12-06T19:49Z`; the command
  is in the receipt): full verify 6,689 s (1 run, guest test-01; Run 0's was 6,255 s); quick verify 1,700 –
  1,864 s (5 runs, guest test-01); `packs-full` 4 – 8 s warm, 59 s on a guest's first build (6 runs);
  `cargo test --locked -p codex-pack` 5 – 7 s on a guest (6 runs), 23 s local (1 run); pack script tests 3 – 15 s
  (19 guest runs). Card wall clock (estimates, commit-time gaps): a rules-lane card with a quick verify 35 – 38 min
  (6 cards); a checker-lane card 8 – 29 min when not waiting (4 cards); this merge check about 130 min, 111 of them
  the full verify. Run A took about 9 h end to end (14:49 to about 23:50 local), about 6.5 h of it with a card
  running; E0.P's projection was 3.5 h to 7.5 h. The Run B projection is the lead's (`artifacts/epic_0/run-plan.md`
  is not edited by this card).
- **Sweep:** lane `checker` has no card left: its build folder `$HOME/cargo-target/stc46-checker` (1.5 G) is
  deleted. Its tree and branch are kept for the lead's check of this return; E7.1 sweeps them.

### E4 (E4.MC, 2026-12-07; base `7328221276`)

- **Cards:** epic E4 has 5 (E4.1 – E4.3, E4.MC, and E4.4 discovered here): 4 complete, E4.4 `todo` (Run C). Command:
  the Re-derive awk under `## Summary`.
- **In the Pack A repo after E4** (private; counts, kinds and field names only): the pack is on rules 1.0 with a
  maker and a licence, a sheet layout (4 pages, 124 pieces), the shared checker in its own check and in both
  workflows, and release `v0.2.0` with one `.codexpack` asset. `codex-pack-check` on that asset: `0 errors` (the
  `v0.1.0` asset: 1,684). Release `v0.1.0` is still there with its 1 asset. Each asset's 43 members are byte-equal
  to its tag's files.
- **R-17 holds for every change E4 made** (45 files; E4.1's base to `v0.2.0`). Records: 42 kinds / 1,620 →
  41 kinds / 1,622. The only added records are the 2 the widened D-4 names (1 `derived_value`, 1
  `slot_container`); 0 removed; 31 armor records moved into kind `item` with `slot` and `values`. Of 33,622
  values in the 1,620 matched records, 33,476 come from the pack's own earlier values and names and 146 are
  structure words (nulls, flags, piece words, the slot's name); 48 values were lost, all empty strings, flags or
  re-cased formula names. No book text was added. Command: `python3 artifacts/epic_4/e4.mc/pack_compare.py
  "$CODEX_PACK_A_DIR" v0.1.0 v0.2.0` (output: `artifacts/epic_4/e4.mc/pack_compare.txt`).
- **Named for the lead (not failed):** the card's literal range `v0.1.0..v0.2.0` holds 5 more files, all under the
  Pack A repo's `docs/`, from 2 commits of 2026-12-03 that the Pack A repo's own package merged before D-4 existed.
  They are not D-4 kinds and not E4's writes. The receipt says why the card is `complete` and what the other
  choice was.
- **Found by this card:** 25 of Pack A's 352 text-kept effect entries (22 records) target a value the engine
  computes and stay text because of one extra key (`cap_exception` 12, `when` 11, `regenerates_out_of_combat` 2).
  A character holding one gets a number without that effect, and E6.5's check cannot see it. Card **E4.4** (it
  needs an operator yes only if a record must change, because that means a second release). Three E4 receipts
  listed a gap with no card; every one of the 24 E4 Does-not-cover items now names a card or a reason (the
  receipt). Third firing of that key (`fence-exit` is at 4): card **E0.7** builds the return check.
- **Verified:** Pack A's own suite (`Ran 78 tests`, `OK`) and `pack_check.py` (`OK: 41 kinds, 1622 records`); the 2
  codex test files that read Pack A (`Ran 9 tests`, `OK`); E3.5's Pack A test on the released pack (`11 computed; 0
  errors`, `1 passed`); the quick verify at `7328221276`, local, 4,912 s (`RESULT: PASS`, 41 PASS of 41 stages, 0 `test result: FAILED`
  lines; `artifacts/epic_4/e4.mc/verify_quick.txt`). The full verify was not run: E4 changed one codex test file and
  docs. The identifier and four-check audits over the whole branch diff: the Cycle log row.
- **Corrected:** `content-unit-inventory.md` (the Pack A target was "the same at v0.2.0"; now 41 / 1,622) and
  the R-17 row of `technical-requirements.md` (as widened); the card count in `epic-breakdown.md`'s header (+2 for this card's cards).
- **Retro:** E4 has 8 events (incident 5, correction 3; 5 from E4.1, 3 from this card); 0 deferrals, 0 rework.
  `discovery-noted-without-a-card` is now at 3 in the package and `fence-exit` at 4 (E0.7).
- **Measured timings:** in the receipt, under "For the Run C projection".
- **Sweep:** the lane's build folder `$HOME/cargo-target/stc46-packa` is deleted. The tree and branch are kept:
  lane `packa` has E4.4 left; E7.1 sweeps them.
### E5 (E5.MC, 2026-12-07; base `af90d55f98`)

- **Cards:** epic E5 has 11: 7 complete (E5.1 – E5.6, E5.MC); 4 were discovered by E5.MC and are `todo` (E5.7 –
  E5.10, Run C). Command: the Re-derive awk under `## Summary`. Run B is not closed: E3.MC and E4.MC are open.
- **On `tranche-46` after E5:** the app's pack store (`apps/desktop/src-tauri/src/packs/`: store, GitHub pull, key
  store; 6 commands, 21 tests), the pack screen (Settings, Packs) and the landing screen's Rule packs list; 21
  files, 2,063 added lines under `apps/desktop` (`git diff --stat ed6b3528c7...HEAD -- apps/desktop | tail -1` at
  `d44189ba90`); 3 UI smoke rows that add a pack from a file, read it on the landing screen and remove it.
- **Found and fixed by the merge check:** a pack added or removed in Settings did not show on the landing screen
  until another screen had been opened (E5.6's code comment and receipt said it did). RED and GREEN on the real app:
  `artifacts/epic_5/e5.mc/ui_smoke_results.txt`. Commit `d44189ba90`.
- **Verified:** the full verify once through the door, guest test-01 after a reset, at `af90d55f98`: 53 PASS of 53
  stages, 0 `test result: FAILED` (`root-lib 3284`, `root-full 6969`, `ingest-full 1856`, `desktop 1598`,
  `frontend-test 233/233`, `packs-full` 81 + 54). After the fix and the rebase onto `10357cd8be`: the 10 stages the
  diff reaches, 10 PASS (`desktop 1599`, `packs-full` 83 + 54, `frontend-test 233/233`). The identifier and
  four-check audits over the whole branch diff: every `OK_*`. No key text and no vault path: 0 hits in the Run B
  commits to `af90d55f98`, the E5 receipts and evidence, the retro files and the lane's logs (counts and the two
  planted controls are in the receipt).
- **Not covered, each with its card:** GitHub add with a key on the real screen and a real pull that stores a pack
  (E5.8, after E4.MC); macOS and Windows, and a host with no key service (E5.7); the dead id in the rule-set id
  type (E5.9); the smoke runner's launch failure, 3 firings in Run B (E5.10). The 43 other stages were not repeated
  after the fix (the receipt says why).
- **Retro, Run B so far** (`python3 scripts/retro.py summary --since 2026-12-07T13:23:41Z --json`, taken before
  this card's last rebase): 67 events: verification 35 (fail rate 0.0), incident 19, correction 13. Keys past "more
  than twice": `ui-smoke-cold-build-launch-timeout` 3 (card E5.10); the cargo-limit family 5 under 4 spellings
  (lane `engine`, for E3.MC).
- **For the lead:** the floors `BASELINE_DESKTOP_TESTS` (1578, measured 1599) and `BASELINE_FRONTEND_TEST_FILES`
  (231, measured 233) in `scripts/verify-baselines.env` are stale (token `gate`); the four new cards are in no
  card's `Depends on` and not in `workflow.js`; guest test-01 was full (77G of 77G) and was reset by this card.
  Timings for the Run C projection are in the receipt.

### E3 / Run B (E3.MC, 2026-12-07; base `47aab7f89a`)

- **Cards:** epic E3 has 7 (E3.1 – E3.5, E3.MC, and E3.6 discovered here): 6 complete, E3.6 `todo` (Run C). Run B
  has 19: 19 complete with this card. Commands: the Re-derive awk under `## Summary`; the per-run awk in
  `artifacts/epic_3/E3.MC_cycle_receipt.md`.
- **On `tranche-46` after E3:** the engine crate `formula-sheet`: formulas (parse and compute, a die as print
  text), effects (`add`, `set`, `when`, `cap`, `minimum`; `sum` and `highest`), two-value tracks, worn gear and
  slot containers, and a whole pack's explanation rows `{id, label, value, parts}` (10 files, 2,892 added lines,
  `git diff --stat 031c5084b4...HEAD -- crates/formula-sheet Cargo.lock docs/packs/example_expected_rows.json |
  tail -1`; 55 tests, 54 in the gate and 1 local Pack A test). The app does not call it yet (0 callers outside the
  crate; E6.1).
- **The acceptance holds:** `PASS  packs-full  (codex-pack: 83 passed across 9 suites;formula-sheet: 54 passed
  across 6 suites)`, on guest test-02 and in the full verify. Pack A, local: `11 derived values with a formula; 11
  computed; 0 errors`.
- **Verified:** the full verify at `47aab7f89a` on guest test-01 after a reset: 53 PASS of 53 stages, `RESULT:
  PASS`, 0 `test result: FAILED` lines; `root-lib 3284`, `root-full 6969`, `ingest-full 1856`, `desktop 1598`,
  `slow` 99 + 277, `frontend-test 233/233`, `clippy` 0 warnings. It was run, not taken from E5.MC's, because the
  two trees differ by `crates/codex-pack` (E2.8, E2.9), which the desktop links. The tip then gained E5.MC's 5
  files under `apps/desktop`; E5.MC ran the 10 stages they reach, and E3 has no file there, so nothing was
  repeated. The joined tree's full verify is E6.MC's. Crate clippy and fmt: clean. The pack script tests with
  Pack A: `Ran 40 tests`, `OK`. The identifier and four-check audits over the whole branch diff: every `OK_*`.
- **E2.8, the engine and the checker:** they agree on a die in a `when` (both refuse the planted case). **Found:**
  they do not agree on a die in the five other fields that give a number (an effect's `value`, `cap`, `minimum`;
  a track's `max`; a container's `slots`): the checker passes each, the engine gives an error line and, for the
  track and the container, no row (5 `NO` of 9 planted cases, `artifacts/epic_3/e3.mc/die_probe.tsv`). Pack A has
  none (0 of 117 effect values). Card **E2.10**.
- **Found:** a row's parts do not give its value when an effect's cap or minimum binds, or two sets meet (3 `NO`
  of 3, `artifacts/epic_3/e3.mc/cap_probe.tsv`); the sheet may not derive the missing part (R-7). Card **E3.6**
  (before E6.3 reads the parts).
- **Every E3 "Does not cover" item names a card or a reason:** 36 items in 5 receipts; 2 had neither and are the
  two cards above. The table is in the receipt.
- **Corrected:** the expected-rows path in E3.5's and E6.3's card lines and in the write-scope table (the file is
  `docs/packs/example_expected_rows.json`); the card count in `epic-breakdown.md`'s header (55 when the board had
  56; 66 now).
- **Retro, read by class:** a cargo command started at the 3-cargo limit 5 times in Run B (E3.1, E3.3, E3.4, E3.5,
  E4.1) under 4 different keys, and a test guest was out of disk 3 times under 2 keys; the summary shows no key
  of either class above 2. Guest test-02 stayed full from 14:15Z to 19:49Z: 24 door runs of every package fell to
  this box (29,998 s). Cards **E0.8** (the limit becomes a gate, one key) and **E0.9** (the door resets a full
  guest). Counts and commands: the receipt.
- **Measured timings:** in the receipt, under "For the Run C projection" (full verify 7,165 s with the reset).
- **Sweep:** this card's 3 log files are removed. The lane's build folder `$HOME/cargo-target/stc46-engine` (984M)
  is kept: lane `engine` has E3.6 left. The tree and branch are kept; E7.1 sweeps them.
- **Run B:** all three merge checks are done (E4.MC, E5.MC, this card). 10 cards were discovered for Run C (E0.7,
  E0.8, E0.9, E2.10, E3.6, E4.4, E5.7 – E5.10); none is in another card's `Depends on` yet (the lead's). The Run C
  projection is the lead's (`artifacts/epic_0/run-plan.md` is not edited by this card).

### E6 / Run C (E6.MC, 2026-12-09; base `d4face9b3e`)

- **Cards:** epic E6 has 9: 7 complete (E6.1 – E6.6, E6.MC); **2 were discovered by E6.MC and are `todo`** (E6.7,
  E6.8). Run C: 21 of 23 complete (`awk -F'|' '$10 ~ /^ C *$/ {n++; if ($5 ~ /^ complete *$/) c++; else o=o $2} END{print c" of "n"; open:"o}' kanban.md`
  → `21 of 23; open: E6.7 E6.8`). **Run C is not closed.** It began with 16 cards; 23 is 1.44 of that.
- **On `tranche-46` after E6:** a pack character is made on default screens drawn from the pack's build steps,
  saved (`pack-characters/<id>.json`), shown on a sheet tab by the pack's layout with engine rows only, and printed
  by `pack_print` with the pack's foot line; a Pack A character is pulled, made through 7 of 7 steps and printed by
  a test that fails when its secrets are unset (E6.5).
- **Found by the merge check, two cards:** 5 of the 8 pack character commands registered in `main.rs` are called by
  a screen. `pack_print` is not: the saved screen holds one control, `Close`, so the app a person runs cannot print
  a pack character (Done item 4) → **E6.7**. `pack_load_character` is not, and nothing lists the saved pack
  characters, so a saved one cannot be opened again and R-9's warning row cannot reach a screen → **E6.8**. Both REDs
  were run: `grep -rqs "'pack_print'" apps/desktop/src --include=*.ts --include=*.tsx` → exit 1; the same for
  `'pack_load_character'` → exit 1. E7.1's `Depends on` names both.
- **Found and fixed by the merge check:** `scripts/files_you_own.py` crashed for 3 of 3 argument shapes the Run C
  cards had reported (5 firings under 3 keys). Commit `1ef6c8e958`, with a test that fails on the old code.
- **R-13, verified:** the full verify once through the door on guest test-01 at `d4face9b3e`, 6,414 s:
  **52 PASS, 1 FAIL of 53 stages**. Every stage the three systems own reads as the baseline does (`root-lib 3284`,
  `root-full 6969`, `ingest-full 1856`, `slow` 99 + 277, `corpus-sweep` 0 findings, both sheet-rules checks 0
  refused, `class-census` ids=137 computed=63, clippy 0); `desktop 1608` (baseline 1578), `packs-full` 88 + 64
  (baseline 14). The 30 print goldens: 20 passed + 10 passed, 10 per system, 0 failed. 0 `test result: FAILED`
  lines. The red stage: `frontend-test`, 235/236, one file (`src/characterHub/GearDetail.test.ts`), whose process
  ended at module load before an assertion ran; the file is outside this package's diff; the whole `npm test` again
  on the same guest and tree gave `236/236`, the file alone 40 of 40. 0 files under `data/` or `src/` in the
  package's diff since the baseline.
- **After the last commit:** the 7 stages the fix and the docs reach (`frontend-install`, `frontend-test`, `frontend-typecheck`, `test-inventory`, `name-terms`, `package-name-guard`, `doc-links`), through the door on guest test-02 at `1ef6c8e958` plus the uncommitted docs: 7 PASS of 7, `RESULT: PASS`, `frontend-test (236/236 files)` (`artifacts/epic_6/e6.mc/post_fix_stages.txt`).
- **On the real app (local smoke):** the 5 pack rows 5/5; the three systems' load and print rows 10 of 10 across
  three runs, after two red rows were traced to the card's own run order and to an empty corpus folder beside the
  dev binary (green with `CODEX_REPO_ROOT` set; the Pathfinder PDF saved, 4 pages, 4 footer lines).
- **The return check on 21 receipts** (`artifacts/epic_6/e6.mc/return_check.txt`): with each receipt's own Base
  SHA, 4 `OK` and 17 refused, 12 of the 17 only for other lanes' files in the range; per commit of the card's own,
  14 `OK` of 21. Standing refusals: E0.8 (4 files of its Write scope not on its list; no card named), E0.9 (no card
  named), E2.10 (3 named paths the listing did not print before E0.10), E5.6 (Run B: no SHA, no list, 4 items with
  no card, 6 files). E5.8's row had no SHA; it has one now.
- **Retro, Run C** (`python3 scripts/retro.py summary --since 2026-12-07T17:10:44-05:00 --json`): 50 events:
  verification 21, incident 20, correction 6, rework 3. Keys past "more than twice": the listing crash 5 under 3
  spellings (fixed here); `fence-exit` 9 under 3 spellings (each named in its receipt; the return check is the
  non-zero-exit control; nothing more is built). `cargo-limit`: 0 firings since E0.8's control.
  `ui-smoke-cold-build-launch-timeout`: 0 since E5.10.
- **For the lead:** `workflow.js` and `reds.json` need E6.7 and E6.8; the Run C report and the Run D estimate are
  the lead's (timings are in the receipt); `frontend-test-unsettled-top-level-await` fired once and has no
  mechanism yet; a dev build in a tree with no corpus bundle reads an empty corpus unless `CODEX_REPO_ROOT` is set
  (`ui-smoke-empty-corpus-beside-dev-binary`); lane `character` keeps its tree and its build folder for the two
  cards.

## Open blockers

- **CLEARED 2026-12-07 by E4.4 (run `rC2`): (i) written as a rules 1.0 `add` in Pack A `effects` (1 record), (ii) and (iii) kept text as "in reach, kept text: a play-time condition the engine does not compute"; Pack A `pack-rules-1` `8a31c1ad2e52`, release `v0.2.1` with one `.codexpack` asset; E4.4 is `complete`.** Was: **RULED 2026-12-07 by the operator: (a), see `## Operator replies`; E4.4 runs again in run `rC2`.** Was: **OPEN — E4.4 (2026-12-07, run `rC`) — 3 of the 25 text-kept effects that target an engine value are in reach at creation; a Pack A record change needs a second release D-4 does not name (operator).**
  Sorted by `python3 -I artifacts/epic_4/e4.4/sort_text_kept.py <Pack A dir>` (output `e4.4/sort_text_kept.txt`; Pack A
  `v0.2.0` `9714c6ed2af1`, read only, nothing written). **Out of reach at creation, 22 of 25** (D-14; the 7 steps give 1
  constellation point and archetype level 1): `constellation_node` `cap`+`cap_exception` 12 and `regenerates_out_of_combat`
  1 (not on step 3's 1-point pick list); `feature` `when` 3 and `mutation` `cap`+`when` 3, `when` 2 (level 2 to 4);
  `action` `when` 1 (no record and no step names it). **In reach, 3 of 25:** (i) `constellation_node`
  `regenerates_out_of_combat` 1 — named on step 3's pick list; its add is a plain number on an engine value, so rules 1.0
  can hold it as an `add`; (ii) `feature` `when` 1 — a level-1 feature of an archetype on step 3's pick list; its `when`
  is prose (no comparison, no value name), not a formula the grammar reads; (iii) `action` `value_text`+`when` 1 — printed
  on every sheet by a `sheet_field`; no number and a prose `when`. 22 + 3 = 25. Tried: the full reach walk (pick lists,
  sheet fields, archetype feature lists, levels, every string pointer in the pack); no build choice at creation removes
  (i)–(iii). **Needed, one ruling:** (a) **widen D-4** to let lane `packa` write (i) as a rules 1.0 `add` in `effects`
  (1 record; the regeneration stays text) and release **`v0.2.1`** with one `.codexpack` asset, named in `kanban.md` for
  E6.5; and rule that (ii) and (iii) stay text as a third outcome, "in reach, kept text: a play-time condition the
  engine does not compute" (2 entries, no record change; print the rule, do not simulate play); or (b) accept all 3 as
  that third outcome, no record change and no release (then (i)'s +1 is not on the engine row E6.5 checks); or (c) the
  operator's own. Lead default proposed: (a). Receipt: `artifacts/epic_4/E4.4_cycle_receipt.md`.
- **CLEARED 2026-12-07 by E3.5 attempt 3 (run `rB3`): on Pack A `5dd72b0fc782` the ignored test prints `Pack A: 11 derived values with a formula; 11 computed; 0 errors`, `1 passed`; E3.5 is `complete`.** Was: **LEAD RULING 2026-12-07 on E3.5: (a).** E4.1 is added to E3.5's `Depends on` in `kanban.md`; E3.5 stays `partial` and is dispatched again in a new run after E4.1 is `complete`. E3.MC waits with it. This entry stays open until then.
- **CLEARED 2026-12-07 by E3.5 attempt 3 (see the entry above).** Was: **E3.5 (2026-12-07) — Pack A's formulas wait for E4.1; a sequencing ruling is needed (lead).** The engine half is
  done: the example character gives its 9 rows. Pack A's half (13 derived values with a formula compute for a sample
  build) gives **3 of 13** on Pack A `a64b8fd02f`: the other 10 read names Pack A does not define yet (14 name uses),
  which is E4.1's work (fields to rules 1.0; lane `packa`, `todo`). The checker agrees: `codex-pack-check
  "$CODEX_PACK_A_DIR/src"` gives 14 "is no known value" lines on 10 `derived_value.json` records. E3.5 cannot write in
  Pack A (D-4: lane `packa` only). **Needed, one of:** (a) add E4.1 to E3.5's `Depends on` and re-run, after E4.1,
  `cargo test --locked -p formula-sheet --test rows rows_pack_a -- --ignored` (local, `CODEX_PACK_A_DIR` set); or
  (b) move that re-run into E4.MC. Tried: the sample build sets every ability and the by_choice pick; no build choice
  can give a name the pack does not define. Receipt: `artifacts/epic_3/E3.5_cycle_receipt.md`.
  **Attempt 2 (2026-12-07, re-dispatch) — still blocked, no ruling yet:** E4.1 is still `todo` and Pack A
  `pack-rules-1` is still at `a64b8fd02f`; the ignored test again prints 3 computed, 10 errors. The engine suites,
  re-run after the rebase onto E5.2, pass (54 passed across 6 suites). The ruling (a) or (b) above is still needed.

- **CLEARED 2026-12-07 by E4.1 attempt 2 (run `rB3`): Pack A `pack-rules-1` `5dd72b0fc782`; `codex-pack-check src` prints 0 `derived_value.json` lines and 105 errors, all `sheet_field.json` (E4.2's layout). RULED 2026-12-07 by the operator: (a), see `## Operator replies`.** Was: **E4.1 (2026-12-07) — Pack A's derived values read names rules 1.0 cannot resolve without a record D-4 forbids;
  an operator ruling is needed** (`risks-and-open-questions.md §3`, "Pack A cannot meet the rules without a change
  outside D-4"). After the D-4 rename (Pack A `pack-rules-1` `a64b8fd02f50`), `codex-pack-check src` in the Pack A
  checkout prints 120 errors: 105 in `sheet_field.json` (the layout, E4.2's), 1 web-address line (a checker
  defect, discovered card E2.9), and **14 lines in 10 of the 14 `derived_value` records**: `threat_level` 7 lines
  (4 records; the character's threat level, which Pack A sets in a creation step's `sets` block, not in any
  record); `armor.<field>` 3 lines (3 records; worn armor, but Pack A's armor is its own kind with no
  `slot_container` record and no `slot`/`values`); 4 context names in 3 records (a value read at the time of a
  roll or per skill). Counts: `awk -F: '$1=="derived_value.json"' <checker output> | awk 'END{print NR}'` → 14.
  This blocks E4.1's acceptance and E3.5's "Pack A's 13 formulas compute" (3 of 13 can compute today).
  **Ruling needed, one of:** (a) widen D-4 for E4.1: Pack A may add the records that name these values (a
  `derived_value` or `track` for the threat level set at creation; one `slot_container` for worn armor with Pack A's
  armor given `slot` and `values`), and the 4 context names become text-only; (b) a rules 1.0 minor (E1 and E2
  lanes): a value a creation step sets, and worn-gear reads from a kind that names its slot; Pack A then renames
  to it; (c) accept: the 10 records go `text_only` (their formula kept as `formula_draft0`), and E3.5's figure
  becomes 3 of 13. Tried: every rename D-4 allows (ability and derived-value names, `by_choice` for the per-archetype
  formula); the map is `rules-1.0-map.json` in the Pack A repo. This is the same root cause as the E3.5 blocker
  above (its 3 of 13 on `a64b8fd02f` matches): one ruling here clears both.

- **CLEARED 2026-12-06 by the operator's answer (accept) and by E2.7, see `## Operator replies`.** Was: **E1.MC (2026-12-06) — a guarded word in a pushed commit, again; an operator history decision is needed**
  (`risks-and-open-questions.md §3`, first row). Commit `bcc55d4581` (E1.7) on `origin/tranche-46` added
  `artifacts/epic_1/e1.7/red.txt`, whose line 9 is a failed assertion that printed the whole repo README: 4 hits
  (2 hashes), 0 key shapes. The README on `origin/develop` holds the same 4
  (`git show origin/develop:README.md | python3 scripts/name_term_guard.py --scan-stdin --plain` → 4 hits). Shown by
  `git log -p 66b71cbd2c..origin/tranche-46 | python3 scripts/name_term_guard.py --scan-stdin --token-shapes`
  (exit 1, 4 hits). E1.MC redacted the line at the tip; the commit stays in history. The 2026-12-06 ruling (a) named
  `66b71cbd2c` only. **Ruling needed, one of:** (a) accept as before (the copy repeats text the public repo holds);
  G-K's command then leaves out `bcc55d4581` too; (b) rewrite `tranche-46` to drop the line from `bcc55d4581`
  (a force-push by the operator or the lead; the two lane trees past it re-base). Tried: the tip redaction (done);
  a card may not force-push. **Also holding E1.MC, no ruling needed:** card E2.7 (15 doc rules the checker lets
  through). E1.MC's row goes to `complete` when the ruling is given and E2.7 is complete with the probe at 0 `NO`.

- **CLEARED 2026-12-06 by operator ruling (a), see `## Operator replies`.** Was: **E0.MC (2026-12-06) — a guarded word in a pushed commit; an operator history decision is needed**
  (`risks-and-open-questions.md §3`, first row). Commit `66b71cbd2c` on `origin/tranche-46` added 6 lines (7 hits)
  to `artifacts/cycle_0/c1/files_you_own.txt`: copies of existing repo paths that hold a guarded word. E0.MC
  redacted the lines at the tip; the commit stays in history. Shown by:
  `git log -p origin/develop..origin/tranche-46 | python3 scripts/name_term_guard.py --scan-stdin --token-shapes`
  (exit 1, 7 hits, 0 token shapes). **Ruling needed, one of:** (a) accept, since the public repo already holds those
  paths (`decisions.md §1.2`, "history stays"), and merge the Run 0 PR as planned; (b) squash the Run 0 PR and
  re-cut `tranche-46` from `develop`; (c) rewrite `tranche-46` (a force-push; every lane re-bases). This holds the
  Run 0 PR and everything after it. Tried: the tip redaction (done); a card may not force-push.
| E0.7 | 2026-12-07 | complete | `5fb77daf97`; scripts/receipt_return_check.py + 6 tests OK; name-terms PASS; push-guard scan 0 hits; quick verify 29 PASS 0 FAIL (timed out in declared-pi-audit) | `artifacts/epic_0/E0.7_cycle_receipt.md` |
| E0.8 | 2026-12-07 | complete | (this commit); scripts/tests/test_cargo_slot_gate.py 5 tests OK; compile-cache test 6 OK | `artifacts/epic_0/E0.8_cycle_receipt.md` |
| E0.9 | 2026-12-07 | complete | (this commit); scripts/tests/test_run_tests.py 12 tests OK (3 new); name-terms PASS; inventory check ok | `artifacts/epic_0/E0.9_cycle_receipt.md` |
| E5.7 | 2026-12-07 | complete | `6a0c49dafb` `f4fb68c591` `634157bc06`; run 47944925437: ubuntu, macos, windows each `27 passed; 0 failed`; no-key-service test answers < 5 s (mutation-proved); desktop full 1605 passed 0 failed; floors desktop 1605, frontend 233; quick verify 41 PASS; discovered E5.11 | `artifacts/epic_5/E5.7_cycle_receipt.md` |
| E5.8 | 2026-12-07 Run C | complete | (this commit); no code change (no defect); real screen, keyed Add from GitHub -> `Added <pack name> 0.2.1`, `From GitHub`, `Ready`; landing lists it; Remove off both; keyless add -> `the key does not open this repo`; `real_pull_of_a_private_pack_repo` 1 passed (1 pack stored, offered), local; no Pack A key left in a key store; audits after the local commit: OK_NO_BUNDLE_TAGS; OK_NO_TOKENS · OK_NO_NOOP_HANDLERS · OK_NO_MOCK_LEAKS · OK_NO_WOULD_STRINGS; `name-terms` PASS; push-guard scan exit 0 | `artifacts/epic_5/E5.8_cycle_receipt.md` |
| E5.9 | 2026-12-07 Run C | complete | (this commit); `RuleSetId` derived from `RULE_SETS`, union line deleted; awk 1 -> 0 lines; typecheck clean; frontend 234/234 files | `artifacts/epic_5/E5.9_cycle_receipt.md` |
| E3.7 | 2026-12-09 Run C | complete | `1b96d935ad`; 5 cases added to `tests/rows.rs` (cap+minimum both bind, `when` off, `highest`, equal sets, formula bound), `rows_` 20 passed 0 failed; packs-full formula-sheet 64 passed; no defect in rows.rs | `artifacts/epic_3/E3.7_cycle_receipt.md` |
| E5.10 | 2026-12-09 Run C | complete | `86c0d7c8ee` (driver: environ read whole, no SIGPIPE miss; state file at tauri start, stop kills every descendant); stand-in test RED `launch declared a live app dead` -> `all assertions passed` (local); landing-render 3 of 3 exit 0 after `touch main.rs`, 0 codex-desktop after each; quick verify 44 PASS (test-02); frontend 235/235 (test-01); audits OK_NO_BUNDLE_TAGS; OK_NO_TOKENS · OK_NO_NOOP_HANDLERS · OK_NO_MOCK_LEAKS · OK_NO_WOULD_STRINGS; name-terms PASS; push-guard exit 0; fence exit 1 new test file | `artifacts/epic_5/E5.10_cycle_receipt.md` |
| E5.11 | 2026-12-09 Run C | complete | `35cb05fa2f`; `symlink` helper cfg'd (unix, windows); workflow drops `--bin codex-desktop`; run 48299122656 (no PR): ubuntu, windows, macos each 28 passed 0 failed; `packaged_resources` 3 passed local; clippy clean; audits OK; name-terms PASS; push-guard exit 0 | `artifacts/epic_5/E5.11_cycle_receipt.md` |
| E6.2 | 2026-12-09 Run C | complete | `b73ddbec8f` + `e6a860a8b3`; `apps/desktop/src/packs/build/` (6 pieces, step screen, build flow) + `pack_build_steps`; Rust RED `E0425 build_steps` -> `29 passed` (test-01); smoke 1/1 green (local, the example character through both steps, saved); desktop full 1607 passed 0 failed (test-01); frontend 236/236 (local); audits OK_NO_BUNDLE_TAGS; OK_NO_TOKENS · OK_NO_NOOP_HANDLERS · OK_NO_MOCK_LEAKS · OK_NO_WOULD_STRINGS; name-terms PASS; push-guard exit 0; fence exit 4 new files of the card folder | `artifacts/epic_6/E6.2_cycle_receipt.md` |
| E6.6 | 2026-12-09 Run C | complete | `b9f49ef1b0`; `pack_sheet_inputs` (the layout as the print reads it, the records its list and rule_text pieces name) + the Sheet section on the saved pack character screen; Rust RED `E0425 sheet_inputs` -> `30 passed` (test-01); smoke `pack-sheet-tab-shows-example-character-rows-and-parts` 1/1 green (local; `Stamina 4`, part `(Grit + Wits) / 2, round up: 4`); desktop full 1608 passed 0 failed (test-01); frontend 236/236 (local); clippy clean; audits OK_NO_BUNDLE_TAGS; OK_NO_TOKENS; OK_NO_NOOP_HANDLERS; OK_NO_MOCK_LEAKS; OK_NO_WOULD_STRINGS; name-terms PASS; push-guard 0 hits |
| E0.10 | 2026-12-09 Run C | complete | `ef03eb864b`; `files_you_own.py` prints each existing path argument first under `named (N)`; 2 tests added (named-path card passes, one more unnamed file refused), `Ran 14 tests` OK incl. E0.7's six; E2.10's own commit still prints 3 REFUSED (its stored list predates the fix) | `artifacts/epic_0/E0.10_cycle_receipt.md` |
| E6.5 | 2026-12-09 Run C | complete | `d1d312f143`; `pack_a_character_made_through_every_step_prints_only_engine_row_numbers` (ignored in a plain run, run by name) + `pack-a-tests.yml` called by `pr-tests.yml` job `pack-a` with the two secrets; RED `grep PACK_A_TOKEN` exit 1, secrets unset `0 passed; 1 failed`; GREEN local `1 passed`, CI run 48313450689 `1 passed`; 2 mutations caught; worn slot: 0 of 7 pick lists, 0 of 131 slotted records priced; floors 1608 / 236; verify --quick 44 PASS (test-01); audits clean | `artifacts/epic_6/E6.5_cycle_receipt.md` |
| E6.7 | 2026-12-09 Run C | complete | `bd783a23b3`; `PackPrintControls` (paper, Save PDF, Print) on the saved pack character screen, `packPrint` -> `pack_print`; RED grep exit 1 and `packPrint.test.ts` `0/1 test files passed` -> `2/2`; smoke `pack-print-example-character-save-pdf` 1/1 green (local; 39259-byte 2-page PDF, foot line with maker and licence on 2 of 2 pages); frontend 237/237 (local); R-7 OK_NO_DERIVED_NUMBERS; audits OK_NO_BUNDLE_TAGS; OK_NO_TOKENS; OK_NO_NOOP_HANDLERS; OK_NO_MOCK_LEAKS; OK_NO_WOULD_STRINGS; name-terms PASS; push-guard 0 hits; fence exit 1 (the new test) | `artifacts/epic_6/E6.7_cycle_receipt.md` |
| E6.8 | 2026-12-09 Run C | complete | `0837bf9f6f`; `pack_list_characters` (id, the label the print uses, saved pack version, save time) + the Saved characters list on the pack's build screen; Open through `pack_load_character` onto the saved screen (sheet, print controls, warning rows); Rust RED `E0425 list_characters` -> `9 passed` (test-02); frontend RED `no export named 'PackSavedScreen'` -> passed; smoke `pack-reopen-example-character-from-the-list` 2/2 green with E6.7's row (local; `Stamina 4`, part `(Grit + Wits) / 2, round up: 4` after reopen; Save PDF from the reopened screen 39259 bytes, 2 pages); desktop full 1609 passed 0 failed (test-02); frontend 238/238 (local); audits OK_NO_BUNDLE_TAGS; OK_NO_TOKENS · OK_NO_NOOP_HANDLERS · OK_NO_MOCK_LEAKS · OK_NO_WOULD_STRINGS; OK_NO_DERIVED_NUMBERS; `pack_compute` stays registered, 0 callers (reason in the receipt); Run C 23 of 23 by the board | `artifacts/epic_6/E6.8_cycle_receipt.md` |
