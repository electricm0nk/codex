---
canonical: true
bundle_id: STC-47
slug: pcgen-import
canonical_branch: tranche-47
target_version: 0.47.0
date: 2026-12-06
status: launched
---

# STC-47 Progress

## Summary

| Epic | Cards | Complete | Status |
|---|---|---|---|
| C package and chores | 2 | 2 | complete |
| E0 instruments | 6 | 6 | complete |
| E4 the import | 36 | 36 | complete; 19 of them moved to STC-48 (14 with rows, 5 run gaps R10) and E4.MC with its moved clauses (decisions §7.15) |
| E5 monster classes | 5 | 5 | complete |
| E6 Starfinder picks | 4 | 4 | complete |
| E7 closure | 6 | 6 | E7.1 to E7.6 complete (E7.1 with the release check and UI smoke rows moved to STC-48 R10, decisions §7.16) |
| Total | 59 | 59 | Runs A to C closed 2026-12-13 (decisions §7.13 to §7.15); Run D: E7.1 to E7.6 complete 2026-12-13/14 |

Card counts come from `kanban.md`. Run this in the package folder: `awk -F'|' '$2 ~ /^ (C|E)[0-9]/ {gsub(/ /,"",$2); split($2,a,"."); g=(a[1] ~ /^C/)?"C":a[1]; n[g]++; if ($5 ~ /^ complete *$/) c[g]++; if ($12 ~ /moved to STC-48/) m[g]++} END {for (e in n) print e, n[e], c[e]+0, m[e]+0}' kanban.md | sort`. On 2026-12-13 it prints C 2 2 0, E0 6 6 0, E4 36 36 20, E5 5 5 0, E6 4 4 0, E7 6 0 0 (59 cards, 53 complete, 20 receipt cells that say moved: the 19 moved cards and E4.MC). The board check `python3 -I artifacts/cycle_0/gen_workflow.py --rows < kanban.md` prints rowCount 59.

## Run handle

OPERATOR GO: 2026-12-06
STC-46 SHARED LIST: 20e3962f846d3b31c4927692fcd1a77dc9eb43cc

The STC-46 lead added both entries and the pointer rule on 2026-12-06 (`origin/tranche-46`, `../stc-46-rule-packs/epic-breakdown.md` §0, paragraph "Added 2026-12-06"); the lead verified it with `git merge-base --is-ancestor 20e3962f84 origin/tranche-46` (exit 0).

(The lead writes the Workflow run id and `artifacts/cycle_0/workflow.js` here the moment each run starts. A run
with parallel lanes is never resumed; a new run starts with `START=<card>`.)

| Run | Started | Script | Cards | Workflow run id |
|---|---|---|---|---|
| A1 | 2026-12-06 | `artifacts/cycle_0/workflow.js` | C1, E0.1, E0.2, E0.4, E0.3, E0.P, E0.MC (7) | `wf_31bfee4f-aa0` |
| A2 | 2026-12-07 | `artifacts/cycle_0/workflow.js` | the same 7; resend with the lead's notes (D-26 to D-30) | `wf_89e347b7-457` |
| A3 | 2026-12-07 | `artifacts/cycle_0/workflow.js` | E0.1, E0.4, E0.3, E0.P, E0.MC (5); resend with the lead's notes (D-31) | `wf_6db2d69e-93a` (stopped in 7 s: the board reader returned 0 rows; the board file holds 58), then `wf_7ad8a5b5-89e` (stopped the same way: C1's close had written a commit id in the Plan column of its board row; fixed in `6b9a7775f9`) |
| A4 | 2026-12-07 | `artifacts/cycle_0/workflow.js` | E0.1, E0.4, E0.3, E0.P, E0.MC (5) | `wf_8bf50070-c41` |
| A5 | 2026-12-07 | `artifacts/cycle_0/workflow.js` | E0.P, E0.MC (2) | `wf_5e9eb535-27b` |
| B1 | 2026-12-07 | `artifacts/cycle_0/workflow.js` | the 25 cards of Run B; note file `artifacts/cycle_0/lead-note-run-b.md`; 25 RED checks non-zero (`python3 -I artifacts/cycle_0/run_reds.py <the 25 ids>`) | `wf_1278a235-7b5` (the lead stopped it on 2026-12-07 at the operator's order; see `## Pause`) |
| B2 | 2026-12-09 | `artifacts/cycle_0/workflow.js` | the 20 open cards of Run B (the operator: "resume stc-47"); 7 continue from their card branches (`## Pause`); E4.13n3's RED is now "its commits are not on `tranche-47`" (its old RED exits 0 after E4.13a's fold) | `wf_29801b12-4a7` |
| B3 | 2026-12-09 | `artifacts/cycle_0/workflow.js` | E4.1, E4.2, E4.7, E4.13n3, E6.4a (5): the cards that stopped in B2 on a ruling, sent again with Q-6 and D-33 to D-36. It runs beside B2; the lock folders keep one writer per lane and per token | `wf_6c26604f-ea9` |
| B4 | 2026-12-09 | `artifacts/cycle_0/workflow.js` | E4.7, E4.13n2, E4.13n4, E5.1, E5.2, E5.3, E5.4, E5.MC, E4.8, E4.11 (10): the cards run B2 left that do not wait on E4.2 or E6.4a. Run B2 ended with 1 card complete (E6.4b); run B3 closed E4.13n3 and E4.1 (D-37). New rulings D-37 to D-39 | `wf_c3123e46-675` (B2 was `wf_29801b12-4a7`, ended) |
| B5 | 2026-12-10 | `artifacts/cycle_0/workflow.js` | E4.2, E4.7, E4.4, E4.5, E4.6, E4.8, E4.11, E4.12, E6.MC (9). Run B3 ended: E6.4a, E4.13n3 and E4.1 complete; E4.2 stopped at close on a stale verify; E4.7 stopped in B4's fix on a build slot of the other run. B5 runs beside B4 (E5.1 to E5.MC, E4.13n2, E4.13n4) | `wf_3550d488-e67` (B3 was `wf_6c26604f-ea9`, ended) |
| scan | 2026-12-10 | inline script | Runs B4 and B5 STOPPED by the lead at the operator's order (decisions.md §7.10). Board 18 of 58. A read-only scan for generic fixes runs; no card is dispatched until the operator has seen its plan | `wf_fab10cba-c12` |
| batch 1 | 2026-12-10 | inline script (session folder `workflows/scripts/stc47-batch-1-wf_6e73df22-479.js`) | The scan returned (`artifacts/batch_1/plan.md`); the operator answered its 3 questions (decisions.md §7.11). Batch 1: base branch `stc47/batch1` (the 4 built branches merged), the row-id contract, 9 packets by file (A1, A2, A3, B1, C, D, G, E, F) proven by unit tests, ONE integration with one full run, a review and a triage. It does not push `tranche-47`; the lead merges after the triage | `wf_6e73df22-479` |
| batch 1 result | 2026-12-11 | — | Batch 1 ended. Branch `stc47/batch1` at `0f53bbbb23` (not merged to `tranche-47`: the full run is red). Difference rows 10298 -> 2290 (`awk 'NR>1&&NF'` on the two lists; the table check prints `2290 rows, 50 mechanisms, 17 cards: OK`). One full run: 53 stages, 46 passed, 7 failed; 193 failed test lines = 130 pins that moved as meant + 63 defects (`artifacts/batch_1/triage-run-1.md` §1). Review: 13 findings, 3 high (`review-run-1.md`). Batch 2 = the triage's work list §4 | — |
| batch 2 | 2026-12-11 | inline script (session folder `workflows/scripts/stc47-batch-2-wf_d23eefb9-6e2.js`) | On `stc47/batch1`: 8 packets by file (R1 to R8, the triage's §4), one read of the causes nobody owns, a middle merge, the monster and drone chain (E5.2, E5.3, E5.4, E4.13l1, E4.13l2) in one tree, re-pins and generated files, ONE full run, a review and a triage. It does not push `tranche-47` | `wf_d23eefb9-6e2` |
| batch 2 result | 2026-12-11 | — | On `stc47/batch1` at `eb1d69d4d8`. Rows 2290 -> 1217 (`awk -F'\t' '!/^#/&&!/^mechanism/{b+=$2;a+=$3} END{print b,a}' artifacts/batch_2/after-run-2-mechanism-counts.tsv` on that branch). Full run 2: 39 failed test lines = 32 moved pins + 7 defect lines from 3 causes, plus the clippy stage; one full run took 25624 s on this box. All 8 packets and 2 chain steps partial; E5.2, E5.3, E5.4 complete in the chain. Board stays 18 of 58. Triage: `artifacts/batch_2/triage-run-2.md`; review: `artifacts/batch_2/review-run-2.md` (9 new findings, 0 high). Lead rulings D-41 to D-44 | `wf_d23eefb9-6e2` |
| batch 3 | 2026-12-11 | inline script (session folder `workflows/scripts/stc47-batch-3-wf_cd49d65b-832.js`) | On `stc47/batch1`: 7 packets by file (P1 to P7, `artifacts/batch_2/triage-run-2.md` §4) with the review's findings, one read of the unread causes, a middle merge, one serial chain (creature race, E4.4, E4.5 + E4.6, E4.12 + E4.13n4, E4.11 + E5.1), re-pins and generated files, ONE full run through the test door with no guest override, a pin-only close-out that runs again only the failed stages, a review and a triage. It does not push `tranche-47` | `wf_cd49d65b-832` |
| batch 3 result | 2026-12-12 | — | On `stc47/batch1` at `04700a151b`. Rows 1217 -> 686 (`awk -F'\t' '!/^#/&&!/^mechanism/{b+=$2;a+=$3} END{print b,a}' artifacts/batch_3/after-run-3-mechanism-counts.tsv` on that branch). Full run 3 ran on guest `test-01` in 20229 s (`artifacts/batch_3/integration-report-3.md` §2 on that branch): 48 of 53 stages passed. After the pin-only close-out: 8 failed lines, 7 tests, plus 2 not reached; 0 are moved pins (`artifacts/batch_3/closeout-run-3.md` §3, `triage-run-3.md` §1). Review: 4 high findings, R3-1, R3-5, R3-6, R3-7 (`review-run-3.md`). No card closed; not merged into `tranche-47`. Lead rulings D-45 to D-50 |
| batch 4 | 2026-12-12 | inline script (session folder `workflows/scripts/stc47-batch-4-wf_4ecdd9e4-cf8.js`) | On `stc47/batch1`: 8 packets by file (`artifacts/batch_3/triage-run-3.md` §4, Q1 to Q6 and Q8, with Q3 split in two) with the review's findings; the middle merge (it also merges `tranche-47`); the creature-race chain (Q7); re-pins; ONE full run through the door; a pin-only close-out; review and triage |
| operator ruling | 2026-12-12 | — | Batch 5 moves to STC-48 (`decisions.md` §7.13). Batch 4 is the last batch here. STC-47 closes on a green suite; the rows left become STC-48 cards. STC-48 and STC-49 start after card E7.6 |
| batch 4 result | 2026-12-13 | — | On `stc47/batch1` at `2373ca0e61`. Rows 686 -> 504 (`awk -F'\t' '!/^#/&&!/^mechanism/{b+=$2;a+=$3} END{print b,a}' artifacts/batch_4/after-run-4-mechanism-counts.tsv` on that branch). Full run 4: 51 of 53 stages passed; after the close-out 52 of 53; 1 test red (`artifacts/batch_4/closeout-run-4.md` §3 and §4). 84 of the 504 rows are new from one cause, a second load figure (`triage-run-4.md` §2.2). Review: 3 high findings, R4-1 to R4-3 (`review-run-4.md`). No card closed. Lead rulings D-51 to D-53 |
| tail | 2026-12-13 | inline script (session folder `workflows/scripts/stc47-tail-wf_4e2ab859-e4e.js`) | The fix-only tail of STC-47 (`triage-run-4.md` §4.1): the red test (D-51), the three high findings (D-53), the two checks that exit 1 (D-52), then ONE full run, a close-out, the UI smoke rows, and the list for STC-48 |
| operator ruling | 2026-12-13 | — | All remaining issues may move to STC-48 (`decisions.md` §7.14). No more fix pass here; only a failure that stops the merge or the build is fixed. The closing documents are drafted while the tail's full run goes |
| operator ruling | 2026-12-13 | — | The release check is stopped (`decisions.md` §7.16): 40 stages passed, 0 failed, stopped in its slow stage; it and the three UI smoke rows move to STC-48 R10. E7.1 closes; E7.4 (the graph) runs after the merge in a docs pull request |
| closing run handle | 2026-12-14 | — | PR 448 (tranche-47 into develop) merged as b11a3ce329 after 11 checks passed; publish-tester-release.yml run 49177883559 at that commit: success on linux and macos, windows skipped (develop builds it on test and main only). Graphify ran at b11a3ce329 (exit 0, 1396.6 s). E7.6: tranche-48 head a4fc9e7994 and tranche-49 head 84b5585020, local only. The after-merge docs PR carries this row. Not done here: release check and UI smoke rows (STC-48 R10) |

## Pause (2026-12-07, operator's order)

The operator: "find a good place to you to stop and then pause this effort. i want to leave the remaining quota for
the STC-46 agent. We can start it back up again on Wednesday morning after our quota resets." Wednesday is 2026-12-09.

- **Stopped:** run B1 (`wf_1278a235-7b5`), by the lead. No STC-47 agent runs. The lock folder is empty.
- **Board:** 13 of 58 `complete` (the board check command of `workflow-instruction.md`; Run A's 8, and E4.3, E4.9,
  E4.10, E6.5, E4.13a of Run B). 20 Run B cards are open.
- **Work kept on card branches, not merged** (`git rev-list --count origin/tranche-47..origin/stc47/<id>`):
  `e4.1` 6 commits, `e4.13n3` 5, `e4.2` 3, `e4.7` 3, `e6.4a` 2, `e6.4b` 8, and `e5.1` 1.
- **E5.1 was stopped in its build.** Its tree held 60,212 changed files (`git diff --shortstat` in the lane tree).
  The lead saved them as one commit, `329b26ead3`, on `origin/stc47/e5.1`. It is not verified and not for merge as
  it is; the resend continues from it or starts again.
- **To start again:** run the RED checks of the 20 open cards (`python3 -I artifacts/cycle_0/run_reds.py <ids>`),
  then send run B2 with `only` = the 20 open ids, the note file `artifacts/cycle_0/lead-note-run-b.md`, and a note
  per card that names its branch above ("continue from `origin/stc47/<id>`"). No new question to the operator
  (the standing order in `## Operator replies`).

## Dispatch log

(One row per dispatched card: card, time, the RED command, its exit code and failing line.)

## Cycle log

| Card | Date | Status | SHA | Receipt |
|---|---|---|---|---|
| (authoring) | 2026-12-06 | package authored; not launched | — | — |
| run A1 | 2026-12-07 | 0 of 7 complete: C1, E0.1, E0.2, E0.4 partial (a fix declined a point: D-26 to D-30); E0.3, E0.P, E0.MC declined (dependency) | — | work on `origin/stc47/c1`, `e0.1`, `e0.2`, `e0.4` |
| run A2 | 2026-12-07 | 2 of 7 complete: C1, E0.2. All 4 built cards passed both refuters (0 points). E0.1 and E0.4 stopped in the close step (D-31); E0.4's code and fold are on `tranche-47` (`f23a6aac18`, count 10993) | — | `wf_89e347b7-457` |
| C0 | 2026-12-06 | complete | c9ce064893 | `artifacts/cycle_0/C0_cycle_receipt.md` |
| E0.1 | 2026-12-07 | complete | 416a2db08f | `artifacts/epic_0/E0.1_cycle_receipt.md` |
| E0.4 | 2026-12-07 | complete | f23a6aac18 | `artifacts/epic_0/E0.4_cycle_receipt.md` |
| C1 | 2026-12-07 | complete | 4cc84056f2 | `artifacts/cycle_0/C1_cycle_receipt.md` |
| E0.2 | 2026-12-07 | complete | 5918e3bdf2 | `artifacts/epic_0/E0.2_cycle_receipt.md` |
| E0.3 | 2026-12-07 | complete | f1332c09f4 | `artifacts/epic_0/E0.3_cycle_receipt.md` |
| E0.P | 2026-12-07 | complete | e12b915ef6 | `artifacts/epic_0/E0.P_cycle_receipt.md` |
| E0.MC | 2026-12-07 | complete (the lead closed it after ruling D-32; the acceptance chain prints `E0_MC_OK` at `9d32fe0605`) | dc730155bf | `artifacts/epic_0/E0.MC_cycle_receipt.md` |
| E4.9 | 2026-12-07 | complete (Run B1 close; build `de628ae417`, fold `9ebfdee20e`; both refuters `refuted: false`) | de628ae417 | `artifacts/epic_4/E4.9_cycle_receipt.md` |
| E4.3 | 2026-12-07 | complete (Run B1 close; build `62b0ea7133`, rebased from `84ff6e3ed1`; both refuters `refuted: false`, 0 points; no fold token) | 62b0ea7133 | `artifacts/epic_4/E4.3_cycle_receipt.md` |
| E6.5 | 2026-12-07 | complete (Run B1 close; build `5f9f2b75c1` on `tranche-47`, fold `53bf96fe96`; both refuters `refuted: false`, 0 points) | 5f9f2b75c1 | `artifacts/epic_6/E6.5_cycle_receipt.md` |
| E4.10 | 2026-12-07 | complete (Run B1 close; build `50aa4deb8c`, fix `cfd845ff4a` and later, rebased to `7da9ca6a6a`; both refuters `refuted: false` at round 3; no fold token) | 7da9ca6a6a | `artifacts/epic_4/E4.10_cycle_receipt.md` |
| E6.4b | 2026-12-09 | complete (Run B2 close; the card was merged to tranche-47 in Run B1 under new SHAs, the kanban row was still todo; fold strike `9dbcc358e9`, census `155d204333`; both refuters `refuted: false`; no cargo run at close) | 234015a15c | `artifacts/epic_6/E6.4b_cycle_receipt.md` |

- 2026-12-07 - Run A5, card E0.P close (stc47-e0.p-close): complete at decde40d03; receipt `artifacts/epic_0/E0.P_cycle_receipt.md` (close section); refuters criterion and damage both `points: []`; board read exit 0.

## TODO

All 58 cards (source: `kanban.md`). Launch waits for the operator's go in `## Operator replies`.

- **Run A** (8 cards; C0, C1, E0): C0, C1, E0.1, E0.2, E0.4, E0.3, E0.P, E0.MC
- **Run B** (25 cards; E4.1 - E4.12, E5, E6, E4.13a, E4.13n2, E4.13n3, E4.13n4): E4.1, E4.2, E4.3, E4.4, E4.5, E4.9, E4.13n3, E4.6, E4.7, E4.8, E4.10, E4.11, E4.12, E5.1, E5.2, E5.3, E5.4, E5.MC, E6.5, E6.4b, E6.4a, E6.MC, E4.13a, E4.13n2, E4.13n4
- **Run C** (20 cards; the rest of E4.13, E4.MC): E4.13b, E4.13c, E4.13n1, E4.13d, E4.13e, E4.13k, E4.13f, E4.13o, E4.13j, E4.13h, E4.13p, E4.13q, E4.13i, E4.13g, E4.13l1, E4.13l2, E4.13m, E4.13n5, E4.13, E4.MC
- **Run D** (6 cards; E7): E7.1, E7.2, E7.3, E7.4, E7.5, E7.6

## DONE

(none)

## DISCOVERED

(none)

## Status matrix

| Card | Tier | Lane | Run | Status |
|---|---|---|---|---|
| C0 | lead | main | A | complete |
| C1 | sonnet | main | A | complete |
| E0.1 | sonnet | inst-a | A | complete |
| E0.2 | sonnet | inst-b | A | complete |
| E0.4 | opus | cmp | A | complete |
| E0.3 | opus | cmp | A | complete |
| E0.P | opus | main | A | complete |
| E0.MC | fable | main | A | complete |
| E4.1 | opus | spells | B | complete |
| E4.2 | opus | mix | B | complete |
| E4.3 | opus | hubimport | B | complete |
| E4.4 | opus | hubimport | B | complete (moved to STC-48 R10; decisions §7.15) |
| E4.5 | opus | hubimport | B | complete (moved to STC-48 R10; decisions §7.15) |
| E4.9 | opus | ingest | B | complete |
| E4.13n3 | opus | ingest | B | complete |
| E4.6 | opus | ingest | B | complete (moved to STC-48 R10; decisions §7.15) |
| E4.7 | opus | names | B | complete (moved to STC-48 R10; decisions §7.15) |
| E4.8 | opus | ingest | B | complete |
| E4.10 | opus | books | B | complete |
| E4.11 | opus | books | B | complete |
| E4.12 | opus | hubimport | B | complete (moved to STC-48 R10; decisions §7.15) |
| E5.1 | opus | monster | B | complete |
| E5.2 | opus | monster | B | complete |
| E5.3 | opus | monster | B | complete |
| E5.4 | opus | monster | B | complete |
| E5.MC | fable | monster | B | complete |
| E6.5 | opus | sf-sheet | B | complete |
| E6.4b | sonnet | sf-sheet | B | complete |
| E6.4a | opus | sf-drone | B | complete |
| E6.MC | fable | sf-sheet | B | complete |
| E4.13a | opus | cmp | B | complete |
| E4.13n2 | opus | skills | B | complete |
| E4.13n4 | opus | traits | B | complete |
| E4.13b | opus | skills | C | complete (moved to STC-48 R1, R2, R4, R6; decisions §7.15) |
| E4.13c | opus | engine | C | complete |
| E4.13n1 | opus | engine | C | complete |
| E4.13d | opus | engine | C | complete (moved to STC-48 R2, R1, R6; decisions §7.15) |
| E4.13e | opus | cmp | C | complete (moved to STC-48 R2, R4; decisions §7.15) |
| E4.13k | opus | engine | C | complete (moved to STC-48 R6; decisions §7.15) |
| E4.13f | opus | engine | C | complete (moved to STC-48 R1; decisions §7.15) |
| E4.13o | opus | engine | C | complete (moved to STC-48 R1, R4; decisions §7.15) |
| E4.13j | opus | engine | C | complete (moved to STC-48 R4, R1, R6; decisions §7.15) |
| E4.13h | opus | spells | C | complete (moved to STC-48 R5, R3, R2; decisions §7.15) |
| E4.13p | opus | spells | C | complete |
| E4.13q | opus | spells | C | complete (moved to STC-48 R5; decisions §7.15) |
| E4.13i | opus | builds | C | complete |
| E4.13g | opus | builds | C | complete (moved to STC-48 R2, R3; decisions §7.15) |
| E4.13l1 | opus | cmp | C | complete (moved to STC-48 R7; decisions §7.15) |
| E4.13l2 | opus | ingest | C | complete (moved to STC-48 R3; decisions §7.15) |
| E4.13m | opus | ingest | C | complete (moved to STC-48 R3; decisions §7.15) |
| E4.13n5 | sonnet | cmp | C | complete |
| E4.13 | fable | main | C | complete (moved to STC-48 R7, R5, R1; decisions §7.15) |
| E4.MC | fable | main | C | complete |
| E7.1 | fable | main | D | complete (release check and UI smoke rows moved to STC-48 R10; sweep done) |
| E7.2 | sonnet | main | D | complete (a3107f4863) |
| E7.3 | opus | main | D | complete (b45cc2f224) |
| E7.4 | sonnet | main | D | complete (graphify ran at b11a3ce329, exit 0) |
| E7.5 | fable | main | D | complete (PR 448, merge b11a3ce329, publish run 49177883559) |
| E7.6 | sonnet | main | D | complete (E7_6_OK; local only) |

## Epic report: E0 and Run A (E0.MC, 2026-12-07)

Written by the Run A merge check (build stage) at `e12b915ef6`. Receipt: `artifacts/epic_0/E0.MC_cycle_receipt.md`.
The Summary table and the Status matrix above are the close stage's; this block does not change them.

- **Cards.** Run A: 7 of 8 `complete` (C0, C1, E0.1, E0.2, E0.4, E0.3, E0.P); E0.MC is open on one criterion, the
  name gate (`## Open blockers`). Command, in the package folder:
  `awk -F'|' '$2 ~ /^ (C|E)[0-9]/ {gsub(/ /,"",$10); if($10=="A"){n++; if($5 ~ /complete/)c++}} END{print c" of "n}' kanban.md` → 7 of 8.
- **What Run A built.** The version (C1, 0.47.0); two censuses (E0.1: 1,868 classes and races of the pinned data
  are monster-typed, kit-granted or carry racial hit dice; E0.2: 25 traits named over 93 files, 20 held, 5 missing);
  three more shapes in the comparison (E0.4); the difference table at the base, 10,993 rows in 76 mechanisms owned
  by 23 cards (E0.3); the run plan (E0.P). Each figure is re-derived in the E0.MC receipt, "Acceptance commands run
  again", with its command.
- **Re-verify.** The acceptance commands of C1, E0.1, E0.2, E0.4, E0.3 and E0.P all pass again at `e12b915ef6`
  (rulings D-27 to D-30 applied to the command text).
- **The baseline.** One full verify through the door on a wiped guest: `RESULT: PASS`, 53 of 53 stages, 0
  `test result: FAILED` lines, 6982 s. `artifacts/epic_0/baseline.md`; log `artifacts/epic_0/e0.mc/verify_full.log`.
- **The fence with STC-46.** `origin/tranche-46` (`c79e6811ca`) is not in `origin/develop`
  (`git merge-base --is-ancestor origin/tranche-46 origin/develop` exits 1), so `tranche-47` is not rebased. STC-46
  changes 206 paths against `develop`, 0 under `data/`
  (`git diff --name-only origin/develop...origin/tranche-46 | awk '/^data\//{n++} END{print NR, n+0}'`; it was 198
  and 0 at C0). The two packages share 2 changed paths today, `docs/testing/test-inventory.tsv` and its rendered
  `.md` (`comm -12` over the two sorted name lists). `tranche-47` writes none of the files of `decisions.md §8.3`
  (0 of 143 changed paths).
- **The name gate (D-17): RED.** 24 hits on 20 lines of 2 pushed commits; see `## Open blockers`.
- **Retro, since 2026-12-06, all packages in the log** (`python3 scripts/retro.py summary --since 2026-12-06 --json`):
  79 events (31 incidents, 20 corrections, 20 verification runs of which 1 failed, 3 deferrals, 3 resolutions, 2
  reworks); 23 of the 79 are this package's (11 corrections, 6 incidents, 4 verification runs, 2 reworks). Keys
  that fired more than once: `files-you-own-after-first-write` 3, `files-you-own-tee-copies-guarded-paths` 3,
  `disk-full` 2, `test-run-outside-the-door` 2, `data-card-skips-corpus-sweep-and-rule-package-check` 2. The two
  keys past two firings need a check that exits non-zero (`AGENTS.md` rule 8); both sit in files E0.MC may not
  write, so they are in the receipt as discovered work for the lead.
- **Sweep.** Lanes `inst-a` and `inst-b` have no card left: 2 trees and 2 local branches found, 2 and 2 removed
  (clean, 0 commits ahead of `origin/tranche-47`); 0 build folders found. 2 merged card branches found on origin
  (`stc47/e0.1`, `stc47/e0.3`, each 0 commits ahead) and removed. Lane `cmp` has 4 cards left and is kept.
- **Run B's projection:** 45.2 h, not past 7 days (`artifacts/epic_0/run-plan.md §6`). Run B waits for E0.MC.

## Epic report: E6 Starfinder picks (E6.MC, 2026-12-10)

Written by the Epic 6 merge check (build stage) at `73a07e38ce` on `stc47/e6.mc`. Receipt:
`artifacts/epic_6/E6.MC_cycle_receipt.md`. The Summary table and the Status matrix above are the close stage's; this
block does not change them.

- **Cards.** Epic 6: 3 of 4 `complete` (E6.5, E6.4b, E6.4a) when this block was written; E6.MC is the fourth and
  closes with its own close stage. Command, in the package folder:
  `awk -F'|' '$2 ~ /^ E6\./ {n++; if($5 ~ /complete/)c++} END{print c" of "n}' kanban.md` → 3 of 4.
- **What Epic 6 built.** Skill ranks at creation and on the sheet, the per-skill maximum refused in the backend
  (E6.5); an ability increase changed after the level-up (E6.4b); the drone's picks offered, saved and changed
  (E6.4a).
- **The census.** Made again at `3a681a5bbc`: 285 sites over 1300 builds, **0 gap verdicts**, byte-equal to the
  committed `artifacts/epic_6/sf-choice-census.tsv` (`cmp`). Verdicts: ok 219, not a class, theme, race or archetype
  choice 30, no record grants it 30, granted 5, creation fact 1 (awk and Python agree; they sum to 285).
  `GAP_CARDS` is empty: a planted gap now fails the census test (`1 gap(s) name no card`); before, it passed.
- **The other package.** STC-46 has merged into `develop` (pull request 441). `origin/develop` (`0edbb211cc`, 193
  commits) is merged into the card branch by `6d905e85c1`; 3 conflicts, all union or rendered files of
  `decisions.md §8.2`. This package against `develop`: 350 changed paths, 25 under `data/`, 0 of the never-write
  files (`git diff --name-only origin/develop...HEAD | awk '/^data\//{n++} END{print n+0, NR}'`).
- **Full verify.** `bash scripts/verify.sh` at `73a07e38ce`, local (both guests short of disk): `RESULT: PASS`, 53 of
  53 stages, 0 `test result: FAILED` lines, 17421 s. Log `artifacts/epic_6/e6.mc/verify_full.log`. Against
  `artifacts/epic_0/baseline.md`: the same 53 stages; every test count rose, none fell.
- **The name gate (D-17, D-32).** `git diff origin/develop...HEAD | python3 -I scripts/name_term_guard.py --scan-stdin --token-shapes`
  → 144633 lines, 0 hits.
- **Retro, since 2026-12-07, all packages in the log** (`python3 scripts/retro.py summary --since 2026-12-07 --json`):
  243 events; 74 are this package's; 14 are Epic 6's (E6.4a 10, E6.5 3, E6.4b 1). No key of Epic 6's own area fired
  more than twice. `guest-disk-full` has fired 7 times across packages (2 in this card).
- **Sweep.** Lane `sf-drone` has no card left: 1 tree, 1 local branch and 1 build folder found, and 1, 1 and 1
  removed. Lane `sf-sheet` is kept for this card's fold and close.
- **For the lead** (the receipt's "Discovered cards"): the merged test of `decisions.md §8.1` reads a deleted ref and
  exits 128; 5 stale lines in `scripts/verify-baselines.env`; the door does not choose a guest by free disk.

## Open blockers

- **CLEARED 2026-12-07 by the lead's ruling D-32 (option 1, `9d32fe0605`): the gate reads the net diff, the one line is
  reworded, E7.5 is a squash merge. The gate prints 0 hits; `E0_MC_OK`.** The record of the blocker follows.
- **2026-12-07, E0.MC, the name gate of D-17 could not exit 0 on this branch.**
  - **What blocks.** `git log -p origin/develop..origin/tranche-47 | python3 scripts/name_term_guard.py --scan-stdin --token-shapes`
    prints `name-terms: stdin 38619 lines, 24 hits` and exits 1. The 24 hits are on 20 lines of 2 pushed commits:
    19 lines of the test log that `ea3513fa5d` added and `be84562106` removed (ruled in D-26: no rewrite), and 1
    line of `epic-breakdown.md` from the authoring commit `c820d640df`, which cites an existing source file whose
    name holds a guarded token shape. That line is still in the tree (`epic-breakdown.md` line 867). D-17 recorded
    "0 hits in 287 lines" before the package was pushed; no card's own-commit audit reads either commit.
  - **Why the card cannot clear it.** The history cannot be made clean without a rewrite and a force-push, which
    the operator's rule of 2026-12-05 and D-26 forbid. The gate's command and `epic-breakdown.md` are not in
    E0.MC's file list. The same command stands in 7 lines of the package (`epic-breakdown.md` 3,
    `acceptance-and-verification.md` 2, `decisions.md` 1, `workflow-instruction.md` 1:
    `grep -c 'git log -p origin/develop..origin/tranche-47'` on each), so every later merge check and the closure
    gate fail the same way.
  - **Tried.** Per-commit attribution of every hit (awk over the scanned stream). The net diff
    (`git diff origin/develop...origin/tranche-47 | python3 -I scripts/name_term_guard.py --scan-stdin --token-shapes`)
    prints `29343 lines, 1 hits`: the removed log drops out and only the `epic-breakdown.md` line is left.
  - **The ruling needed, with the change prepared.** One of:
    1. **The gate reads the net diff, and the one line is reworded.** In the 7 lines above, `git log -p
       origin/develop..origin/tranche-47` becomes `git diff origin/develop...origin/tranche-47`; line 867 of
       `epic-breakdown.md` names the folder and the line numbers, not the file. The gate then prints 0 hits and
       still fails on any guarded word a later card leaves in the tree. It no longer sees a word that was added
       and removed inside the branch, which is D-26's own position ("the name guard reads the tree"). The one PR
       (E7.5) must then be a squash merge, or `ea3513fa5d` reaches `develop`'s history.
    2. **The history is rewritten** (the operator lifts "no history rewrite" for `tranche-47`): two commits
       edited, one force-push, every lane tree and card branch re-based.
    3. **The operator accepts the 20 lines by commit id**, and the gate skips those two commits by id.
  - **Until then** E0.MC is `blocked-escalated`; the other five parts of its acceptance pass.

## Operator questions

The five pre-launch questions, `decisions.md §7` (Q-1 to Q-5), are **all answered** (2026-12-06; see
`## Operator replies`). None is open. Launch still waits for the operator's go.

## Operator replies

- 2026-12-06 - "review the scope document. use the stc builder still to build a workflow instruction set that uses ultracode. we want to fan out as widely as possible. use appropriate scaled subagents like opus and sonnet and haiku where appropriate."
  Lead's reading: an instruction to author the package. Not a launch order. Launch waits for the operator's go.
- 2026-12-06 - answers to `decisions.md §7` Q-1 to Q-5, picked from a list (each quote is the option picked):
  - **Q-1** (the third-party name on E4.12's starter character): "Keep the name". Overrules the lead default D-4.
    The exception of 2026-12-03 stands for that one name on that one starter character; the brand-name rule of
    2026-12-05 is otherwise unchanged (`decisions.md §7.1`, D-24).
  - **Q-2** (the Dragon racial class, the Gold Dragon race and its age kit, E5.4): "Yes, add it". Confirms D-2.
  - **Q-3** (the drone companion file): "Onto its mechanic". With no mechanic, the drone is listed under "Import
    Errors". Confirms D-7.
  - **Q-4** (the Dodge part in the printed Armor Class box, 8 parts, E4.13c): "Yes, print it". Confirms the default.
  - **Q-5a** (a chosen spell's own caster level and DC, E4.13h): "Engine row per spell". Confirms the default.
  - **Q-5b** (multiclass base saves, E4.13k): "PCGen's way". Confirms the default.
  - **Q-5c** (a fighter's speed in heavy armour, 2 rows, E4.13d): "Codex's way, 30 ft". The 2 rows become `ruled`
    rows naming `decisions.md §2.11`. DoD row 1's list, D-11, G-1's regex and `spine.json`'s `gate_command` take
    `Q-5c` in the same, still uncommitted, edit of this package.
  - **Q-5d** (the Cloak of the Manta Ray's natural armour, E4.13j): "PCGen's way". Confirms the default.
  Lead's reading: rulings on the five questions. Not a launch order. Launch still waits for the operator's go.
- 2026-12-06 - "Go"
  Lead's reading: the launch order of `scope-draft.md §7`, given after the package was pushed (`c820d640df`) and the
  five questions were answered. It accepts the lead defaults of `decisions.md §3` as written; the operator named
  none to change. C0 starts. The second precondition (the STC-46 shared list, `decisions.md §8.4`) is still open.
- 2026-12-06 - "Ultracode this entire session.  Don't ask me again please"
  Lead's reading: a standing order for this session. Every later run (B, C, D and any resend) is launched as a
  Workflow without a new question. It closes `workflow-instruction.md §1` item 3 for the whole session. If the run
  moves to a new session, that session reads this line and does not ask again unless the harness refuses the tool.
- 2026-12-09 - "resume stc-47"
  Lead's reading: the restart after the pause of 2026-12-07. Run B2 started.
- 2026-12-09 - "1"
  Lead's reading: the answer to Q-6 (`decisions.md §7.9`): the Sentinel's Fortitude save is good. E4.2 is sent again with it.
- 2026-12-09 - "E4.13n3 close (run B3)"
  Close stage: receipt completed, refuter verdicts copied to e4.13n3/, kanban row set to complete.
- 2026-12-09 - "E6.4a close (run B3)"
  Close stage: receipt completed (run B3 close section), refuter verdicts copied to e6.4a/, kanban row set to complete at code commit 9b292ddd3b; the fold left 0 rows.
