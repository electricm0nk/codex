---
title: STC-50 — progress
artifact_type: progress
bundle_id: STC-50
date: 2026-12-22
---

# STC-50 — progress

**Status: closed 2026-12-25** (closure Z1, CODEX-222). Only the lead writes this file. Card state lives in YouTrack (`youtrack.md`).

## Launch values (set after P0, decisions.md D-9)

| Value | Start (lead's estimate) | Set after the pilot | Source |
|---|---|---|---|
| Time box per lane | 45 min | 20 min | P0 receipt |
| Lanes in flight | 8 | 12 | P0 receipt (peak memory) |
| Join fix time box | 2 h | | |

## Cycle log

- 2026-12-22 package built (`tranche-50`). No card started.
- 2026-12-22 B4 (CODEX-207) Done: root sweep `--no-fail-fast` in `pr-tests.yml`; `concurrency` with `cancel-in-progress: true` keyed per PR on the 7 pull request workflows that lacked it; test `scripts/tests/test_pr_tests_workflow.py` (class `Concurrency`).
- 2026-12-22 P0 (CODEX-203) Done: pilot on today's tools, two books (`dragon_empires_gazetteer` 42 records, `pathfinder_society_field_guide` 518); about 14 min wall for both, cold cargo build 201 s and 2.3 GB, largest generator run 471 MB; the 14-row list of shared-file touches for B1 is at the top of `artifacts/lanes/p0-pilot.md`.
- 2026-12-23 04:05 resume (new lead, run 2). Preflight ok: tree clean, `df -h $HOME` 1.1T free, `bash scripts/fetch-pcgen-oracle.sh` exit 0, `subtask of: CODEX-201` 149 cards. Started: B1 (CODEX-204) from WIP `74491fd9d6`, B5 (CODEX-208) from zero; one workflow each, opus. B2, B3 and the lanes wait for B1.
- 2026-12-23 (lead, without the operator; card CODEX-204, tag `todd-review`): B1 has a time box of 2 hours. If it is not Done then, no lane starts by another way; the block goes in `HANDOFF.md` and here.
- 2026-12-23 (lead): lanes skip the two pilot books (held since `8e7eb99e3b`); a lane edits no shared file, not this file and not `todo.md`; a lane runs no cargo.
- 2026-12-23 04:26 B1 (CODEX-204) Done: `113d2517f5` on `tranche-50`, receipt `artifacts/track-b/B1.md`; shared tool `$HOME/cargo-target/stc50-lane-tool/bin/book_lane_data` built from that commit. The lane makes the Python kinds, member typing, the `_settled/` bundles, `LICENSE.json` and `book.json`; the other kinds are made at the join (one todo entry per kind in `book.json`).
- 2026-12-23 04:27 (lead, D-9 set): time box 20 minutes per lane; 12 lanes in flight. Source: B1 receipt proof (`/usr/bin/time -f '%e s %M KB'` on `distant_worlds`: about 18 s and 105 MB per run, two at once) and the P0 receipt (about 7 minutes per book on the old tools); host at the start: `uptime` load 1.9, `free -g` 109 G available. Started: 127 book lanes in table order (the 2 pilot books are held), sonnet; B2 then B3, opus.
- 2026-12-23 04:55 B5 (CODEX-208) Done: `3a26a749df`; 36 stages in the join list, about 1,643 s together (receipt `artifacts/track-b/B5.md`, measured on a warm build); `class-dump` and `class-census` are todo entries T-2 and T-3.
- 2026-12-23 05:00 lane wave: 127 lanes ran in about 33 minutes; 123 Done, 4 not (`agents_of_evil`, `arcane_anthology`, `blood_of_shadows`, `kobolds_of_golarion`): their check fails on a needed campaign name that does not resolve (`python3 scripts/book_lane.py check --id <id>`). Count: `git branch -r | awk '/origin\/stc50\/book\//{n++} END{print n}'` prints 127; YouTrack `subtask of: CODEX-201 summary: {Book lane} State: Done` gives 125 (123 and the 2 pilot books). Every lane leaves the kinds spell, feat, equipment, class feature, monster, race, class to the join (todo entries in each `book.json`). Started: one opus agent that fixes the resolver in the lane tool and finishes the 4 lanes.
- 2026-12-23 (lead): B1 left two checks to the J1 pull request check: the desktop crate build with the one-line `book.json` skip, and the full set for `src/support/paths.rs`.
- 2026-12-23 05:12 lane tool follow-up: `12f0e5e24c`; a needed campaign resolves by its `KEY:` line too; a need that is nowhere in the pinned data is recorded as excluded with a todo entry (`arcane_anthology`: one). The 4 lanes are Done: 129 of 129 book cards Done.
- 2026-12-23 05:13 B2 (CODEX-205) Done with leftovers: `f086f03890`; `scripts/book_registry.py` (`--join`, `--write`, `--check`) generates 20 lists (`git grep -c 'BEGIN GENERATED book_registry' -- '*.rs' | awk -F: '{s+=$2} END{print s}'`); 12 places per book stay by hand (T-4); all 51 held folders have a `book.json`. Correction of the scout: 32 places per book, not 23 (B2 receipt).
- 2026-12-23 05:13 B3 (CODEX-206) Done: `d7e3baba8e`; `scripts/book_counts.py` (`--write`, `--check`): 3 aggregate generators and 13 count pins; the engine-computed pins stay by hand and are printed. Finding: `data/converted/record_vars.json` is stale since the pilot books landed; J1 writes it.
- 2026-12-23 05:20 J1 (CODEX-209) started: batch 1 = 8 lanes and the 2 pilot books; version `0.50.0` (D-12). From here no docs push to `tranche-50` until J1's check is done: each push restarts the check.
- 2026-12-23 07:25 J1 pushed: `b0fd6ab3ea` on `tranche-50` (9 lane books and the 2 pilot books; receipt `artifacts/joins/J1.md`). The join made equipment, equipment modifier, feat and class feature; spell, monster, monster ability, class and companion stay todo (T-6 to T-9). Pull request #461 into `develop` opened 07:27. Correction: batch 1 has 9 lane books, not 8 (`awk -F'|' '$4==1' ` on the book table of `content-unit-inventory.md` gives 10 rows, one is a pilot book).
- 2026-12-23 07:30 J2 (CODEX-210) prepare started on top of the J1 head, branch `stc50/batch-2-prep` (epic-breakdown.md section 1 allows it); 9 lane books. Decision (lead): the prepare branch is never pushed to `tranche-50`; after #461 merges its commits move onto `origin/develop` under a new branch name, so no force push is needed.
- 2026-12-23 07:40 #461 check, round 1: job "Classify changed files" failed at `python3 scripts/package_name_guard.py --baseline scripts/package_name_guard_baseline.json` (`string_or_data: 0 -> 214`): the lane tool and the held `book.json` files carry package names as data. GitHub skipped the root and desktop test jobs because of it. Fix round 1 started (one push). The join ran the guard's selftest but not the guard; the fix adds the guard to the section 6 list.
- 2026-12-23 14:35 #461 fix round 2 pushed: `bd00293914` (6 root tests, 3 desktop jobs, one real defect: 3 prestige classes had no chassis; receipt `artifacts/joins/J1.md` "Fix round 2"). Third check started.
- 2026-12-23 J2, J3, J4 prepared on their own branches on top of the first J1 head: `stc50/batch-2-prep` `3db600fead` (7 of 9 books), `stc50/batch-3-prep` `a019581dbe` (8 of 10), `stc50/batch-4-prep` `cecdb2acac` (9 of 10). Left out, each a todo entry in its receipt: `andoran_spirit_of_liberty` (class differs from a later printing), `dungeons_of_golarion`, `bastards_of_golarion`, `cheliax_empire_of_devils` (book id holds a blacklisted term), `blood_of_the_ancients` (zero records). Decision (lead): the prepare steps are chained; the pull requests stay one at a time (D-4).
- 2026-12-23 15:50 J2 land started: batch 2 moves onto `bd00293914` as branch `stc50/batch-2`. Decision (lead): no more prepare steps on the old head; each later batch lands on the one before it.
- 2026-12-23 16:40 run 3 started after the operator's direction (D-15): 7 tool fixes and 9 triage agents.
- 2026-12-23 17:20 run 3 ended: 7 tool fixes on branches `stc50/fix-<name>`; 4 of the 7 did not compile for lack of a local cargo slot. Triage of batches 5 to 13 in the lead's scratch folder (not in the repo).
- 2026-12-23 18:40 #461 round 3 red: 3 pins (prestige-alone count, converter record count, frontend class roster). Fix round 3 pushed: `3f9a9c64a4`.
- 2026-12-23 19:30 tools integrated: `stc50/tools` `7c49a22397` holds the 7 fixes and the join recipe (`workflow-instruction.md` section 5 on that branch). Cargo runs went to the test broker (D-17).
- 2026-12-23 20:05 book prep for batches 5 to 13 and the 4 books left out before: 93 of 94 ready on `stc50/prep-b0` and `stc50/prep-b5` to `stc50/prep-b13`. Left out: `blood_of_the_ancients` (zero records). No cargo ran in this step.
- 2026-12-23 20:10 big join started on `stc50/big-join` (93 books, generators, no pins yet). Landing of batches 2 to 4 runs on `stc50/batch-2-4` (D-16).
- 2026-12-23 23:10 #461 merged into `develop` with `scripts/merge_pr.sh 461`: merge commit `4d8403e04d`. CODEX-209 Done. Build run 51506729131 (`publish-tester-release.yml`) started.
- 2026-12-24 00:10 batches 2 to 4 landed on `stc50/batch-2-4` (24 books, receipt `artifacts/joins/land-2-4.md` on that branch); `develop` merged in; pull request #462 opened (D-16).
- 2026-12-24 00:20 big join ended: 93 of 93 books on `stc50/big-join`, no pins yet. Run 4 started: batches 2 to 4 merge into it, pins once, stages.
- 2026-12-24 03:35 #462 round 1 red: 2 root tests (bloodline count 36 to 38, one comment word) and 2 desktop tests (region of origin count, class facts file). Fix round 1 runs.
- 2026-12-24 03:40 build after #461 green: `alpha-v0.50.201-4d8403e0`.
- 2026-12-24 09:30: #462 round 2 was red on one slow test (`rules_core::class_census::tests::no_computed_class_is_unoffered_without_a_named_reason`, prestige literal 78 beside 79). Fix round 2 pushed `2f7cbda5ab`. Round 3 of the check runs.
- 2026-12-24 12:45: `stc50/big-join` fix rounds 1 to 4 are pushed (head `5a65103895`, receipt `artifacts/joins/big-join.md`): feat identity collision, equipment prices, wiring class restamp, import speed, then the slow pins. Round 4 ran all 98 root slow rows and 88 of 280 desktop slow rows (figures from the agent result, run `wf_9c0f5289-9f1`). Two tests stay red: the Viking Bonus Feat gap notice (`ability_budget`) and ammunition with DAMAGE that gets an attack row (`character_hub`).
- 2026-12-24 12:55: run 5 started (`wf_72080138-b38`): one agent fixes the two red tests, one agent runs the desktop slow rows that never ran (own tree `.worktrees/stc50-big-slow`, branch `stc50/big-join-slow`), then one agent merges both into `stc50/big-join`. No pull request for batches 5 to 13 is open: the operator has not said if they go in one, three or nine pull requests (ruling D-4 says one per batch).
- 2026-12-24 14:32: #462 round 3 green; merged into `develop` with `scripts/merge_pr.sh 462` (merge commit `4bdd36822f`). CODEX-210, CODEX-211 and CODEX-212 set Done. In `develop` now: 35 books of this package (11 + 24). Build run 51653480943 runs.
- 2026-12-24 15:45: run 5 ended (`wf_72080138-b38`), `stc50/big-join` at `b7d32cc129`: the two red slow tests are green; all 192 desktop slow rows that had not run have run (190 passed at once, figures from the agent result); one real defect fixed: 43 joined books had no wire code in the companion and monster catalogs, so those screens panicked.
- 2026-12-24 18:10: run 6 ended (`wf_d0110304-1ab`), `stc50/big-join` at `539d78a546` with `develop` merged in: monster pins, six rows with no source page, the Horns of Naraga description (lead decision on CODEX-213, todd-review), five class catalog pins that the panic had hidden, companion and monster maps now generated by `scripts/book_registry.py`. Second lead decision on CODEX-213: six monster book titles with a product-identity term show the book code. Todo rows T-45 to T-53 added (`50868e6006`). Run 7 started: fast root tests by module. No pull request for batches 5 to 13 is open; the operator has not chosen one, three or nine pull requests.
- 2026-12-25 10:35: run 7 ended (`wf_cf313105-0bc`), `stc50/big-join` at `542b463a01`: fast root tests by module; 8 red tests fixed (87 missing control tables, monster chassis pin, a duplicate record, license counts and others; receipt section "Land, fix round 7"). 98 codex-ingest integration targets did not run locally. Operator ruling D-18: one pull request for batches 5 to 13; the lead opens it.
- 2026-12-25 10:40: pull request #463 opened from `stc50/big-join` (`542b463a01`) for batches 5 to 13 (D-18). Build after #462 green: `alpha-v0.50.202-4bdd3682`.
- 2026-12-25 12:55: #463 round 1 red (`gh pr view 463 --json statusCheckRollup`): root job, one test; desktop job, two Market price tests. Run 8 had the root fix ready (`c13695d7df`, not pushed) and measured the import: this branch 608.7 s, `develop` 945.5 s for the 56 files of the check (agent figures, receipt section "Land, fix round 8"). Lead decision on CODEX-213 (todd-review): the cross-book .MOD wording stays. Todo rows T-54 to T-61 added (`1bfde32e93`). Fix round 1 started.
- 2026-12-25 15:40: #463 fix round 1 pushed (`1e4c2e9fc9`, run `wf_368bb7be-13d`): of the 54 Market rows, 1 fixed at the source (a `.MOD` row of a held book now adds its cost), 1 priced from the cited price file, 52 listed in `price-unknown.json` with a reason; 2 of the 52 are priced by PCGen through a formula the converter does not read (todo). The desktop job steps ran locally with `--no-fail-fast`: 7 targets, 0 failed; frontend 255 of 255 files (agent figures, receipt section "Pull request #463, fix round 1"). Both desktop slow tier parts of round 1 ended green. Round 2 of the check runs.
- 2026-12-25 18:27: #463 round 2 green on `1e4c2e9fc9` (7 of 7); merged into `develop`, merge commit `987183fa0b` (`gh pr view 463 --json mergeCommit`). In `develop` now: 128 books of this package (11 + 24 + 93); `blood_of_the_ancients` stays out (T-44). Build run 51864243788 runs.
- 2026-12-25 closure Z1 (CODEX-222): `develop` merged into `tranche-50`; board read back (CODEX-213 to CODEX-221 and the two pilot book cards set Done with the pull request named); todo rows T-62 to T-68 (CODEX-432 to CODEX-438), T-61 done; retrospective `docs/retro/stc-50-remaining-pf-books-in-lanes-retrospective.md`; `docs/architecture/corpus-ingest.md` "How to onboard a book" rewritten for the lane path; release notes; sweep of `stc50/*` branches, trees and build folders; closing pull request opened. Package closed.
- 2026-12-25 21:04: build after #463 green: `alpha-v0.50.203-987183fa` (`gh run view 51864243788`; Linux and macOS; the Windows job runs only on `test` and `main`).

## Batches

| Batch | Lanes Done | PR | Check | Merged | Alpha |
|---|---|---|---|---|---|
| 1 | 9 of 9 and 2 pilot books | #461 | round 1 red (package name guard), round 2 red (root and desktop tests), round 3 red (3 pins), round 4 green on `3f9a9c64a4` (`gh pr checks 461`: 13 of 13 pass) | 2026-12-23 23:10, merge commit `4d8403e04d` | `alpha-v0.50.201-4d8403e0` (build run 51506729131 green: `gh run view 51506729131`) |
| 2 to 4 | 24 books (7, 8, 9) | #462 | round 1 red (2 root tests, 2 desktop tests), fixed in `482989b24a`; round 2 red (one slow class census test, a stale prestige literal 78), fixed in `2f7cbda5ab`; round 3 green on `2f7cbda5ab` (`gh pr view 462 --json statusCheckRollup`: 7 of 7 SUCCESS) | 2026-12-24 14:32, merge commit `4bdd36822f` | `alpha-v0.50.202-4bdd3682` (build run 51653480943 green) |
| 5 to 13 | 93 books | #463 (ruling D-18) | round 1 on `542b463a01` red: root job 1 test (racial trait prose), desktop job 2 tests (54 Market rows without a price); fix round 1 pushed `1e4c2e9fc9`; round 2 green on `1e4c2e9fc9` (`gh pr view 463 --json statusCheckRollup`: 7 of 7 SUCCESS) | 2026-12-25 about 18:30, merge commit `987183fa0b` | `alpha-v0.50.203-987183fa` (build run 51864243788 green) |

## Open blockers

Questions for the operator only (D-2). Card lines go in the cycle log, never here.

## Operator replies

- 2026-12-22 (OPERATOR): version `0.50.x` (D-12: J1 sets `0.50.0`); waiting cards out; no knowledge graph. The operator asked what the card deck is; it stays out until the operator says otherwise (OPEN-4).
- 2026-12-22 (lead): go. The operator answered the lead's start question with these rulings. Run 1: P0, B1, B4, B5 at once; B2 then B3 after B1.
- 2026-12-22 evening (OPERATOR, to the new lead): start at 04:05 America/New_York with the widest parallel run; race rules (D-2); sonnet for lanes, opus for track B and joins; the lead opens and merges each batch pull request into `develop`, never `develop` to `test` or `test` to `main`; if the lane tool cannot be finished, no lanes by another way. "i have no other instructions for this run."
- 2026-12-23 16:30 (OPERATOR): "we are hardly making a dent in our quota - we need to be throwing more at it!" Recorded as D-15.
- 2026-12-23 16:50 (OPERATOR): "1": batches 2, 3 and 4 go in one pull request. Recorded as D-16.
- 2026-12-23 19:05 (OPERATOR): "Remember to use our test-broker". Recorded as D-17. The tools integration and the landing of batches 2 to 4 were stopped and started again at 19:30 with the broker as their first lane for cargo.
- 2026-12-24 18:15 (OPERATOR): batches 5 to 13 go in one pull request. Recorded as D-18.
