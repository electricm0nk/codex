---
canonical: true
bundle_id: STC-45
slug: abilities-feedback
canonical_branch: tranche-45
target_version: 0.45.0
date: 2026-12-03
status: running — run 1 (r1) started 2026-12-03
---

# STC-45 Progress

## Summary

| Epic | Cards | Complete | Status |
|---|---|---|---|
| C package and chores | 6 | 6 | all complete (C0 – C5); C4 added by E0.MC; C5 added by E5.MC (the smoke runner's native folder pick) |
| E0 instruments and censuses | 12 | 12 | all complete; E0.MC closed on attempt 2 (every stage but `slow` green at `09a51b70b5`; the slow tier's one red desktop test is E3.10's) |
| E1 test set and comparison | 8 | 8 | all complete; E1.MC closed (the full gate with `slow`, 51 of 51 stages at `0b57427b47`; G-E1 8 of 8 rows) |
| E2 counts, adds and picks | 14 | 14 | all complete; E2.MC closed (the full gate, 51 of 51 stages at `61b2d70b4a` on a fresh guest; G-E2 7 of 7 rows; DoD rows 1 to 4) |
| E3 gear and weapons | 19 | 19 | all complete; E3.MC closed on attempt 3 (G-E3 and DoD rows 5 and 6 hold at `4568fd029b`; the full gate with the slow tier, 51 of 51 stages at `4568fd029b` on a fresh guest, run by E8.MC and cited). Attempt 2: 50 of 51 at `7eed21f1a8`, found E6.10. Attempt 1: 4 of 51 red at `14a8a7f16f`; found E3.17, E3.18, E8.12 |
| E4 the import | 0 | 0 | moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`): 28 cards, none started; no row of it is on the board |
| E5 one editor | 8 | 8 | E5.1 – E5.7 and E5.MC complete (G-E5 5 of 5 rows; DoD row 13) |
| E6 Starfinder and Cyberpunk RED | 6 | 6 | all complete; E6.MC closed (G-E6 and DoD row 14 as amended by `decisions.md §15`: 27 of 285 census rows open, the 27 of `../stc-47-intake.md` item 10; the full gate with the slow tier, 51 of 51 stages at `4568fd029b`) |
| E7 closure | 5 | 4 | E7.1 complete (the release check, 51 of 51 stages at `aac8273fdf`; G-CL 6 of 6 rows; the retrospective; the sweep). E7.2 complete (the final release notes; the validator passes). E7.3 complete (10 architecture docs truthed up; the truth-up receipts and the claims critic in `receipts.md §3`). E7.4 complete under D-32 (the gate ran last at `5325cce729`; the graph indexes `dbf1b52b66`; refresh is P-11). E7.5 `todo` |
| E8 spells | 13 | 13 | all complete; E8.MC closed on attempt 3 (the full gate with the slow tier, 51 of 51 stages at `4568fd029b` on a fresh guest; G-E8 6 of 6 rows; DoD rows 17 and 18 hold; 12 of 12 smoke rows, one on a second run). Attempt 2: 50 of 51 at `25352ac62a`, the one red stage E6.10's. Run B is closed: `artifacts/epic_0/run-plan.md §0b` |

Re-derive: `awk -F'|' '$2 ~ /^ (C|E)[0-9]/ {gsub(/ /,"",$2); split($2,a,"."); g=(a[1] ~ /^C/)?"C":a[1]; n[g]++; if ($5 ~ /^ complete *$/) c[g]++} END {for (e in n) print e, n[e], c[e]+0}' kanban.md | sort`.

## Run handle

(The lead writes the Workflow run id and `artifacts/cycle_0/workflow.js` here the moment each run starts. A run
with parallel lanes is never resumed; a new run starts with `START=<card>`.)

| Run | Started | Script | Cards (`only`) | Workflow run id |
|---|---|---|---|---|
| r1 | 2026-12-03 | `artifacts/cycle_0/workflow.js` (generated at the C0 commit) | runs A and B and E6.1: 56 dispatched cards; 22 shards (`artifacts/cycle_0/run1_shards.json`) | `wf_95e266ca-b50` (task `wiztt9s5i`); script at `093d0279ce` |
| r2 | 2026-12-03 | `artifacts/cycle_0/workflow.js`, regenerated (it reads the board at each wave, E0.3; tokens are also lock folders across runs) | the two lanes r1 stopped: editor (E5.3 – E5.MC) and spells (E8.2 – E8.MC, E8.7 – E8.9): 14 cards. r1 is still live in the other six lanes; r1 never dispatches a card of these two lanes again (its script holds a stopped card's dependants back) | `wf_de6368e9-447` (task `wlxfk8t7d`); script at `b4509f374c` |
| r3 | 2026-12-04 | `artifacts/cycle_0/workflow.js`, regenerated | r2 returned (E5.3, E8.2, E8.7, E8.8 complete; it stopped at wave 2 because the board could not be read while the lead renamed E8.9 to E8.10; the board passes `checkBoard` now: 91 rows). r3 takes the lanes r1 does not hold: tests (E1.4 again with Cargo `all`, then E1.5 – E1.MC), editor (E5.4 – E5.MC), spells (E8.3 – E8.6, E8.10, E8.MC): 15 cards. REDs re-run 2026-12-04, 15 of 15 non-zero (`python3 -I artifacts/cycle_0/run_reds.py E1.4 E1.5 E1.6 E1.7 E1.MC E5.4 E5.5 E5.6 E5.MC E8.3 E8.4 E8.5 E8.6 E8.10 E8.MC`). r1 is live in engine (E2.1) and holds main and gear | `wf_0c648e4f-5f5` (task `w45oxvalb`); script at `f2d7221d9e` |
| r4 | 2026-12-04 | `artifacts/cycle_0/workflow.js`, regenerated with the board-read fix (a per-row sum; 4 attempts) | r3 returned (E1.4, E5.4 complete; stopped at wave 2 on the same board-read slip as r2: the board agent miscopied row E7.4). r4 takes the same three lanes: tests (E1.5 – E1.MC), editor (E5.5 – E5.MC), spells (E8.3 – E8.6, E8.10, E8.MC): 13 cards. REDs re-run 2026-12-04, 13 of 13 non-zero. r1 is live: E0.MC in main, then engine and gear | `wf_2bd4cd37-a89` (task `wy8kdxz1x`); script at `71317d628e` |
| r5 | 2026-12-04 | `artifacts/cycle_0/workflow.js`, regenerated (111 cards, 67 REDs) | r4 returned (E1.5, E1.6, E1.7, E5.5, E5.6 complete; E5.MC declined 3 times: E5.7 was open). r5: main (C4, E0.MC, C2, C3), tests (E1.MC), gear (E3.10, E3.11, E3.12, E3.13, E3.5 – E3.9, E3.MC), editor (E5.7, E5.MC), spells (E8.3 – E8.6, E8.10, E8.MC): 24 cards. REDs re-run 2026-12-04, all non-zero. r1 is live in engine only (E2.2). Run C is held (D-24) | `wf_eabfe592-405` (task `wpqd0bi0v`); script at `23b0e276cf` |
| r6 | 2026-12-04 | `artifacts/cycle_0/workflow.js`, regenerated (112 cards, 111 REDs) | r1 returned (25 cards complete over its life; E2.4 `blocked-escalated`, cleared by D-25). r6: engine lane only (E2.4 attempt 2, E2.5 – E2.11, E2.MC): 9 cards. REDs re-run 2026-12-04, all non-zero. r5 is live in the other lanes | `wf_b78e5d38-1d6` (task `wboqad6la`); script at `a875737aa9` |
| r7 | 2026-12-04 | `artifacts/cycle_0/workflow.js`, regenerated (112 cards, 111 REDs) | r6 returned (E2.4 attempt 2 `blocked-escalated`; closed by the lead on 5 of 6 sites, D-26). r7: engine lane only (E2.5 – E2.11, E2.MC): 8 cards. REDs re-run 2026-12-04, all non-zero. r5 is live in the other lanes (E5.MC full gate) | `wf_06ac5f3e-c0d` (task `w9y36n0oo`); script at `34634e3288` |
| r8 | 2026-12-04 | `artifacts/cycle_0/workflow.js`, regenerated (110 cards, 109 REDs) | r7 returned (E2.5, E2.6, E2.7 complete; E2.8 waits on E8.3 in r5). r8: engine lane only, in the order of D-27 (E2.9, E2.10, E2.11, E2.12, E2.8, E2.MC): 6 cards. REDs re-run 2026-12-04, all non-zero. r5 is live in main, gear, spells. C5 (found by E5.MC, lane main) waits for r5 to leave the main tree | `wf_33340451-c27` (task `w03nunjts`); script at `4f4377a982` |
| r9 | 2026-12-04 | `artifacts/cycle_0/workflow.js`, regenerated (110 cards) | r8 returned (E2.9, E2.10, E2.11 complete; E2.12 declined 3 times: it writes `data/` and its row gave no data slot; the lead's board error, now in `DATA_CARDS`). r9: engine lane (E2.12, E2.8, E2.MC): 3 cards. REDs re-run, all non-zero. r5 is live in gear (E3.6 holds the data lock) | `wf_9dd8093e-be4` (task `whslpgsb8`); script at `f819671421` |
| r10 | 2026-12-05 | `artifacts/cycle_0/workflow.js`, regenerated (113 cards, 112 REDs) | r9 returned (E2.12 `blocked-escalated` on E2.13's population; closed by the lead, D-28). r10: engine lane (E2.13 re-scoped, E2.8, E2.MC): 3 cards. REDs re-run, all non-zero. r5 is live in gear (E3.12) and spells (E8.3) | `wf_890c43e9-5d7` (task `wdvfp1ucl`); script at `e784f5082c` |
| r11 | 2026-12-05 | `artifacts/cycle_0/workflow.js`, regenerated (114 cards, 113 REDs) | r5 returned (16 cards complete; E8.4 declined 3 times: no `sheet` in its row; E3.13 `blocked-escalated`; both cleared by D-29). r10 returned (E2.13, E2.8, E2.MC complete: Epic 2 is closed, full gate 51 of 51). r11: main (C5), gear (E3.14 – E3.16, E3.MC), spells (E8.4 – E8.6, E8.10, E8.MC), systems (E6.2 – E6.5, E6.MC), import (E4.1 – E4.12, after E3.MC): 27 cards. REDs re-run 2026-12-05, all non-zero. No other run is live | `wf_0ac31aa2-751` (task `wych6ynwu`); script at `5a8700a340` |
| r12 | 2026-12-05 | `artifacts/cycle_0/workflow.js`, regenerated (115 cards, 114 REDs) | r11 stopped at wave 8 on the account's weekly usage limit (resets 2026-12-09 04:00 America/New_York): C5, E6.2, E6.3, E3.14, E8.4 complete; E3.15 and E6.4 died with no return (3 tries each); E8.5 declined 3 times (no `sheet`; D-30). The dead E3.15's `hub.lock` was removed by the lead. The operator said "Continue" on 2026-12-05. r12: the same open cards, plus E8.11 | `wf_716da259-4cb` (task `wagf4byz1`); script at `7d7d486238` |
| r13 | 2026-12-05 | `artifacts/cycle_0/workflow.js`, regenerated (119 cards, 118 REDs) | r12 returned (26 agents, 0 errors): E3.15, E3.16, E8.5, E8.6, E8.10, E8.11 complete; E6.4 partial after 3 attempts (65 census rows left); E3.MC and E8.MC partial (the full gate is red in 4 of 51 stages) and found 4 cards: E3.17, E3.18, E8.12, E8.13. Board 77 of 119 (`awk -F'\|' '$2 ~ /^ (C\|E)[0-9]/{n++; if($5 ~ /complete/)c++} END{print c"/"n}' kanban.md`). D-31. RED for E3.17, E3.18, E8.12, E8.13: the receipt-status grep in `artifacts/cycle_0/red_checks.tsv` (each exits 2 now: no receipt); RED for E6.4, E3.MC, E8.MC: the same grep exits 1 (receipt says partial). Only: E3.17, E3.18, E8.12, E8.13, E3.MC, E8.MC, E6.4, E6.5, E6.MC, E4.1 to E4.13, E4.13a to E4.13n, E4.MC. Run id `wf_33139443-d07`, task `w346bbbww`. |
| scouts | 2026-12-05 | inline script `stc45-import-scouts` (run `wf_efc41d16-7de`, task `wz03y6y2g`) | OPERATOR, 2026-12-05: "We are 15% thru our quota.  I would like to see this much closer to 90% by Wednesday morning when the quota resets". The import is one lane, one card at a time, so more build lanes do not exist to add. The lead adds read-only work at the side: 26 scouts (opus), one for each of E4.1 to E4.12 and E4.13a to E4.13n, each checked by a second reader (fable). Each writes one file, `artifacts/epic_4/scout/<card>.md`; no cargo, no code. The board's notes column points each import card at its file. Not a card; no RED (no code changes). |
| re-plan | 2026-12-05 | — | OPERATOR, 2026-12-05: "Move all of e4.  And find a good place to stop starfinder,moving the remainding work to stc-47.   I want to wrap 45 and then start 46 and 47 in parallel". `decisions.md §15`. The lead removed 29 rows from the board (28 of Epic 4, and E6.5), closed E6.4 at `6896a61271` (17 rows open, to STC-47), set E6.MC to wait on E6.4 only and E7.1 to not wait on E4.MC. Run r13 continues for E3.MC, E8.MC and E6.MC; it reads the board each wave, so it cannot start an import card. The scouts finish: their plans go to STC-47. Next: run r14 = E7.1 to E7.5. |
| r14 | 2026-12-05 | `artifacts/cycle_0/workflow.js`, regenerated (91 cards) | r13 returned (21 agents, 0 errors): E3.17, E3.18, E8.12, E8.13 complete; E3.MC and E8.MC ran the full gate: 50 of 51 stages pass, red `sf-sheet-rules-check` (2 Starfinder rule files stale; new card E6.10, kept in this package, lead note to `decisions.md §15`); then both declined on E6.10. The scouts returned: 26 plans, each with its second-reader part (`ls artifacts/epic_4/scout | awk 'END{print NR}'` → 26). RED for E6.10: the receipt-status grep exits 2 (no receipt); for E3.MC, E8.MC: exits 1 (partial); E6.MC and E7.1 to E7.5: exit 2. Only: E6.10, E3.MC, E8.MC, E6.MC, E7.1, E7.2, E7.3, E7.4, E7.5. Run id `wf_9f5b3455-aa5`, task `wgllx82kz`. |
| r15 | 2026-12-06 | `artifacts/cycle_0/workflow.js`, regenerated (91 cards) | r14 returned (17 agents, 0 errors): E6.10, E3.MC, E8.MC, E6.MC, E7.1, E7.2, E7.3 complete; E7.4 blocked-escalated (no graph in a lane tree). Lead default D-32: E7.4's acceptance amended to the 2026-11-17 disposition. r15 dispatches E7.4 and E7.5. Handle: run `wf_fb1546a9-596`, task `wdhsi6n24`. RED E7.4: `grep -q '^- \*\*Status:\*\* complete' artifacts/epic_7/E7.4_cycle_receipt.md` exits 1 (the receipt says blocked-escalated). RED E7.5: the same grep on `E7.5_cycle_receipt.md` exits 2 (no receipt). |
| close | 2026-12-06 | — | r15 returned (5 agents, 0 errors): E7.4 and E7.5 complete. PR #437 merged as `d1b09d89f4`; `publish-tester-release.yml` run 47656153357 on `develop` is success (`gh run list --workflow publish-tester-release.yml --branch develop -L 1`). The merge deleted `tranche-45` on origin; E7.5's receipt commit `a79bcca405` made the branch again, one docs commit ahead of `develop`. The lead opens a second, docs-only PR `tranche-45` -> `develop` for it. Board: 91 of 91 complete. |

**Lead's choices for the run script (C0 receipt, "Rulings and defaults applied"):** in-run re-dispatch of a
`partial` or `declined` card, up to 2 more agents; a proven "already true" decline is closed by the next agent;
the lead's RED is a cheap read-only check and the agent runs the full acceptance command first; a `data` lock;
one fixed lock order.

## Dispatch log

(One row per dispatched card: card, time, the RED command, its exit code and failing line.)

**Run r1, recorded 2026-12-03 at `87b4b4ea02` by `python3 -I artifacts/cycle_0/run_reds.py` (56 checks, 0 exited 0).**
Each is a cheap check of the pre-change tree, not the card's full acceptance command.

| Card | RED command | Exit | Failing line |
|---|---|---|---|
| C1 | `test "$(node -p "require('./apps/desktop/package.json').version")" = 0.45.0` | 1 | (no output: the thing the check looks for is absent) |
| E0.1 | `test -f scripts/wait_for.py` | 1 | (no output: the thing the check looks for is absent) |
| E0.2 | `grep -q '"busy"' scripts/test_timing.py` | 1 | (no output: the thing the check looks for is absent) |
| E0.3 | `grep -qi 'dry' docs/stc/stc-45-abilities-feedback/artifacts/cycle_0/workflow.template.js` | 1 | (no output: the thing the check looks for is absent) |
| E0.4 | `test -f docs/stc/stc-45-abilities-feedback/artifacts/epic_0/E0.4_cycle_receipt.md` | 1 | (no output: the thing the check looks for is absent) |
| E0.5 | `test -f scripts/book_census.py` | 1 | (no output: the thing the check looks for is absent) |
| E0.6 | `test -f docs/stc/stc-45-abilities-feedback/artifacts/epic_0/class-spell-lists.tsv` | 1 | (no output: the thing the check looks for is absent) |
| E0.7 | `test -f docs/stc/stc-45-abilities-feedback/artifacts/epic_0/multiclass-members.tsv` | 1 | (no output: the thing the check looks for is absent) |
| E0.8 | `test -f docs/stc/stc-45-abilities-feedback/artifacts/epic_0/pcg-line-routing.tsv` | 1 | (no output: the thing the check looks for is absent) |
| E0.9 | `test -f docs/stc/stc-45-abilities-feedback/artifacts/epic_0/equipment-names.tsv` | 1 | (no output: the thing the check looks for is absent) |
| E0.10 | `test -f docs/stc/stc-45-abilities-feedback/artifacts/epic_0/class-feature-census.txt` | 1 | (no output: the thing the check looks for is absent) |
| E0.P | `test -f docs/stc/stc-45-abilities-feedback/artifacts/epic_0/run-plan.md` | 1 | (no output: the thing the check looks for is absent) |
| E0.MC | `! awk -F'\|' '$2 ~ /^ E0\.([0-9]+\|P) / && $5 !~ /complete/' docs/stc/stc-45-abilities-feedback/kanban.md \| grep -q .` | 1 | (no output: the thing the check looks for is absent) |
| E1.1 | `grep -q 'MISFIRE' scripts/oracle_harness/sheet-totals.txt.ftl && ls tests/fixtures/pcg_characters/*/*.pdf` | 1 | (no output: the thing the check looks for is absent) |
| E1.2 | `test -f tests/fixtures/pcg_characters/difference-count.txt` | 1 | (no output: the thing the check looks for is absent) |
| E1.3 | `test -f scripts/oracle_harness/check_builds.py` | 1 | (no output: the thing the check looks for is absent) |
| E1.4 | `ls tests/fixtures/pcg_characters/*/*.pcg` | 2 | ls: cannot access 'tests/fixtures/pcg_characters/*/*.pcg': No such file or directory |
| E1.5 | `test -d tests/fixtures/pcg_characters/drizzt_dourden` | 1 | (no output: the thing the check looks for is absent) |
| E1.6 | `git grep -q CODEX_SAMPLE_DIR -- crates apps src` | 1 | (no output: the thing the check looks for is absent) |
| E1.7 | `test -f docs/stc/stc-45-abilities-feedback/artifacts/epic_1/difference-table.tsv` | 1 | (no output: the thing the check looks for is absent) |
| E1.MC | `! awk -F'\|' '$2 ~ /^ E1\.[0-9]+ / && $5 !~ /complete/' docs/stc/stc-45-abilities-feedback/kanban.md \| grep -q .` | 1 | (no output: the thing the check looks for is absent) |
| E2.1 | `git grep -q neutral_key -- src/bin/enrich_class_raw_tokens.rs crates/codex-ingest/src/pcgen_import/member_typing.rs` | 1 | (no output: the thing the check looks for is absent) |
| E2.2 | `! git grep -q 'PI redaction' -- src/rules_core/ability_budget.rs` | 1 | (no output: the thing the check looks for is absent) |
| E2.3 | `! git grep -q 'converter:' -- src/rules_core/ability_budget.rs` | 1 | (no output: the thing the check looks for is absent) |
| E2.4 | `! git grep -q UNREACHABLE_CARDS -- src` | 1 | (no output: the thing the check looks for is absent) |
| E2.5 | `git grep -q 'feat_budget' -- apps/desktop/src/characterHub/customModel.ts` | 1 | (no output: the thing the check looks for is absent) |
| E2.6 | `git grep -q 'copy_from_spellbook\\|CopyFromSpellbook' -- apps/desktop/src-tauri/src` | 1 | (no output: the thing the check looks for is absent) |
| E2.7 | `git grep -q 'GM granted after the big fight' -- apps/desktop/src-tauri/src` | 1 | (no output: the thing the check looks for is absent) |
| E2.8 | `test "$(git grep -n -i 'ignoreFeatBudget\\|ignoreAbilityBudget' -- apps src crates \| awk '!/legacy/' \| awk 'END{print NR}')" = 0` | 1 | (no output: the thing the check looks for is absent) |
| E2.9 | `git grep -qi 'stack' -- crates/codex-ingest/src/sheet_rule/convert.rs` | 1 | (no output: the thing the check looks for is absent) |
| E2.10 | `git grep -q 'x2' -- apps/desktop/src/characterHub/abilitySubTabModel.test.ts` | 1 | (no output: the thing the check looks for is absent) |
| E2.MC | `! awk -F'\|' '$2 ~ /^ E2\.[0-9]+ / && $5 !~ /complete/' docs/stc/stc-45-abilities-feedback/kanban.md \| grep -q .` | 1 | (no output: the thing the check looks for is absent) |
| E3.1 | `git grep -qi 'empty first?' -- apps/desktop/src` | 1 | (no output: the thing the check looks for is absent) |
| E3.2 | `test -f docs/stc/stc-45-abilities-feedback/artifacts/epic_3/E3.2_cycle_receipt.md` | 1 | (no output: the thing the check looks for is absent) |
| E3.3 | `git grep -qi 'iterative' -- apps/desktop/src/characterHub/weaponsTabModel.ts src/rules_core/pilot_compute_corpus.rs` | 1 | (no output: the thing the check looks for is absent) |
| E3.4 | `git grep -qi 'dex' -- src/rules_core/pilot_compute/damage_total.rs` | 1 | (no output: the thing the check looks for is absent) |
| E3.5 | `test -f docs/stc/stc-45-abilities-feedback/artifacts/epic_3/E3.5_cycle_receipt.md` | 1 | (no output: the thing the check looks for is absent) |
| E3.6 | `git grep -qi '"capacity"' -- data/sheet_rules/ultimate_combat/equipment/rifle_pepperbox.json` | 1 | (no output: the thing the check looks for is absent) |
| E3.7 | `git grep -qi 'misfire' -- apps/desktop/src/characterHub/weaponsTabModel.ts` | 1 | (no output: the thing the check looks for is absent) |
| E3.8 | `git grep -qi 'misfire' -- apps/desktop/src-tauri/src/print/blocks/gear.rs` | 1 | (no output: the thing the check looks for is absent) |
| E3.MC | `! awk -F'\|' '$2 ~ /^ E3\.[0-9]+ / && $5 !~ /complete/' docs/stc/stc-45-abilities-feedback/kanban.md \| grep -q .` | 1 | (no output: the thing the check looks for is absent) |
| E5.1 | `git grep -q mdxeditor -- apps/desktop/package.json` | 1 | (no output: the thing the check looks for is absent) |
| E5.2 | `git grep -qi mdxeditor -- apps/desktop/src/editor` | 1 | (no output: the thing the check looks for is absent) |
| E5.3 | `git grep -qi mdxeditor -- apps/desktop/src/campaign/tabs` | 1 | (no output: the thing the check looks for is absent) |
| E5.4 | `test "$(grep -rIl '<textarea' apps/desktop/src --include=*.tsx \| grep -v '\.test\.' \| awk 'END{print NR}')" = 1` | 1 | (no output: the thing the check looks for is absent) |
| E5.5 | `test "$(grep -rlE "from ['\"](@codemirror\|@lezer\|marked)" apps/desktop/src \| awk 'END{print NR}')" = 0` | 1 | (no output: the thing the check looks for is absent) |
| E5.6 | `git grep -qi 'markdown' -- apps/desktop/src-tauri/src/print/blocks/notes.rs apps/desktop/src-tauri/src/print/blocks/bio_notes.rs` | 1 | (no output: the thing the check looks for is absent) |
| E5.MC | `! awk -F'\|' '$2 ~ /^ E5\.[0-9]+ / && $5 !~ /complete/' docs/stc/stc-45-abilities-feedback/kanban.md \| grep -q .` | 1 | (no output: the thing the check looks for is absent) |
| E6.1 | `test -f docs/stc/stc-45-abilities-feedback/artifacts/epic_6/sf-choice-census.tsv` | 1 | (no output: the thing the check looks for is absent) |
| E8.1 | `test -f docs/stc/stc-45-abilities-feedback/artifacts/epic_8/spell-surface-census.tsv` | 1 | (no output: the thing the check looks for is absent) |
| E8.2 | `git grep -qi 'school' -- apps/desktop/src/characterHub/spellDialogModel.ts` | 1 | (no output: the thing the check looks for is absent) |
| E8.3 | `git grep -qi 'component' -- apps/desktop/src/characterHub/spellsTabModel.ts` | 1 | (no output: the thing the check looks for is absent) |
| E8.4 | `git grep -qi 'not castable yet' -- apps/desktop/src` | 1 | (no output: the thing the check looks for is absent) |
| E8.5 | `test -f docs/stc/stc-45-abilities-feedback/artifacts/epic_8/E8.5_cycle_receipt.md` | 1 | (no output: the thing the check looks for is absent) |
| E8.6 | `git grep -qi 'tick\\|checkbox' -- apps/desktop/src-tauri/src/print/blocks/spells.rs` | 1 | (no output: the thing the check looks for is absent) |
| E8.MC | `! awk -F'\|' '$2 ~ /^ E8\.[0-9]+ / && $5 !~ /complete/' docs/stc/stc-45-abilities-feedback/kanban.md \| grep -q .` | 1 | (no output: the thing the check looks for is absent) |

**Run r2, recorded 2026-12-03 at `7a120b602a` + this commit's board, by `python3 -I artifacts/cycle_0/run_reds.py E5.3 E8.2 E8.7 E8.8 E8.9 C2`.** E5.4 – E5.MC, E8.3 – E8.6 and E8.MC keep their r1 rows above (not yet dispatched in r1; re-run today: still non-zero).

| Card | RED command | Exit | Failing line |
|---|---|---|---|
| E5.3 | `! grep -q 'Blocked on a cargo slot' docs/stc/stc-45-abilities-feedback/artifacts/epic_5/E5.3_cycle_receipt.md` | 1 | (no output: the thing the check looks for is absent) |
| E8.2 | `git grep -qi domain -- apps/desktop/src/characterHub/spellDialogModel.ts` | 1 | (no output: the thing the check looks for is absent) |
| E8.7 | `test "$(awk -F'\t' '$1=="class" && $9=="E8.7"' docs/stc/stc-45-abilities-feedback/artifacts/epic_8/spell-surface-census.tsv \| awk 'END{print NR}')" = 0` | 1 | (no output: the thing the check looks for is absent) |
| E8.8 | `test "$(awk -F'\t' '$1=="class" && $9=="E8.8"' docs/stc/stc-45-abilities-feedback/artifacts/epic_8/spell-surface-census.tsv \| awk 'END{print NR}')" = 0` | 1 | (no output: the thing the check looks for is absent) |
| E8.9 | `test "$(awk -F'\t' '$1=="class" && $9=="E8.9"' docs/stc/stc-45-abilities-feedback/artifacts/epic_8/spell-surface-census.tsv \| awk 'END{print NR}')" = 0` | 1 | (no output: the thing the check looks for is absent) |
| C2 | `test "$(git grep -n -i 'retire in 0\.46' -- scripts \| awk 'END{print NR}')" = 0` | 1 | (no output: the thing the check looks for is absent) |

## Operator replies

(Relayed replies are marked: the lead did not hear them directly.)

(One line per reply, dated, quoted. A `decisions.md §12` overrule is written here and in `decisions.md`.)

- 2026-12-03 — scope: "approved."
- 2026-12-03 — models: "ok, let's go with 2." (`decisions.md §11c`)
- 2026-12-03 — **relayed** by session codex-a5 (two messages): "I want to bump all pathfinder related content to STC-47. STC-46
  should be pure Solaris Arcanum." and, to the peer's A/B question on the legacy wire values, "B" (move them to 0.47).
  Applied: `decisions.md §11d`; `docs/stc/stc-47-intake.md`; card C2.
- 2026-12-03 — **relayed** by session codex-a5 (third message): "lets drop the pathfinder folder moves into STC-47, also add
  the implementation of the 3rd party import system to that packages ingress (we'll hammer out details there later)".
  Applied: `docs/stc/stc-47-intake.md` items 5 and 6. Nothing in this package changes.
- 2026-12-03 — the operator, after the lead reported default D-21 (psionic powers deferred as P-7): "Do not defer politics."
  Read by the lead as "Do not defer psionics". Applied: D-21 overruled; P-7 removed; card E8.9 becomes E8.10 with
  the build in scope (a new id, so run r2's dispatch note for E8.9, which said to defer, cannot reach it).
- 2026-12-03 — the test guest: "I want to ensure that it gets used as the default answer to all tests going forward" and
  "I want it to be A place where tests run. It's the fast lane, not the only lane". Applied: `decisions.md §11e`; card C3.
- 2026-12-03 — pace: "Let's try to go as wide and quickly as possible." Weekly quota resets on the morning of
  2026-12-09; a one-time reset may be used before 2026-12-10. See `decisions.md §11b`.

## Operator questions

**None blocks a card.** Three lead defaults the operator may overrule at any time (`decisions.md §12`):

- **D-20 (E8.2):** the Domain filter lists every domain the offered spell records name, for a class that has domains. Not taken: wait for a domain picker.
- **D-21 (E8.9): overruled by the operator** (see Operator replies). Powers are in scope: card E8.10.
- **D-22 (E8.7, E8.8):** a class with no stated per-level spellbook number keeps the borrowed wizard rule, marked `borrowed`; the bestiary racial-caster classes stay in scope.

**OPERATOR QUESTION, filed 2026-12-05 (E2.12 attempt 3; blocks E2.12, E2.13, and E2.8 behind them):** E2.12's known-count rule holds for all 10 tabled casters in the engine and for 6 through the hub. The other 4 cannot be built as E2.13 states ("a Human of each"): the pinned oracle makes Guardian Naga and Spirit Naga race-only monster classes (`b1_classes_race.lst:44,46,54,56`), and Sorcerer/Cleric (Arcane) and Psychic Detective hidden classes with no hit die, BAB or saves (`ce_classes_race.lst:135`, `oa_classes.lst:192`; Psychic Detective comes from the Investigator archetype, `oa_abilities_class.lst:1755`). Options: (1) [the agent's pick] E2.13 re-scoped to the Investigator archetype path for Psychic Detective; the three bestiary casters leave the hub roster under D-22's alternative, the engine rule keeping them; (2) E2.13 re-scoped to all four host paths (race and kit reach the engine does not have; likely several cards); (3) keep E2.13 as written (needs a fabricated chassis; not recommended).

(A card that needs a ruling writes its question here: what blocks, what was tried, the exact ruling needed.)

### E1.7 — the rule differences, put once (D-5, Q-4; card E4.13n applies the replies)

Each row below is a difference today and stays one until a reply (`decisions.md §12` D-5). **None blocks a card
before E4.13n.** The rows are in `artifacts/epic_1/difference-table.tsv` under the mechanism named; the rule is
quoted from the ledger row E1.2 removed (`artifacts/epic_1/e1.2/ledger-rows-removed.tsv`). The ruling needed for
each: **"Codex's rule stands"** (the lead then writes a `ruled` row naming your reply) or **"match PCGen"** (a card
changes Codex).

| Q | Mechanism | Rows | The rule, quoted | What PCGen prints |
|---|---|---|---|---|
| Q-E1.7-1 | `baseline-attack-figure` | 90 (53 builds) | "Codex's melee figure (combat.baseline_melee_attack_bonus) is the attack of the melee weapon in hand, its enhancement and finesse included" | "PCGen's ATTACK.MELEE is base attack + Strength + size with no weapon", and it prints every iterative attack (`20/15/10`) where Codex's figure is one number; the ranged figure differs the same way |
| Q-E1.7-2 | `domain-slot-counted-apart` | 2 (pf_Cleric) | "the Cleric's domain slot is its own row (class_chassis.cleric.domain_spell_slot)" | "PCGen's per day is 3+1, counted here as 4" |
| Q-E1.7-3 | `one-skill-per-craft-perform-profession` | 4 (pf_Paladin, pf_Rogue) | "Codex holds one Craft, one Perform and one Profession skill (skill.total.craft, .perform, .profession)" | "PCGen keeps one per specialty" (Perform (Dance), Profession (Merchant), Craft (Traps), Profession (Cook)) |
| Q-E1.7-4 | `carried-weapon-attack-as-if-wielded` | 1 (pf_Cleric) | "the crossbow is carried, and Codex's carried row is the attack as if wielded, a light crossbow in both hands" | its Light Crossbow line carries "the one-handed firing penalty" (−2) |
| Q-E1.7-5 | `two-weapon-penalty-not-in-the-weapon-row` | 5 (pf_Rogue 2; investigator, unchained_rogue, vigilante 1 each) | "Codex's weapon attack row is one attack with that weapon" (the two-weapon numbers are Codex's own rows `combat.weapon_attack_bonus.two_weapon_main_hand` / `_off_hand`) | "PCGen's TOTALHIT for a weapon in each hand carries the two-weapon penalty" (−2 with the feat, −4 without). The three new builds are named by the same signature (a weapon in each hand, PCGen lower by 4); E1.7 did not read their PCGen lines |
| Q-E1.7-6 | `item-outside-the-equipment-set` | 1 (pf_Paladin) | "Codex keeps every line (decisions.md §7, Q5) and holds them Not Carried, PCGen's own meaning of outside the set" | "three Gauntlet lines … are in no EQUIPSET entry; PCGen's export lists only the set's entries" |
| Q-E1.7-7 | `custom-name-cut-at-120-characters` | 2 (sf_mechanic) | "a custom record's name is at most 120 characters …, so the Create item's name is cut" | the item's whole name (a computer with 13 named modules) |
| Q-E1.7-8 | `pcgen-omits-the-armour-check-penalty` | 3 (sf_soldier) | "Codex applies the armor check penalty" | "PCGen's own ACCHECK exports -5 … yet its skill EXPLAIN carries no armor term" (the ledger called this `oracle-departs`: PCGen is the one off the rule) |
| Q-E1.7-9 | `pcgen-omits-a-worn-item-skill-bonus` | 2 (sf_mechanic) | "Codex applies the record's +2" (the worn Aeon Stone's insight bonus to Perception and Sense Motive) | "PCGen's own total omits it in place" (`oracle-departs`) |
| Q-E1.7-10 | `pcgen-lists-a-both-hands-item-twice` | 1 (pf_Paladin) | "the .pcg holds 1 piece (EQUIPNAME QUANTITY:1.0, one EQUIPSET Both Hands entry), as Codex does" | "PCGen's EQ.MERGELOC lists an item held in Both Hands once per hand" (quantity 2; `oracle-departs`) |
| Q-E1.7-11 | `trait-number-held-by-no-record` | 1 (pf_Paladin) | "the .pcg names the trait only, its number is PCGen's data, which never enters live code (decisions.md §22)" | initiative +2 from the Chance Savior campaign trait |
| Q-E1.7-12 | `monster-character-refused`, `drone-file-refused` | 381 + 60 | SD-42 `decisions.md §21` Q-A, a default taken and never ruled: "a drone file is a companion; import the mechanic"; "pf_goldielocks is a Great Wyrm gold dragon: Codex holds no Dragon class and no monster race as a player character" | every value of the two files. The ruling needed: **drop the two files from the compared set**, or **keep them and rule their rows**, or **make them import** (card E4.13l waits for it) |

## Cycle log

| Card | Date | Status | SHA | Receipt |
|---|---|---|---|---|
| C0 | 2026-12-03 | complete | `ae2e264204` | `artifacts/cycle_0/C0_cycle_receipt.md` |
| C1 | 2026-12-03 | complete | (this commit) | `artifacts/cycle_0/C1_cycle_receipt.md` |
| C4 | 2026-12-04 | complete (0.45 stamp, anchor and 8 fixture files; slow-list-check in both stage sets; six floors set; frontend floor 230) | (this commit) | `artifacts/cycle_0/C4_cycle_receipt.md` |
| E1.1 | 2026-12-03 | complete | `d5f4415be2` | `artifacts/epic_1/E1.1_cycle_receipt.md` |
| E6.1 | 2026-12-03 | complete | `6a9e3adce6` | `artifacts/epic_6/E6.1_cycle_receipt.md` |
| E3.1 | 2026-12-03 | complete | `580d1d9ddc` | `artifacts/epic_3/E3.1_cycle_receipt.md` |
| E1.2 | 2026-12-03 | complete | `6ac463850b` | `artifacts/epic_1/E1.2_cycle_receipt.md` |
| E1.3 | 2026-12-03 | complete | `741153427b` | `artifacts/epic_1/E1.3_cycle_receipt.md` |
| E1.4 | 2026-12-03 | blocked-escalated | `81811b172d` (on `stc45/e1.4-characters`) | `artifacts/epic_1/E1.4_cycle_receipt.md` |
| E2.1 | 2026-12-04 | complete | `defc4ad53d` | `artifacts/epic_2/E2.1_cycle_receipt.md` |
| E5.4 | 2026-12-04 | complete | `09a2404679`, `a8d7c9e8ba` | `artifacts/epic_5/E5.4_cycle_receipt.md` |
| E5.5 | 2026-12-04 | complete | `3e98d80335` | `artifacts/epic_5/E5.5_cycle_receipt.md` |
| E5.6 | 2026-12-04 | complete | `d9e9692913` | `artifacts/epic_5/E5.6_cycle_receipt.md` |
| E0.MC | 2026-12-04 | blocked-escalated | (this commit) | `artifacts/epic_0/E0.MC_cycle_receipt.md` |
| E5.MC | 2026-12-04 | declined (attempt 1: E5.7 is `todo`) | (this commit) | `artifacts/epic_5/E5.MC_cycle_receipt.md` |
| E1.5 | 2026-12-04 | complete (Drizzt made in PCGen, loads clean; lists gain his rows only: import +7, sheet +168, count 10643 → 10818; desktop gate now collects every build's failures) | `402a303ac9` | `artifacts/epic_1/E1.5_cycle_receipt.md` |
| E5.7 | 2026-12-04 | complete | `32558f6a72` | `artifacts/epic_5/E5.7_cycle_receipt.md` |
| E2.2 | 2026-12-04 | complete | `78e67832eb`, (this commit) | `artifacts/epic_2/E2.2_cycle_receipt.md` |
| E2.3 | 2026-12-04 | complete (census `converter:` rows 3 → 0: three sites left out with their oracle proof — two nothing grants as a class grant, one a superseded printing) | `f9d2dcde4f`, (this commit) | `artifacts/epic_2/E2.3_cycle_receipt.md` |
| E2.4 | 2026-12-04 | blocked-escalated (census unreachable 6 → 4: a held record's own once-only prerequisite no longer closes its pool line, 2 sites; 4 need a ruling or a precondition) | `dc214ddf8c`, (this commit) | `artifacts/epic_2/E2.4_cycle_receipt.md` |
| E2.4 | 2026-12-04 | blocked-escalated, attempt 2 (census unreachable 4 → 3, printed rule 0 → 9: a pool line gated on a fact the character record does not carry is open and prints its prerequisite; Andoren Falconry is ungranted, not gated) | `3075f3658e`, (this commit) | `artifacts/epic_2/E2.4_cycle_receipt.md` |
| E5.MC | 2026-12-04 | complete (attempt 2: G-E5 5 of 5 rows; full gate 49 of 51 stages at `3daadb369e`, the 2 reds are another epic's: an unlisted slow test of lane gear, listed here, and E3.10's slow test; 15 of 15 editor smoke rows; card C5 found) | `0c05bbd5a5`, (this commit) | `artifacts/epic_5/E5.MC_cycle_receipt.md` |
| E2.5 | 2026-12-04 | complete (grant targets `feat_budget` and `ability_pool:<sub-tab>` for traits, class features, background, misc; a `custom` pool in each engine budget; Toughness past the budget admitted with no override flag, the grant removed leaves the fighter over by 1; root 8764 / desktop 1539 passed) | `7b3c55582a`, (this commit) | `artifacts/epic_2/E2.5_cycle_receipt.md` |
| E2.6 | 2026-12-04 | complete (a `spells_known:<class>:<level>` grant raises the count the 7 engine rules police; the class-list switch no longer admits a spell past the count; a spellbook's "add" way is refused past `book_limit` and at a level not castable, "copy" is not and is recorded per spell, an old ledger reads as "add"; a skill save past the total is refused; discovered E2.12, the 10 casters with a known table and no rule; root 8764 / desktop 1545 passed) | `aa5cf53aa7`, (this commit) | `artifacts/epic_2/E2.6_cycle_receipt.md` |
| E0.MC | 2026-12-04 | complete (attempt 2: `verify.sh` every stage but `slow`, 50 of 50 at `09a51b70b5`; frontend 230 of 230 files; 4 script censuses equal their files; G-E0 row E0.4 corrected: 5 of 6 floors read behind, upward, E7.1 writes them) | (this commit) | `artifacts/epic_0/E0.MC_cycle_receipt.md` |
| E2.7 | 2026-12-04 | complete (a Custom tab grant's amount and note print on the math sheet row of the number it changed, all 6 targets: hit points, ability score, the class's skill points and spells known take it as a step; the Abilities pick counts print on the math sheet only (SD-43 §20 keeps the Abilities page rule text); the feat count's engine row already did; the lead's cheap RED did not reproduce (the phrase is in E2.6's hub test), the acceptance RED did, 5 of 6; desktop 1546 + 2 passed, print:: with ignored 155 passed) | `b76e7f495e`, (this commit) | `artifacts/epic_2/E2.7_cycle_receipt.md` |
| E2.9 | 2026-12-04 | complete (a repeatable pick counts once per copy: `HeldSet::copies` from the picks and feats of a `MULT:YES` record; its Var contributions, count gates and pool, chooser and parameter-pool grants count per copy; Minor Magic twice holds both spells, the favored-class hit point twice reads 2 (already counted per pick); Resonant Power ~ Physical Enhancement reachable, census 1326 sites, reachable abilitypool 732 → 733, `UNREACHABLE_CARDS` loses `E2.9`; new census `repeatable_mark_census.py`: MULT:YES and not repeatable 0 of 2476; `STACK` not carried (PCGen applies every BONUS once per association), ruling in the receipt; the lead's RED path does not exist (correction); root 8767, desktop 1546 passed) | `8f177b5d97`, `074894ad87`, (this commit) | `artifacts/epic_2/E2.9_cycle_receipt.md` |
| E2.10 | 2026-12-04 | complete (a repeatable pick held twice shows one Selected row reading `x2`, with `Add another` (blocked by the same pool reason as Available) and a Remove that takes one copy; the engine serves `repeatable` per option (`AbilityBudget::repeatable`, not on Favored Class); the printed Chosen Abilities list prints `Minor Magic x2`; UI smoke 2 of 2 green on Aldric's Misc `+1 Natural Armor`; root 8767 / desktop 1547 / frontend 230 of 230) | `bcd3a34321`, (this commit) | `artifacts/epic_2/E2.10_cycle_receipt.md` |
| E1.MC | 2026-12-04 | complete (G-E1 8 of 8 rows at `0b57427b47`, row "A file per build" corrected to 54 + Drizzt; the full gate with `slow` 51 of 51 stages, slow tier 370 of 370; the table 10794 rows = the printed number; Run A 24 of 25, C3 left; projections re-measured in `run-plan.md §0a`) | (this commit) | `artifacts/epic_1/E1.MC_cycle_receipt.md` |
| C3 | 2026-12-04 | complete (`scripts/run_tests.sh`: a free test guest first, local when both are held or down, result files and `--usage`; `verify.sh` goes through it unless `--local`; one real webhook reset on test-02, task 2409, new host key in 35 s; verify --quick 40 of 40 on test-01; guest 12.07 s vs here 35.15 s on one crate, busy box) | `49a6ec3b72`, `3d198d59db` | `artifacts/cycle_0/C3_cycle_receipt.md` |
| E2.11 | 2026-12-04 | complete (Allow Vows, a bare `CATEGORY:Internal` row the monk's automatic grant names, converts as `ultimate_magic:internal_flag:allow_vows`: a Vow Monk 20 picks a vow; 37 of 1173 `Internal` unresolved references are this shape, 36 resolved (Pathfinder 3695 → 3663 unresolved, Starfinder 271 → 152); Pathfinder `FOLLOWER:` rows convert, 1449 of 1786 (40 + 2 named defects, 295 in unloaded books): Companion Andoren Falconry granted, `printed rule`; census unreachable 2 → 0, `UNREACHABLE_CARDS` removed; data in place from 3 committed maps, 1854 rows; root 8768 / desktop 1547 passed) | `1c8ae58ede`, (this commit) | `artifacts/epic_2/E2.11_cycle_receipt.md` |
| E2.12 | 2026-12-04 | declined (attempt 1, r8: 0 of 10 classes has an engine class list; the lists must go to `data/rules_tables/` and the card holds no `data` token while E3.6 r5 holds the lock; the lead picks: grant `data`, or order E2.12 after E4.1) | (this commit) | `artifacts/epic_2/E2.12_cycle_receipt.md` |
| E2.12 | 2026-12-05 | partial (attempt 2, r9, data lock held 00:14 – end: 7 class lists to `data/rules_tables/` by script from a 3651-row map (E0.6 census, base or Standard-Summoner grants, books held, package keys); Guardian Naga, Spirit Naga, Sorcerer/Cleric (Arcane) read Sorcerer + Cleric; `diagnose_tabled_caster_known_counts` refuses one past the table, a `spells_known` grant lifts it: engine 10 of 10, hub path 6 of 10; the other 4 reach no class chassis (found E2.13); GRANT_TARGETS lists the 10; G-W5 PASS; root 8786 / desktop 1548 passed on test-01) | `de48cb1b1a`, (this commit) | `artifacts/epic_2/E2.12_cycle_receipt.md` |
| E2.12 | 2026-12-05 | blocked-escalated (attempt 3, r9 re-dispatch, base `0bfc1c5d32`: no code change; attempt 2's remainder is the hub half of guardian_naga, spirit_naga, sorcerer_cleric_arcane, psychic_detective; the oracle makes all four host-only classes (naga race, creature kit, Investigator archetype), so E2.13's "Human of each" acceptance needs a fabricated chassis; operator ruling needed, options in the receipt) | (this commit) | `artifacts/epic_2/E2.12_cycle_receipt.md` |
| E8.3 | 2026-12-05 | complete (r5: a section per spell level with known N of M from the engine's spells-known rows; component codes served from the converted rule's Components line, 2481 rows, 36 without, each named with its PCGen line; census E8.3 rows 3 -> 0; E8.1's ingest-cache count 518 unchanged, each named with its PCGen line; a COMPS-only data write reverted, it would replace the PCGen row in 480 converted rules; UI smoke row green; root 8786 + desktop 1554 passed, 0 failed) | `810ccc57f6` | `artifacts/epic_8/E8.3_cycle_receipt.md` |
| E2.13 | 2026-12-05 | complete (r10, D-28 scope: an Investigator with the Psychic Detective archetype saves at level 1, a third 1st-level Psychic Detective spell is refused in the hub, a `spells_known:psychic_detective:1` grant admits it; the engine reads the template's `SpellcastingLevels` rule from the held set, no chassis number made up; E2.12's hub test 7 of 10, the 3 host-only classes wait on the operator; root 8787 / desktop 1548 passed on guest test-01) | `44abf227fa`, (this commit) | `artifacts/epic_2/E2.13_cycle_receipt.md` |
| E2.8 | 2026-12-05 | complete (r10: `IgnoreFeatBudget` and `IgnoreAbilityBudget` removed from the engine refusals, the print and the screen; the acceptance count 28 → 0 with the two old values named only in the one ledger reader and its tests; a character saved with a switch on loads, keeps its pick and is one over (D-2); `OVERRIDE_TOGGLES` 12 → 10; desktop 1564 passed on guest test-01, frontend 230/230; 1 fence exit, `scripts/slow-tier.tsv`) | `a655a53662`, `ccd68a17df` | `artifacts/epic_2/E2.8_cycle_receipt.md` |
| E2.MC | 2026-12-05 | complete (r10: G-E2 7 of 7 rows and DoD rows 1 to 4 at `61b2d70b4a`; the full gate 51 of 51 stages on a fresh guest test-01, 0 failed suites; the census prints 0 `unreachable` lines over 1326 sites; 2 of 2 pick-twice smoke rows green on this box, the guest cannot start the app; no code changed) | (this commit) | `artifacts/epic_2/E2.MC_cycle_receipt.md` |
| C5 | 2026-12-05 | complete (r11: after a `Create the campaign folder` pick, `run.mjs` reads the campaign path the screen shows and fails the row naming it and the run's data root when it is outside, removing the folder only if this run made all of it (`lib/folderPickGuard.mjs`, its test red then green); the path and Return go to the dialog only while it holds X focus (no window manager under Xvfb); the 3 campaign rows 3/3 green, `ls -A ~` equal; negative proof red with both paths; `verify --quick` 39 of 40 on test-01, `slow-list-check` red from E3.8's `0663061c36`, reported) | `0e468a9175` | `artifacts/epic_c/C5_cycle_receipt.md` |
| E6.2 | 2026-12-05 | complete (r11: `list_ability_options` reads a Starfinder character under its own game system: an operative 2 is granted 1 exploit, with the package's exploits listed and gated; a creation-made character's choices are charged to their pools; add and remove refuse a non-Pathfinder character and save nothing. Pathfinder ability tests unchanged: root 35 of 35, desktop 14 of 14; root `--workspace` 194 result lines 0 FAILED; desktop suite 0 FAILED) | `c5cb565faa` | `artifacts/epic_6/E6.2_cycle_receipt.md` |
| E6.3 | 2026-12-05 | complete (r11: the Starfinder sheet's Abilities button opens the AbilitiesTab bar with the one sub-tab the engine serves it, Class Features, over `list_ability_options`; Add and Remove call the engine's commands and show their refusal. Smoke row `sheet-abilities-starfinder-class-features-pick-one` 1/1 green (RED: no element named 'Abilities'); frontend 231/231) | `2833b4b736` | `artifacts/epic_6/E6.3_cycle_receipt.md` |
| E8.5 | 2026-12-05 | complete (r12: an item worn or held that gives a spell adds an engine row `item_spell.<item>.<spell>` and a line in the Spells tab's Items section; the converter settles each item's spells with their uses as PCGen reads them; 36 corpus records get the SPELLS tokens their pinned line states, by map file; 1615 of 1615 item-spell rows state their uses (was 503 of 1614); census E8.5 gaps -> 0; UI smoke row green; root 8806 + desktop 1560 passed after one invariant test update; frontend 231/231) | `c580026cbd` | `artifacts/epic_8/E8.5_cycle_receipt.md` |
| E6.4 | 2026-12-05 | partial (r12: the Starfinder sheet's "Feats, spells and gear" dialog changes every class, race and theme pick the engine asks for, count, options and gates refused in the backend; an option is offered only when its gate includes the character (`offer_option_includes`). Census `cannot change` 90 -> 1, 89 sites `ok`, gate not enforced 0; `cannot pick` 161 unchanged. Remaining by mechanism: languages 76, never offered 60, pool with no chooser 11, other 3, cross-class skill 1, ability increases 1; feat-pool counts 5; D-10 count add not built. Smoke row 1/1 green; root, desktop and frontend suites green) | `7f66164bf0` | `artifacts/epic_6/E6.4_cycle_receipt.md` |
| E8.6 | 2026-12-05 | complete (r12: the printed spell page: per spell level the engine's per day and that many tick boxes (D-19); a caster who knows spells prints N of M known (engine row); each spell with its component codes; a part "Spells from items" with each item spell's rule and a tick box per daily use (per-day rules only); wizard, sorcerer and helm tests green, 4 passed; desktop 1560 passed, 0 failed; census E8.6 rows 2 -> 0; retro incident 1 (files_you_own.py splitlines crash)) |
| E6.4 | 2026-12-05 | partial (r12 attempt 2: a Starfinder race's bonus languages are a pick: `discover` turns a held `Languages` offer into a `language` slot over the package's language records with the offer's tag, made at creation and changed in the sheet dialog, count and tag refused in the backend. Census `cannot pick` 161 -> 85 (76 language sites -> `ok`), `cannot change` 1; desktop suite `1323 passed; 0 failed` (guest test-01). Remaining for E6.4 76: never offered 60, pool 11 (the D-10 count add), other 3, cross-class skill 1, ability increases 1; plus count not enforced 5) | `5ad2494107` | `artifacts/epic_6/E6.4_cycle_receipt.md` |
| E3.15 | 2026-12-05 | complete (r12: two weapons in hand read as each hand's attack: the hub's off-hand lookup falls back to the kind's attack row for a copy with only a damage row (the gunslinger's masterwork pistol), an off-hand weapon is light by its size against its wielder's (CRB Inappropriately Sized Weapons), and the comparison reads `two_weapon_<hand>_hand` as that weapon's line; `firearm-attack` and `two-weapon-penalty-not-in-the-weapon-row` cover no row and are deleted (Q-E1.7-5 is mooted: a reading, not a rule; E4.13n holds 107 rows, not 112); 6 rows leave, 3 enter `weapon-attack-total`; differences 10739 -> 10736; root 8805 / desktop 1560 passed; comparison and print 14/14) | `dff82d5060` (`f938d0f533` before the rebase onto `3f710e3b11`), (this commit) | `artifacts/epic_3/E3.15_cycle_receipt.md` |
| E6.4 | 2026-12-05 | partial (r12 attempt 3: the D-10 count add and the pool picks: the Abilities tab's Class Features add and remove take a Starfinder character (count, gate and the Custom tab's `ability_pool` add refused or admitted in the backend; the pick saved as a held record), and the feats dialog, creation and level-up refuse more feats than advancement, feat pools, a class feature naming a feat and the Custom tab's `feat_budget` add allow. Census `cannot pick` 85 -> 74 (11 pool sites -> `ok`), `count not enforced` 5 -> 0, `cannot change` 1; desktop suite `1325 passed; 0 failed` (guest test-02). Remaining for E6.4 65: never offered 60 (16 traced, 44 not traced), other 3, cross-class skill 1, ability increases 1) | `409745ad3f` | `artifacts/epic_6/E6.4_cycle_receipt.md` |
| E3.16 | 2026-12-05 | complete (r12: a bow's Strength penalty on its damage, a sling's Strength, and a composite bow's -2 to hit under its rating on the attack row, named; census names the attack half; 1 comparison row closed (pf_Rogue sling damage), differences 10736 -> 10735; fence exits: the census test, the comparison lists, the inventory row) | `a42ae5eb34` (`fd047c973e` before the rebase onto `81c250ee91`), (this commit) | `artifacts/epic_3/E3.16_cycle_receipt.md` |
| E8.11 | 2026-12-05 | complete (r12: an archetype's granted casting class prints its spell rows: `explain_tabled_caster_spell_rows` reads `granted_casting_levels` (own-class levels left to their own row; one level per class); the Investigator's extract columns take held `SpellCell` rules, so the Psychic Detective has no extract row; the printed page and the Spells tab show the rows (tab label fallback `Psychic Detective`). Rules giving tabled-caster levels: 15 = 1 template + 4 Vigilante archetype (covered, tested) + 5 Inner Sea Gods (owned class) + 5 monster (STC-47, D-28). Root 8818 / desktop 1572 passed, 0 failed, frontend 231/231, guest test-02; retro incident 1, correction 1) | `2d8e6eaef2`, `7e9d1d5a8a`, (this commit) | `artifacts/epic_8/E8.11_cycle_receipt.md` |
| E3.MC | 2026-12-05 | partial (r12 attempt 1: the full gate on a fresh guest at `14a8a7f16f`: 47 of 51 stages pass; red: the slow list (E8.6's test, closed by `06155eee37`), the slow tier (ran nothing; at `370bfc2e31` root 98 of 99, desktop 275 of 276), the corpus sweep (17 findings) and the rule package check (33 problems), the last two and one slow test E8.5's; one slow desktop test of Epic 3 red since E3.14 (a carried dagger's thrown damage row); DoD row 6: 4 firearm records print `Misfire —` though the pinned data states `FUMBLERANGE`; G-E3's named tests pass, 5 of 5 smoke rows green, the printed weapon block read; discovered E3.17, E3.18, E8.12; retro incident 4, correction 2) | (this commit) | `artifacts/epic_3/E3.MC_cycle_receipt.md` |
| E8.MC | 2026-12-05 | partial (r12 attempt 1: the full gate on a fresh guest at `9d7d6822a7`: 47 of 51 stages pass; red: the slow list (E8.11's test, listed here; `test_inventory.py check` now fails on an unlisted slow test), the slow tier (ran nothing; at `ed9262c41e` 374 of 376, red `package_on_disk_is_fresh_and_clean` (E8.12) and one desktop test (E3.18)), the corpus sweep (17 findings) and the rule package check (33 problems), both E8.12; G-E8 6 of 6 rows on the surface census after two stale E2.6 probes were moved (gap rows 2 -> 0 of 107; `spell-fields.tsv` keeps 524 named rows, the lead may rule); 12 of 12 spell smoke rows; three printed pages read; found E8.13, a sentence on the Spells tab that denies the per-day numbers under it) | `2f3c5e9b4f`, `948f430611`, `cb0ec13f5a` | `artifacts/epic_8/E8.MC_cycle_receipt.md` |
| E3.17 | 2026-12-05 | complete (r13: a firearm's `FUMBLERANGE` is its misfire where no `SPROP` states one, in `convert.rs` and `firearm_lines_from_oracle.py`; 4 Inner Sea World Guide records written in place from the map; the map check names no `FUMBLERANGE` record (52 of 69 with both lines, 17 named, 0 unexplained); the print test reads `Misfire 1 · Capacity 1` under the Pistol; root 8819 / desktop 1572 passed on guest test-02; the converter's `--check` FAIL is E8.12's 33, unchanged) | `ec8ea70b65` | `artifacts/epic_3/E3.17_cycle_receipt.md` |
| E3.18 | 2026-12-05 | complete (r13: the slow test `worn_vs_carried_a_carried_item_moves_no_number_on_the_sheet` red since E3.14 — the hub filed a carried dagger's thrown damage total as `the equipped Dagger (Thrown)`, an in-hand row; now it says carried and closes with `CARRIED_WEAPON_ROW_NOTE`, as the carried thrown attack rows do, so the helper sets it aside unchanged; slow desktop tier 276 -> 277 of 277 (test-01 before, test-02 after); desktop 1578 passed; retro rework 1) | `44697bd0c3` | `artifacts/epic_3/E3.18_cycle_receipt.md` |
| E8.13 | 2026-12-05 | complete (r13, `5a9d3a5261`: the Spells tab's first line no longer says slot totals are not computed above the engine's per-day lines; spellsTabOpening names only the missing save DC, and spells per day only when no section prints one; spellsTabModel test RED (missing export) -> green; smoke row forbids the old sentence, 1/1 green (local: test-02 held; test-01 has no Xvfb); frontend 231/231 on guest test-01; audits clean) | (this commit) | `artifacts/epic_8/E8.13_cycle_receipt.md` |
| E3.MC | 2026-12-05 | partial (r13 attempt 2: the full gate with the slow tier on a fresh guest at `7eed21f1a8`: 50 of 51 stages pass, 0 `test result: FAILED` lines, slow tier root 99 of 99 and desktop 277 of 277; attempt 1's four red stages green; the one red is `sf-sheet-rules-check`, 2 Starfinder package files `stale on disk` since E6.4's `6896a61271`, not this epic's; G-E3 holds: the named tests, 5 of 5 smoke rows, the printed Pistol reads `Misfire 1 · Capacity 1`; DoD rows 5 and 6 hold; discovered E6.10; retro incident 2, correction 1) | (this commit) | `artifacts/epic_3/E3.MC_cycle_receipt.md` |
| E8.MC | 2026-12-05 | partial (r13 attempt 2: the full gate with the slow tier on a fresh guest at `25352ac62a`: 50 of 51 stages pass, 0 `test result: FAILED` lines, slow tier root 99 of 99 and desktop 277 of 277; attempt 1's four red stages green (E8.12, E3.18); the one red is `sf-sheet-rules-check`, 2 Starfinder package files E6.4 wrote from a map file (`6896a61271`), confirmed by a fresh conversion on the guest that gives the exact inverse of that commit: card E6.10, lane systems; G-E8 6 of 6 rows, census 0 gap rows of 107, 12 of 12 smoke rows, the first sentence of the Spells tab read after E8.13, three printed pages read; the row now waits on E6.10; `artifacts/epic_8/E8.MC_cycle_receipt.md`) |
| E6.10 | 2026-12-05 | complete (r14, `0ff7a8b3d8`: the converter writes E6.4's two facts: a misspelt class-level variable table (`TechnomacerLVL` -> `TechnomancerLVL`, plus the oracle's archetype-gated second contribution) and a category filled only by Internal choosers offers the records they list (Bellflower Training Feat, 7 feats; Close Combat resolves to the COM support copy); 4 package files by map (`_pool_members`, `_report`, `_tokens`, one `_vars`); `sf-sheet-rules-check` PASS, `sheet-rules-check` PASS, corpus-sweep 0 findings; census 285 rows identical; `verify.sh --quick` now runs the three package checks when `data/` differs from develop's fork point (retro key closed); root-full 6969, ingest-full 1856, desktop 1578 passed, 0 FAILED; retro: resolution 3, incident 2) | `artifacts/epic_6/E6.10_cycle_receipt.md` |
| E3.MC | 2026-12-06 | complete (r14 attempt 3 at `4568fd029b`: the full gate with the slow tier 51 of 51 stages on a fresh guest test-01, run by E8.MC of this run and cited (result `20261206T044250Z-1412709`, 6962 s, 0 `test result: FAILED` lines, slow tier root 99 of 99 and desktop 277 of 277, `sf-sheet-rules-check` `verdict=PASS`); this card ran the Epic 3 rows of G-E3: 41 of 41 named tests ok (root lib 28, ingest 3, desktop 5, desktop slow 5; local, both guests held), frontend 231/231 files, 5 of 5 smoke rows green, the printed weapon block read and equal to attempt 2's; DoD rows 5 and 6 hold; audits OK; retro: incident 1; lane gear swept, 20 of 20 entries removed) | the receipt commit | `artifacts/epic_3/E3.MC_cycle_receipt.md` |
| E6.MC | 2026-12-06 | complete (r14 at `4568fd029b`: its own full gate with the slow tier on a fresh guest test-02, 51 of 51 stages, 0 `test result: FAILED` lines, slow tier root 99 of 99 and desktop 277 of 277, `sf-sheet-rules-check` verdict=PASS; G-E6 as amended 3 of 3 checks: the census prints 285 rows equal to the committed file, 27 open (E6.4 17, E6.5 10: the 27 of `../stc-47-intake.md` item 10), the census test `1 passed`, 4 of 4 Starfinder smoke rows; DoD row 14 as amended holds; Epic 6 is 6 of 6; retro incident 1) | (this commit) | `artifacts/epic_6/E6.MC_cycle_receipt.md` |
| E8.MC | 2026-12-06 | complete (r14 attempt 3 at `4568fd029b`: the full gate with the slow tier on a fresh guest test-01, 51 of 51 stages (result `20261206T044250Z-1412709`, 6962 s), 0 `test result: FAILED` lines, slow tier root 99 of 99 and desktop 277 of 277, `sf-sheet-rules-check` `verdict=PASS` after E6.10; G-E8 6 of 6 rows; 12 of 12 spell smoke rows (11 on the first run; the print row's save window did not take the runner's key, green alone on a second run; incident `native-dialog-dropped-keys`); three printed pages read, the same text as attempt 2; DoD rows 17 and 18 hold; Epic 8 13 of 13; Run B 55 of 55, its report in `run-plan.md §0b`; no code, no data) | the receipt commit | `artifacts/epic_8/E8.MC_cycle_receipt.md` |
| E7.1 | 2026-12-06 | complete (r14: `bash scripts/verify.sh --release -j 6 --show-actuals` at `aac8273fdf`, on this box: 51 of 51 stages, `RESULT: PASS`, 0 `test result: FAILED` lines, no `stale` note; root-lib 3284, root-full 6969, ingest-full 1856 in 176 programs, desktop 1578, slow tier 99 of 99 and 277 of 277, frontend 231 of 231 files; seven floors written; UI smoke 38 of 38 green in one run, after a stale corpus bundle in the lane tree was made again; the class spell census file was stale (exit 1) and is written again, 63,330 rows; G-CL 6 of 6 rows; retrospective written and cited; sweep: 8 worktrees, 60 local branches, 1 remote branch, 13 build folders and files removed; 3 findings for the lead, the first for E7.5: the release check leaves its tree dirty; retro incident 3, correction 1) | `aac8273fdf`, `11314d3454`, (this commit) | `artifacts/epic_7/E7.1_cycle_receipt.md` |
| E7.2 | 2026-12-06 | complete (r14: the final `release-notes.md`, commit `14c62b287c`; sentinel count 0; `resolve_release_notes.py` prints the notes' path; `validate-tranche-notes.py` `"status": "ok"`; release tools' tests 63 + 9 OK; `verify.sh --local --only doc-links --only test-inventory --only package-name-guard` 3 of 3 PASS; no cargo) |
| E7.3 | 2026-12-06 | complete (r14: `scripts/architecture_truth_up.py --integration-target develop --receipts-md $PKG/receipts.md --bundle STC-45` on a clean tree at `c2309a07d4`: exit 0, "docs touched: none" (the README index regex reads 0 rows, a fourth recurrence; retro correction `truth-up-maps-zero-docs`); hand-mapped: 10 of 16 docs edited (corpus-ingest, desktop-app, getting-started, overview, persistence, release-pipeline, rules-data-tables, rules-engine, status, testing) in `6e3b23abdf`, `0c80e73a4b`, `fb1f391960`; claims critic: 33 claim groups over 98 added lines, 0 false in the final lines (one imprecise line fixed in `fb1f391960`); doc-links, test-inventory and package-name-guard pass; audits OK; receipt `artifacts/epic_7/E7.3_cycle_receipt.md`) |
| E7.4 | 2026-12-06 | blocked-escalated (r14: precondition clean, HEAD = `origin/tranche-45` = `538c65ec93`; `scripts/graphify-update.py` → graphify exit 1 "no graph found" (the graph lives only in the lead checkout), failure block appended to `receipts.md` with an `indexed_sha` block: `dbf1b52b66` ≠ `538c65ec93`; a `cp -a` copy in the lane tree re-detects 126519 of 137984 files as new (full re-extraction; no LLM key in the agent env), deleted unchanged; never `--force` or `graphify update`; retro incident 1) | `artifacts/epic_7/E7.4_cycle_receipt.md` |
| E7.4 | 2026-12-06 | complete (r15, acceptance as amended by `decisions.md` D-32: precondition clean, HEAD = `origin/tranche-45` = `5325cce729`; `scripts/graphify-update.py` → graphify exit 1 "no graph found" in 0.3 s, failure block appended to `receipts.md` plus an r15 `indexed_sha` block naming `dbf1b52b66` (the lead checkout graph, read-only, unchanged); the graph refresh is `forward-scope-register.md` P-11; never `--force`, `graphify update` or `extract`; no write in the lead checkout) | `artifacts/epic_7/E7.4_cycle_receipt.md` |
| E7.5 | 2026-12-06 | in-progress (r15: §11 step 7 scan re-run with the exemption narrowed to E7.5 - `awk` over `kanban.md`: 91 card rows, 0 not `complete` other than E7.5; the PR `tranche-45 -> develop` follows this commit) | (this commit) | `artifacts/epic_7/E7.5_cycle_receipt.md` |
| E7.5 | 2026-12-06 | complete (r15: PR #437 `tranche-45 -> develop`, 7 of 7 checks green at `8cf3fb6f43`, merged with `--merge --match-head-commit` as `d1b09d89f4`; `publish-tester-release.yml` run 47656153357 on develop: success, macos/linux/windows 3 of 3, Finalize release success, alpha v0.45.177; the merge deleted `origin/tranche-45` (delete_branch_on_merge), this commit re-creates it one docs commit ahead of develop; retro incident 1) | (this commit) | `artifacts/epic_7/E7.5_cycle_receipt.md` |

## Epic reports

### Epic 0 — instruments and censuses (written by E0.MC, 2026-12-04; attempt 1 not closed, attempt 2 closed)

**Attempt 2 (closed).** 12 of 12 cards (`awk -F'|' '$2 ~ /^ E0\./ && $5 ~ /complete/' kanban.md | awk 'END{print NR}'`).
`bash scripts/verify.sh -j 6 --show-actuals` with one `--only` for every stage but `slow`, at `09a51b70b5`: **50 of 50
stages pass**, 0 `test result: FAILED` lines (`artifacts/epic_0/e0.mc/verify_attempt2.log`). Both attempt-1 reds this
card could prove are green: `frontend-test` 230 of 230 files (C4), `slow-list-check` 370 listed tests. Stage `slow` was
not run here: its last run is E5.MC's at `3daadb369e` (root 98 of 98, desktop 271 of 272) and the one red test is
E3.10's (`todo`). The four script censuses were run fresh at `09a51b70b5` and equal their committed files
(`e0.mc/census_checks_attempt2.log`). **G-E0 row E0.4 was corrected, not met as first written:** 5 of the 6 floors
read behind the measured values (3220 / 3238, 6900 / 6918, 1838 / 1846, 175 / 176, 1532 / 1537; frontend 230 = 230),
all upward, from tests later cards added. The file is under `gate`, which this card does not hold; E7.1 does, and its
card now says it writes them. The lead may overrule and send a `gate` card instead. Timing row added below. Retro for
Epic 0's actors plus C4 (Python over `docs/retro/events/stc45-e0.*.jsonl` and `stc45-c4.jsonl`): 37 events, of which
correction 14, incident 11, verification 9, resolution 2, rework 1. Lane sweep: found 0, removed 0 (lane `main` has
cards left).

The attempt-1 report follows as it was written.

**What landed (11 of 12 cards; `awk -F'|' '$2 ~ /^ E0\./ && $5 ~ /complete/' kanban.md | awk 'END{print NR}'` → 11).**
The wait helper (`scripts/wait_for.py`), the `busy` mark in `scripts/test_timing.py`, the run script that reads the
board at each wave with the closure list in its prefix, six baseline values, five censuses with their committed files
(`book-census.tsv`, `class-spell-lists.tsv`, `multiclass-members.tsv`, `pcg-line-routing.tsv`, `equipment-names.tsv`
+ `equipment-unmatched.tsv`), the class-feature census re-run, and `run-plan.md`.

**Censuses re-run by E0.MC at `8014cb24d7`** (`artifacts/epic_0/e0.mc/census_checks.log`; the cargo ones in the receipt):

| Census | Fresh run against the committed file | `--check` |
|---|---|---|
| Books | equal (186 rows) | exit 0 |
| Class spell lists | `current` (61733 rows) | exit 0 |
| Multiclass members | `cmp` equal; `1 passed` | no `--check` (a cargo test) |
| `.pcg` lines | `cmp` equal (89 rows) | exit 1: 11 `custom-wrong` rows, owned by G-E4 "Fields" |
| Equipment names | `cmp` equal, both files | exit 1: 1780 list (a) rows and 1 list (b) row, owned by G-E4 "Names and matching" |
| Class features | 1329 sites, the same counts by state; 6 of 1329 sites carry a different PI sub-cause since E2.1 | `1 passed` |

**The seven process changes (DoD row 15): 7 of 7 exist; 6 of 7 with a test or a schema field.** Change 3 (price a
card by class) is a planning rule the retrospective itself calls "not a mechanism"; it is applied (the censuses
count per kind, `run-plan.md` prices per cargo class) and has no test. The receipt lists each with its command.

**The full gate is not green.** At `8014cb24d7`: 48 of 50 stages pass; `frontend-test` and `slow` fail. Both are in
`## Open blockers` and have cards (C4, E3.10).

**Timing table so far** (every row is one sample on a busy box unless it says otherwise; none taken with
`test_timing.py`, so none has a JSON `busy` field):

| What | Seconds | Where it comes from | Box |
|---|---|---|---|
| Class-feature census, one test | 1405.44 | E0.10, the test's `finished in` line | busy (2 other lanes, an orphan copy) |
| Class-feature census, one test | 829.15 | E0.MC, the test's `finished in` line | 1 other cargo process |
| Multiclass census, one test | 1.29 / 0.35 | E0.7 / E0.MC, `finished in` | warm |
| Full gate, six stages | 2181 | E0.P, from E0.4's run | busy |
| Full gate, all 50 stages | 6048 | E0.MC: `long_run_results.txt`, 1796368884 − 1796362836; cold build folder, shared compile cache | 1 – 2 other cargo processes |
| Every stage but `slow` (50 stages) | 6564 | E0.MC attempt 2: the run's own retro event (`duration_seconds`); warm build folder of this tree, shared compile cache | busy: 1 other cargo process at each poll |
| Stage `slow` alone (root 98 + desktop 269 tests) | 4013 | E0.MC: `long_run_results.txt`, 1796373502 − 1796369489; warm | 1 other cargo process |
| Class spell census | 21.5 | E0.6 (`time`) | — |
| PCGen export, one character | 45.0 (`.txt`), 61.2 (PDF) | E0.P | busy |

**Retro counts for Epic 0's actors before E0.MC** (`stc45-e0.*`; Python over `docs/retro/events/stc45-e0.*.jsonl`,
19 events): correction 10, incident 6, verification 2, rework 1. E0.MC adds correction 3, incident 4.
Whole window since 2026-12-03, all actors (`python3 scripts/retro.py summary --since 2026-12-03 --json`, saved as
`artifacts/epic_0/e0.mc/retro_summary.json`, taken before E0.MC's own events): 123 events; correction 41,
incident 35, verification 30, rework 10, note 3, resolution 3, deferral 1.

**Keys that fired more than once:**

- The fence-exit family, 9 events under three keys (`files-you-own-fence-exit` 4, `fence-exit-new-file` 3 of which 2
  are Epic 0's, `fence-exit-new-test-file` 2). Each is a card logging a new file it had to create, which
  `files_you_own.py` cannot list before the file exists. **E0.MC chooses not to build a check for it:** these events
  are the fence-exit rule working (each exit is named in a receipt), not a failure that recurs. The lead may overrule.
- `stage-red-after-version-bump`, 2 (E0.4, E0.MC): the same two frontend tests. Control: card C4 (a).
- `slow-test-not-listed`, 1 event covering 2 cards (E1.2, E6.1). Control: card C4 (b), a quick-set stage.

### Epic 5 — one editor (written by E5.MC, 2026-12-04; attempt 2, closed)

**What landed (8 of 8 cards; `awk -F'|' '$2 ~ /^ E5\./ && $5 ~ /complete/' kanban.md | awk 'END{print NR}'` → 8).**
MDXEditor and its byte round trip over the editor fixtures (E5.1); wikilinks, image drop, autosave and the 2 MB
read-only limit on it (E5.2); the four campaign tabs mount it (E5.3); the eight plain text boxes of `decisions.md §8`
mount `MarkdownField` (E5.4); the CodeMirror editor and its 11 direct dependencies leave (E5.5); the printed sheet
renders the Markdown of the Biography, the Notes and the campaign text (E5.6), of the Custom record description and
of the GM's rest text (E5.7).

**G-E5, re-run by E5.MC at `3daadb369e`: 5 of 5 rows hold.** No CodeMirror import: 0 files. Out of the package
file: 0 lines. Plain text boxes: `App.tsx` only (the bug report form, D-8). Frontend: `230/230 files`, typecheck
clean. Print: the two Markdown print tests pass inside the slow tier. The 10 files of the `decisions.md §8` field
list each mount the editor. 15 of 15 editor smoke rows are green in one run, and no folder was made outside the
run's data root.

**The full gate is not green, and neither red is Epic 5's.** `bash scripts/verify.sh -j 6 --show-actuals`: 49 of 51
stages pass. `slow-list-check`: `f69afa4291` (lane gear) landed a test marked slow with no list row; E5.MC added the
row (`0c05bbd5a5`) and the stage passes alone. `slow`: desktop 271 of 272;
`character_hub::tests::load_saved_character_carries_every_explanation_detail_verbatim` (59 against 57), card E3.10,
still `todo`. Five baseline floors read stale again (`scripts/verify-baselines.env`, under `gate`).

**Timing table so far — Epic 5's rows** (one sample each; none taken with `test_timing.py`, so none has a JSON
`busy` field; the box state is from `pgrep -x cargo | awk 'END{print NR}'`):

| What | Seconds | Where it comes from | Box |
|---|---|---|---|
| Full gate, all 51 stages | 11236 | E5.MC: `artifacts/epic_5/e5.mc/long_run_results.txt`, 1796404774 − 1796393538; warm build folder | busy at the start (1 other cargo process) |
| Slow tier, the desktop program (222 tests run) | 1787.32 | E5.MC: the `finished in` line of `e5.mc/slow_failure.txt` | busy |
| The Notes and Biography Markdown print test | 21.13 | E5.6, `finished in` | busy (2 other lanes) |
| The Custom record and rest text Markdown print test | 38.47 | E5.7, `finished in` | busy (2 cargo processes) |
| The Improved Critical print test (lane gear's, listed by E5.MC) | 70.69 | E5.MC, `finished in`, warm | 1 cargo process (its own) |
| Desktop app, cold dev build | 736 | E5.3 (`Finished dev profile … in 12m 16s`) | busy |

**Retro counts for Epic 5's actors** (`stc45-e5.*`; Python `json.loads` over `docs/retro/events/stc45-e5.*.jsonl`,
taken before this commit's last events): 32 events; incident 22, correction 6, verification 3, rework 1. Whole
window since 2026-12-03, all actors: `artifacts/epic_5/e5.mc/retro_summary.json`
(`python3 scripts/retro.py summary --since 2026-12-03 --json`).

**Keys that fired more than once in Epic 5:**

- `files-you-own-fence-exit`, 15: each is a card naming a file it had to write that `files_you_own.py` could not
  list (new files, the lock file, the smoke runner). The same reading as Epic 0's: the rule working. No new check.
- `ui-smoke-nativefile-typed-into-app`, 3 (E5.3 twice, E5.4 once; 0 in E5.MC's one run): the typed folder path
  reaches the app, not the chooser, and twice the app made a campaign folder under the home folder. More than
  twice, so it gets a check: **card C5**.
- `slow-test-not-listed`, 2 events over 3 cards in the whole window (E1.2 and E6.1 at E0.MC; `f69afa4291` here).
  C4 (b) built the quick-set stage, and it caught this one, but only when a full or quick gate next ran: a card
  that verifies at "the desktop suite" never runs it. **E5.MC chooses not to build the missing half** (the line
  `python3 scripts/slow_tier.py check` in §6 step 7 for any `.rs` change, or a pre-push hook): the prefix and the
  run script are the lead's files. Named for the lead in the receipt.

### Epic 1 — the test set and the comparison (written by E1.MC, 2026-12-04; closed)

**What landed (8 of 8 cards; `awk -F'|' '$2 ~ /^ E1\./ && $5 ~ /complete/' kanban.md | awk 'END{print NR}'`).** PCGen
exports every printed value and a PDF per character (E1.1); the comparison holds every difference in two committed
lists and one count that only goes down, and fails on a difference the lists do not hold (E1.2); 54 drawn builds, one
per base class, 7 of them multiclass (E1.3), made in PCGen with an export and a PDF each (E1.4); Drizzt as a 55th
file (E1.5); the local samples check, read through `CODEX_SAMPLE_DIR` (E1.6); the difference table, one row per
difference with a mechanism and a card (E1.7).

**G-E1: 8 of 8 rows at `0b57427b47`** (`artifacts/epic_1/E1.MC_cycle_receipt.md`, GREEN, one command per row). Row
"A file per build" was corrected, not met as first written: 55 `.pcg` files against 54 build rows, the 55th being
Drizzt. The comparison prints `62 of 62 builds compared` and the committed number **10794**, equal to the table's
row count (`awk -F'\t' 'NR>1{n++} END{print n}' artifacts/epic_1/difference-table.tsv`); it was 10818 when E1.7
wrote it, and `f69afa4291` cleared 24. 0 `fixable` ledger rows. 0 sample files in the repo.

**The full gate is green, `slow` included.** `bash scripts/verify.sh -j 6 --show-actuals` at `0b57427b47`: 51 of 51
stages, 0 `test result: FAILED` lines (`artifacts/epic_1/e1.mc/verify_full.log`). Slow tier 370 of 370 (root 98,
desktop 272): the desktop test that was red at E0.MC and E5.MC is green. The six floors read 3220 / 3238,
6900 / 6918, 1838 / 1846, 175 / 176, 1532 / 1546, 230 / 230 (recorded / measured): 5 behind, none below (E7.1 writes
them). **Not covered:** the 6 commits that landed after `0b57427b47` (E2.9, E2.10).

**Run A: 24 of 25 cards** (the `Run` column of `kanban.md`; command in the receipt). C3 (lane main) is the one left.
Wall time from r1's start to this report: 29.0 h against the plan's 16.1 h, 1.8 times. The re-measured projections
of runs B, C and D are in `artifacts/epic_0/run-plan.md §0a`: B 16.8 h, C 58.7 h at least, D 4.2 h; none past 7 days.

**Timing table so far — Epic 1's rows** (one sample each; none taken with `test_timing.py`, so none has a JSON
`busy` field):

| What | Seconds | Where it comes from | Box |
|---|---|---|---|
| Full gate, all 51 stages | 10535 | E1.MC: `artifacts/epic_1/e1.mc/long_run_results.txt`, 1796429591 − 1796419056; warm build folder, shared compile cache | busy (1 other cargo process at the start; another lane's `verify.sh` started during the run) |
| Stage `slow` alone (root 98 + desktop 272 tests) | 4451 | E1.MC: `stat -c '%W %Y'` of the stage's log, 1796425810 − 1796421359; warm | busy |
| Root comparison, 62 builds (4 tests) | 17.20 | E1.MC, `finished in`, warm | quiet (0 other cargo processes) |
| Desktop comparison of the committed characters (the slow gate) | 1467 – 1702 | E1.5 and E1.7 receipts, four runs | busy |
| One PCGen export, two launches | 88 | E1.5 receipt | busy |
| 54 characters in PCGen, 6 JVMs | about 2400 (ESTIMATE: E1.4's "≈ 40 min") | E1.4 receipt | busy |

**Retro counts for Epic 1's actors** (`stc45-e1.1` … `stc45-e1.7`; Python `json` over
`docs/retro/events/stc45-e1.*.jsonl`, before E1.MC's own events): 20 events; incident 10, correction 7,
verification 2, resolution 1. E1.MC adds correction 3, incident 1. Whole window since r1's start, all actors
(`python3 scripts/retro.py summary --since 2026-12-03T14:00:00 --json`): 171 events; incident 69, correction 55,
verification 36, rework 7, resolution 3, deferral 1.

**Keys that fired more than once:** none inside Epic 1 (10 keys, one event each). In the whole window:
`files-you-own-fence-exit` 16, `files-you-own-not-closed` 4, `fence-exit` 4, `fence-exit-new-file` 3,
`ui-smoke-nativefile-typed-into-app` 3 (its control is card C5), and four keys at 2. The fence-exit family is the
one E0.MC chose not to build a check for; at 16 on one key that choice is the lead's to restate or reverse
(`workflow-instruction.md §10` item 1). Epic 1's own two process slips that a later card could meet again:
the desktop gate's regeneration path stopping at the first build (E1.4; E1.5's test
`pcg_import_parity_desktop_every_build_is_compared_before_the_gate_fails` is the control and is green), and a check
command that rewrote the tracked run script (E1.7; no control, one event).

**Lane sweep:** lane `tests` has no card left. Found 2, removed 2 (the lane's build folder, 18 G, and E1.MC's log
folder). The tree and branch stay for E7.1.

### Epic 2 — counts, adds and picks (written by E2.MC, 2026-12-05; closed)

**What landed (14 of 14 cards; `awk -F'|' '$2 ~ /^ E2\./ && $5 ~ /^ complete *$/' kanban.md | awk 'END{print NR}'` → 14).**
A redacted identifier keeps a neutral name, and the converter and the readers accept it (E2.1, E2.2); the seven
converter sites and the six engine-gate sites become reachable (E2.3, E2.4); a Custom tab add raises the feat and
ability-pool maximum (E2.5); spells known, spellbook adds and skill points are refused past their maximum in the
backend (E2.6); a grant's note prints on the math sheet for six targets (E2.7); the two count switches are removed
and an old file loads as one over (E2.8); a repeatable pick counts once per copy and shows `x2` on the tab and the
print (E2.9, E2.10); the Monk's vow gate is converted and the unreachable-card list leaves (E2.11); the known count
of the ten tabled casters is policed in the engine, and in the hub for 7 of them (E2.12, E2.13; D-28).

**G-E2, re-run by E2.MC at `61b2d70b4a`: 7 of 7 rows hold.** The census prints 0 `unreachable` lines over 1326
choice sites (reachable 1035, own sub-tab 224, removes picks 30, granted 25, printed rule 10, data gap 2).
`UNREACHABLE_CARDS`: 0 lines under `src`. The two switch names: 4 lines, all in the old-file reader and its tests.
The old-file test, the eight backend refusal tests, the note test and the pick-twice tests pass by name. 2 of 2
pick-twice smoke rows are green, and the screen reads `+1 Natural Armor x2`.

**The full gate is green.** `scripts/run_tests.sh --clean -- bash scripts/verify.sh --local -j 6 --show-actuals`
on a fresh guest test-01: 51 of 51 stages, 0 failed suites; the slow tier with it (root 99 of 99, desktop 272 of
272). Five baseline floors read stale (`scripts/verify-baselines.env`, under `gate`). The 4 commits of lane gear
that landed after `61b2d70b4a` did not run through it.

**Timing table so far — Epic 2's rows** (one sample each; none taken with `test_timing.py`, so none has a JSON
`busy` field):

| What | Seconds | Where it comes from | Box |
|---|---|---|---|
| Full gate, all 51 stages, cold | 6989 | E2.MC: the door's result file `20261205T083822Z-865674`, `seconds`; a fresh guest | guest test-01, nothing else on it |
| Slow tier, the root program (49 tests run) | 1281.43 | E2.MC: the `finished in` line, `e2.mc/gate_named_tests.log` | guest test-01, inside the gate |
| Slow tier, the desktop program (223 tests run) | 1133.03 | E2.MC: the `finished in` line, same file | guest test-01, inside the gate |
| The class-feature census alone | 706.31 | E2.MC: `finished in`, `e2.mc/census.log`; warm | guest test-01 |
| The class-feature census alone, on this box | 1195.78 to 1355.62 | E2.9 and E2.11: `finished in`, 3 runs | busy (another lane's cargo) |

**Retro counts for Epic 2's actors** (`stc45-e2.*`; Python `json.loads` over `docs/retro/events/stc45-e2.*.jsonl`,
14 files): 37 events; incident 15, correction 11, verification 7, rework 4. Whole window since 2026-12-03, all
actors: `artifacts/epic_2/e2.mc/retro_summary.json` (`python3 scripts/retro.py summary --since 2026-12-03 --json`).

**Keys that fired more than once in Epic 2:**

- `files-you-own-not-closed`, 5 (E2.1 to E2.5), with `fence-exit` 2, `fence-exit-registration-files` 1 and
  `files-you-own-misses-engine-definitions` 1: 9 events of one class under four spellings. Each is a card naming a
  file it had to write that `files_you_own.py` could not list: the script lists files that mention a symbol, not a
  new fixture, a second call site or the data a map edits. The same reading as Epic 0's and Epic 5's
  `files-you-own-fence-exit`: the rule working. **E2.MC chooses not to build a check**; what it would take is one
  spelling for the key, which is the lead's prefix.
- Fired once, named because every screen card will meet it: `test-guest-cannot-run-ui-smoke`. The door sends a
  smoke run to a guest, and the guest has no working Xvfb. The fix is in the guest image, outside this repo.

### Epic 3 — gear and weapons (written by E3.MC, 2026-12-05; attempts 1 and 2; closed by attempt 3, 2026-12-06)

**What landed (16 of 19 cards; `awk -F'|' '$2 ~ /^ E3\./ && $5 ~ /^ complete *$/' kanban.md | awk 'END{print NR}'` → 16).**
Drop keeps a container's contents and Discard of a filled one asks "Empty first?" (E3.1); an emptied container joins
its stack (E3.2); every weapon has its iterative attacks, its `+N` and copy terms on each (E3.3, E3.9, E3.10); the
damage and attack ability can change (E3.4, E3.11, E3.12, E3.16); the critical range doubles once (E3.5); range bands,
a firearm's touch band, misfire and capacity are engine rows (E3.6); attacks with no weapon row get one, a thrown
weapon has its second line, two weapons in hand read as each hand's attack (E3.13, E3.14, E3.15); the Weapons tab and
the printed sheet show all of it from the engine rows (E3.7, E3.8).

**The merge check did not close the epic. Three things stand between it and `complete`:**

1. **DoD row 6, 4 firearm records (E3.17).** The printed Pistol of the Swashbuckler/Gunslinger build reads
   `Misfire — · Capacity 1`. The pinned data states the misfire of the 4 Inner Sea World Guide firearms as
   `FUMBLERANGE`; E3.6 read `SPROP` only and named them "no Misfire in the PCGen record".
2. **One slow test of this epic is red since E3.14 (E3.18).**
   `worn_vs_carried_a_carried_item_moves_no_number_on_the_sheet`: a dagger in the pack adds the row
   `combat.weapon_damage_total.daggerthrown`. No card from E3.14 on ran the whole slow tier.
3. **The full gate is red in 4 of 51 stages at `14a8a7f16f` (E8.12 for 3 of them).** `slow-list-check` (E8.6's
   unlisted test; closed by lane spells in `06155eee37`), `slow` (ran nothing behind the list check), `corpus-sweep`
   (17 findings) and `sheet-rules-check` (33 problems). The last two follow E8.5's `f265c60e74`, the one commit that
   touched `crates` or `data` since E2.MC's green gate; neither stage is in `verify.sh --quick`.

**What holds.** 47 of 51 stages (root lib 3282, root full 6962, ingest 1849, desktop 1568 passed; frontend 231 files;
clippy 0 warnings). G-E3's tests of E3.1 to E3.8 pass by name. 5 of 5 smoke rows are green; the screen reads
`Discard Backpack for nothing? Empty first?` with Yes, No, Cancel, and the rifle's `Full attack: +9/+4/-1`,
`Band 2 (81-160 ft.): +7/+2/-3`. The printed weapon block is quoted in the receipt. DoD row 5 holds.

**Timing table so far — Epic 3's rows** (one sample each; none taken with `test_timing.py`, so none has a JSON
`busy` field):

| What | Seconds | Where it comes from | Box |
|---|---|---|---|
| Full gate, 51 stages, no slow test ran, after a guest reset | 3039 | E3.MC: the door's result file `20261205T163415Z-2286319`, `seconds` | guest test-01, nothing else on it |
| Four stages (slow list, slow tier, corpus sweep, rule package check), warm | 3285 | E3.MC: result file `20261205T172603Z-2542909` | guest test-01 |
| Slow tier, the root program (49 tests run) | 894.04 | E3.MC: the `finished in` line, `e3.mc/rerun_detail.log` | guest test-01, inside the run above |
| Slow tier, the desktop program (227 tests run) | 1259.40 | E3.MC: the `finished in` line, same file | guest test-01, inside the run above |

**Retro counts for Epic 3's actors** (`stc45-e3.*`; Python `json.loads` over `docs/retro/events/stc45-e3.*.jsonl`,
14 files): 41 events; incident 25, correction 15, rework 1. Whole window since 2026-12-03, all actors:
`artifacts/epic_3/e3.mc/retro_summary.json` (`python3 scripts/retro.py summary --since 2026-12-03 --json`).

**Keys that fired more than once in Epic 3:**

- `slow-tier-not-run` 3 and `slow-test-unlisted` 2: one class, 5 events. A card changes what a slow test reads and
  runs only the slow tests it knows. The control exists (`slow-list-check` in the quick set; the tier in the full
  gate) and fires only at a merge check. **E3.MC chooses not to build a check**: it writes no code. What it would take
  is `python3 scripts/slow_tier.py run desktop` in §6 step 7 for every card that holds `hub`; that is the lead's
  prefix.
- `fence-exit-new-file` 5, `files-you-own-fence-exit` 2, `fence-exit` 2: 9 events of one class under three spellings,
  the same reading as Epic 2's: the rule working.
- Fired once each, one class of 3: `cargo-slot-overrun`, `cargo-slot-overrun-two-door-runs`,
  `cargo-slot-gate-not-enforced`. The door's local fallback counts cargo processes; a second door run started in the
  same minute passes the same count.
- Fired once, new: `data-card-skips-corpus-sweep-and-rule-package-check` (E8.5; found here). A card that writes
  `data/` runs the quick set, and the two stages that read `data/` against the pinned data are not in it.
- `test-guest-cannot-run-ui-smoke`: once here, once in Epic 2. The guest image, outside this repo.

**Attempt 2 (run r13, 2026-12-05): everything of Epic 3 is green; one gate stage of another epic is red.**
18 of 19 cards are complete (`awk -F'|' '$2 ~ /^ E3\./ && $5 ~ /^ complete *$/' kanban.md | awk 'END{print NR}'` → 18;
E3.MC is the 19th). The three things of attempt 1 are closed and were read again in one full gate on a fresh guest at
`7eed21f1a8`, the slow tier in it: the printed Pistol reads `Misfire 1 · Capacity 1` (E3.17); the slow tier is root
99 of 99 and desktop 277 of 277 (E3.18); `corpus-sweep` reads 0 findings and `sheet-rules-check` `verdict=PASS`
(E8.12). 50 of 51 stages pass (root lib 3284, root full 6969, ingest 1854, desktop 1578 passed; frontend 231 files;
clippy 0 warnings); 0 `test result: FAILED` lines. G-E3 holds in its three parts and DoD rows 5 and 6 hold.

**The one red stage is `sf-sheet-rules-check` (E6.10).** `stale on disk: _pool_members.json` and
`stale on disk: _vars/v16b355a43c428daa.json`, `verdict=FAIL problems=2`: the two Starfinder package files E6.4's
attempt 6 (`6896a61271`) wrote from a map file are not what the converter writes. The stage passed at `14a8a7f16f`;
that commit is the only one since that touched `data/starfinder-1e`. E3.MC stays `partial` on it and says so in its
receipt (Rulings 2): nothing of Epic 3 is open, and the lead may close the card over the stage.

**Attempt 2's timing rows** (one sample each, no JSON `busy` field):

| What | Seconds | Where it comes from | Box |
|---|---|---|---|
| Full gate, 51 stages, the slow tier in it, after a guest reset | 7602 | E3.MC attempt 2: the door's result file `20261206T003023Z-388944`, `seconds` | guest test-02, nothing else on it |
| Slow tier, the root program (49 tests run) | 1256.68 | E3.MC attempt 2: the `finished in` line, `e3.mc/r13/gate_named_tests.log` | guest test-02, inside the run above |
| Slow tier, the desktop program (228 tests run) | 1653.55 | E3.MC attempt 2: the `finished in` line, same file | guest test-02, inside the run above |

**Attempt 2's retro counts** (`stc45-e3.*`, Python `json.loads` over `docs/retro/events/stc45-e3.*.jsonl`, 16
files): 47 events; incident 28, correction 16, rework 3. Two more keys have now fired twice in this epic:

- `data-card-skips-corpus-sweep-and-rule-package-check` 2 (E8.5 found by attempt 1; E6.4 found by attempt 2), each
  found only by a two-hour merge check. The warning did not hold. **E3.MC does not build the control** (it writes no
  code; `verify.sh` is under `gate`); E6.10's text carries it as that card's second half: the two package checks and
  the corpus sweep run for every card that changes a file under `data/`, by the quick set or by the `DATA_CARDS`
  verify step.
- `test-guest-cannot-run-ui-smoke` 2 here (3 with Epic 2's): the guest image, outside this repo.

**Attempt 3 (run r14, 2026-12-06): Epic 3 is closed.** 19 of 19 cards are complete
(`awk -F'|' '$2 ~ /^ E3\./ && $5 ~ /^ complete *$/' kanban.md | awk 'END{print NR}'` → 19). E6.10 made the Starfinder
rule package what the converter writes (`0ff7a8b3d8`). The full gate with the slow tier passes 51 of 51 stages at
`4568fd029b` on a fresh guest test-01; E8.MC of this run ran it and E3.MC cites it (the door's result file
`20261206T044250Z-1412709`; the log is copied to `e3.mc/r14/verify_full_cited.log`). E3.MC ran the Epic 3 rows of
G-E3 at the same commit: 41 of 41 named tests, 5 of 5 smoke rows, and the printed weapon block, which reads as in
attempt 2. One retro event: this card started a door run without `CARGO_TARGET_DIR` while both guests were held, so
cargo began to build into the lane tree (killed, removed, nothing used). Lane gear is swept: 20 of 20 entries under
`/home/ubuntu/cargo-target/` removed.

**Attempt 3's timing rows** (one sample each, no JSON `busy` field):

| What | Seconds | Where it comes from | Box |
|---|---|---|---|
| Full gate, 51 stages, the slow tier in it, after a guest reset | 6962 | E8.MC's run, cited by E3.MC attempt 3: the door's result file `20261206T044250Z-1412709`, `seconds` | guest test-01, nothing else on it |
| Slow tier, the root program (49 tests run) | 1056.03 | the `finished in` line, `e3.mc/r14/gate_cited_detail.log` | guest test-01, inside the run above |
| Slow tier, the desktop program (228 tests run) | 1557.93 | the `finished in` line, same file | guest test-01, inside the run above |

### Epic 8 — spells (written by E8.MC, 2026-12-05; attempts 1 and 2; closed by attempt 3, 2026-12-06)

**What landed (10 of 13 cards; `awk -F'|' '$2 ~ /^ E8\./ && $5 ~ /^ complete *$/' kanban.md | awk 'END{print NR}'` → 10).**
A census of what the spell surfaces show, with every gap named by card (E8.1); the add window filters by level,
school and domain (E8.2); the Spells tab has a section per spell level and each spell's component codes (E8.3); a
spellbook caster has "Add to spellbook" and "Copy from a spellbook", the per-day number and the room left per
level, and a spell not castable yet is marked (E8.4); an equipped item's spells are engine rows in an Items section
(E8.5); the printed page has the per-day number with that many tick boxes, the number known, the codes and "Spells
from items" (E8.6); the casting rows of 5 held casters and of 17 casters with none (E8.7, E8.8); psionic powers on
the same surfaces for 14 of 14 classes (E8.10); an archetype's granted casting class prints its rows (E8.11).
Open: E8.12 (the rule package and the corpus sweep after E8.5), E8.13 (a wrong sentence on the tab), E8.MC.

**G-E8, re-run by E8.MC: 6 of 6 rows hold, row 1 on the surface census.** `spell-surface-census.tsv` has 0 gap
rows of 107, after the probes of two things E2.6 built were moved to the files that hold them (2 → 0).
`item-spells.tsv` has 0 of 1615. `spell-fields.tsv` keeps 524 of 4734 rows that name E8.3: records without a
`COMPS` token or a school of their own, each named with its PCGen line (the second arm of E8.3's acceptance); the
app serves codes to 2445 of 2481 catalog rows, and the 36 without have none in the pinned data. The lead may read
row 1 over all three files. The named tests of rows 2 to 6 pass by name; 12 of 12 spell smoke rows are green; the
wizard, sorcerer and item pages were read as text.

**The full gate is red in 4 of 51 stages at `9d7d6822a7`** (a fresh guest test-02;
`artifacts/epic_8/e8.mc/verify_full.log`). `slow-list-check`: E8.11's print test was marked slow and not listed;
closed by E8.MC. `slow`: ran nothing in that gate; at `ed9262c41e` it ran 374 of 376, red
`package_on_disk_is_fresh_and_clean` (E8.12) and one desktop test (E3.18). `corpus-sweep` (17 findings) and
`sheet-rules-check` (33 problems): E8.5 wrote 49 corpus records and changed the converter, and wrote nothing under
`data/sheet_rules`; E8.12. The same four stages E3.MC found from its own fresh gate.

**Timing table so far — Epic 8's rows** (one sample each; none taken with `test_timing.py`, so none has a JSON
`busy` field):

| What | Seconds | Where it comes from | Box |
|---|---|---|---|
| Full gate, 51 stages, cold, the slow stage running no test | 3190 | E8.MC: the door's result file `20261205T180819Z-2604380`, `seconds`; a fresh guest | guest test-02, nothing else on it |
| The slow list check and the slow tier (376 listed tests) | 3366 | E8.MC: result `20261205T190143Z-2690247`, `seconds`; warm | guest test-01 |
| Slow tier, the root lib program (49 tests) | 903.05 | E8.MC: `finished in`, `e8.mc/slow_rerun_detail.log` | guest test-01, inside that run |
| Slow tier, the desktop program (228 tests) | 1313.51 | E8.MC: `finished in`, same file | guest test-01, inside that run |
| The 12 spell smoke rows | 733 | E8.MC: result `20261205T181306Z-2612356`, `seconds`; the app already built | this box, 0 cargo processes at the start |

**Retro counts for Epic 8's actors** (`stc45-e8.*`; Python `json.loads` over `docs/retro/events/stc45-e8*.jsonl`,
11 files): 52 events; incident 31, correction 17, rework 3, verification 1. Whole window since 2026-12-03, all
actors: `artifacts/epic_8/e8.mc/retro_summary.json` (`python3 scripts/retro.py summary --since 2026-12-03 --json`).

**Keys that fired more than once in Epic 8, and one that crossed epics:**

- `slow-test-not-listed`: once here, the third event under this spelling (E0.MC, E5.MC), and Epic 3 logged the same
  class twice as `slow-test-unlisted`. Each time the next full gate ran no slow test at all. **The control is
  built** (`948f430611`): `python3 scripts/test_inventory.py check`, which every card that adds a test runs and
  which is in the quick set, now fails on an unlisted slow test.
- `board-gate-column-missing-sheet`, 3 (one card, E8.5, three dispatches spent before D-30 gave it `sheet`).
  **E8.MC chooses not to build a check:** it belongs in the lead's run script (refuse to dispatch a card whose
  section names a token file when its Gate column lacks the token).
- `fence-exit-new-test-file` 3 and `files-you-own-misses-rendering-components` 2: the same class as the other
  epics' fence-exit keys; the rule working. No check.
- `duplicate-background-test-run`, 2 (E8.10, one event and its consequence): a desktop suite started twice in one
  build folder. No check built; the door's lock is per guest, not per local build folder.
- Fired once, named because it will recur: `census-probe-not-moved-by-closing-card` (a card of another lane closed
  a census gap and left the probe); `dependency-added-to-a-dispatched-card` (E3.MC added E8.12 to E8.MC's row while
  E8.MC ran). `test-guest-cannot-run-ui-smoke`: a third epic; the guest image, outside this repo.

**Attempt 2 (run r13): Epic 8 is green; one stage of another epic is red.** 12 of 13 cards are complete
(`awk -F'|' '$2 ~ /^ E8\./{n++; if ($5 ~ /^ complete *$/) c++} END{print c, n}' kanban.md` → `12 13`); E8.12 and
E8.13 landed. The full gate with the slow tier at `25352ac62a` on a fresh guest test-01: 50 of 51 stages pass
(`awk '/^    (PASS|FAIL)  /' artifacts/epic_8/e8.mc/verify_full_r13.log | awk '{n[$1]++} END{print n["PASS"], n["FAIL"]}'`
→ `50 1`), 0 `test result: FAILED` lines, slow tier 376 of 376 (attempt 1: 374). The four stages attempt 1 found
red are green. The one red stage is `sf-sheet-rules-check`: 2 files of the Starfinder rule package that E6.4 wrote
from a map file (`6896a61271`) are not what the converter writes; a fresh conversion on the guest gives the exact
inverse of that commit's change. Card E6.10 (lane systems), found by E3.MC attempt 2 from its own gate. G-E8 holds
on 6 of 6 rows, 12 of 12 spell smoke rows are green, and the Spells tab's first sentence was read after E8.13.
E8.MC stays `partial` and waits on E6.10; after it, three stages close the card.

| What | Seconds | Where it comes from | Box |
|---|---|---|---|
| Full gate, 51 stages, the slow tier in it, after a guest reset | 7324 | E8.MC attempt 2: the door's result file `20261206T005218Z-451292`, `seconds` | guest test-01, nothing else on it |
| Slow tier, the root program (49 tests run) | 1133.72 | E8.MC attempt 2: the `finished in` line, `e8.mc/gate_named_tests_r13.log` | guest test-01, inside the run above |
| Slow tier, the desktop program (228 tests run) | 1495.11 | E8.MC attempt 2: the `finished in` line, same file | guest test-01, inside the run above |

Retro counts after attempt 2 (`stc45-e8.*`, Python `json.loads` over `docs/retro/events/stc45-e8*.jsonl`, 13 files):
57 events; incident 35, correction 18, rework 3, verification 1.
`data-card-skips-corpus-sweep-and-rule-package-check` has its third event (E8.5; E6.4 seen by E3.MC; E6.4 seen
here). **E8.MC does not build the control** (`verify.sh` is under `gate`); it is the second half of E6.10's card.

**Attempt 3 (r14, 2026-12-06): closed.** E6.10 landed (`0ff7a8b3d8`). The full gate with the slow tier at
`4568fd029b` on a fresh guest test-01 is 51 of 51 stages
(`awk '/^    (PASS|FAIL)  /' artifacts/epic_8/e8.mc/verify_full_r14.log | awk '{n[$1]++} END{print n["PASS"], n["FAIL"]+0}'`
→ `51 0`), 0 `test result: FAILED` lines, slow tier 376 of 376, `sf-sheet-rules-check` `verdict=PASS`. G-E8 holds on
6 of 6 rows; DoD rows 17 and 18 hold. 12 of 12 spell smoke rows are green: 11 on the first run; the print row's
save window did not take the runner's key on a busy box and the row was green alone on a second run. Epic 8 is 13 of
13 cards. Run B is 55 of 55; its report is `artifacts/epic_0/run-plan.md §0b`.

| What | Seconds | Where it comes from | Box |
|---|---|---|---|
| Full gate, 51 stages, the slow tier in it, after a guest reset | 6962 | E8.MC attempt 3: the door's result file `20261206T044250Z-1412709`, `seconds` | guest test-01, nothing else on it |
| Slow tier, the root lib program (49 tests run) | 1056.03 | E8.MC attempt 3: the `finished in` line, `e8.mc/gate_named_tests_r14.log` | guest test-01, inside the run above |
| Slow tier, the desktop program (228 tests run) | 1557.93 | E8.MC attempt 3: the `finished in` line, same file | guest test-01, inside the run above |

Retro counts after attempt 3 (`stc45-e8.*`, Python `json.loads` over `docs/retro/events/stc45-e8*.jsonl`, 13 files):
59 events; incident 37, correction 18, rework 3, verification 1. New in this attempt:
`native-dialog-dropped-keys`, its second event in the whole log, and `pipe-hides-rebase-exit-status` (this card's
own push loop; nothing wrong reached origin). `data-card-skips-corpus-sweep-and-rule-package-check`
has its control since E6.10 (`verify.sh --quick --data-changed` runs the package checks).

### Epic 6 — Starfinder (written by E6.MC, 2026-12-06; closed)

**What landed (6 of 6 cards; `awk -F'|' '$2 ~ /^ E6\./ && $5 ~ /^ complete *$/' kanban.md | awk 'END{print NR}'` → 6).**
A census of every Starfinder class, theme, race and archetype choice, with a verdict and a card for each gap
(E6.1); the ability code takes a game system (E6.2); the Starfinder sheet has an Abilities tab (E6.3); picks can be
made and changed with gates and counts, a free-text pick is a text box, and a repeatable chooser asks twice (E6.4,
closed by the operator at `6896a61271`); the rule package is what the converter writes, and a quick verify on a data
change runs the package checks (E6.10). Cyberpunk RED was deferred by the operator on 2026-12-04 and E6.5 (skill
ranks) moved to STC-47 on 2026-12-05 (`decisions.md §4`, `§15`).

**G-E6 as amended, re-run by E6.MC at `4568fd029b`: 3 of 3 checks hold.** The census prints 285 sites: ok 192,
no record grants it 30, not a class/theme/race/archetype choice 30, granted 5, creation fact 1, cannot pick 26,
cannot change 1. The 27 open rows are the 27 of `../stc-47-intake.md` item 10 (E6.4: 17; E6.5: 10). The census
test passes and prints the committed file byte for byte. 4 of 4 Starfinder smoke rows are green; the tab reads
`Primary fighting style: 0 of 1 spent, 1 remaining` and offers `Blitz` with `Add`.

**What this release does not do for Starfinder:** the player cannot pick or change 27 sites (the drone companion's
16, one ability-increase change, and skill ranks at 10 sites). STC-47 holds them.

**The full gate is green.** `scripts/run_tests.sh --clean -- bash scripts/verify.sh --local -j 6 --show-actuals`
on a fresh guest test-02: 51 of 51 stages, 0 failed suites; the slow tier with it (root 99 of 99, desktop 277 of
277). The stage that was red since `6896a61271`, `sf-sheet-rules-check`, reads `verdict=PASS`. The docs-only
commits after `4568fd029b` did not run through it.

**Timing table so far — Epic 6's rows** (one sample each; none taken with `test_timing.py`, so none has a JSON
`busy` field):

| What | Seconds | Where it comes from | Box |
|---|---|---|---|
| Full gate, all 51 stages, cold | 7038 | E6.MC: the door's result file `20261206T044313Z-1413627`, `seconds`; a fresh guest | guest test-02, nothing else on it |
| Slow tier, the desktop program (228 tests run) | 1586.47 | E6.MC: the `finished in` line, `e6.mc/gate_named_tests.log` | guest test-02, inside the gate |
| The Starfinder choice census alone, warm | 282.44 | E6.MC: `finished in`, `e6.mc/census.log` | guest test-02 |
| 4 Starfinder smoke rows | 915 | E6.MC: the door's result file `20261206T044427Z-1417177` | this box, busy (lane gear's cargo) |

**Retro counts for Epic 6's actors** (`stc45-e6.*`; Python `json.loads` over `docs/retro/events/stc45-e6.*.jsonl`,
6 files): 20 events; rework 9, incident 6, resolution 3, correction 2. Whole window since 2026-12-03, all actors:
`artifacts/epic_6/e6.mc/retro_summary.json` (`python3 scripts/retro.py summary --since 2026-12-03 --json`).

**Keys that fired more than once in Epic 6:**

- The fence-exit class, 4 events under three spellings (`fence-exit` 2, `fence-exit-named-by-the-card` 1,
  `files-you-own-fence-exit` 1): the same reading as Epics 0, 2 and 5, the rule working. **E6.MC chooses not to
  build a check**; one spelling for the key is the lead's prefix.
- Fired once in this epic, a third time in the run: `data-card-skips-corpus-sweep-and-rule-package-check` (E6.4's
  map-file write, seen by E3.MC and E8.MC). **Its control is built** (E6.10): `verify.sh --quick` runs the two
  package checks and the corpus sweep when `data/` differs from develop's fork point.
- Rework 9 of 20, 7 of them E6.4's over six attempts: a first reading of the census or of a pick's shape that a
  second run corrected. No control is proposed; the census is the instrument that caught each one.

## Discovered

(Cards found during the run, each with the card that found it.)

- E8.7, E8.8, E8.9 — found by E8.1 (`artifacts/epic_8/E8.1_cycle_receipt.md`): casters whose casting rows the
  surfaces miss (5), casters the engine emits no casting row for (17), psionic classes (14).
- C4, E3.10 — found by E0.MC (`artifacts/epic_0/E0.MC_cycle_receipt.md`): the full gate's two red stages. C4: the
  0.45 bump did not reach the publish stamp, the version test or the 7 label fixtures, and nothing in the quick set
  checks the slow list (2 unlisted slow tests). E3.10: 2 of 269 listed desktop slow tests are red.
- E5.7 — found by E5.6 (`artifacts/epic_5/E5.6_cycle_receipt.md`): two more Markdown boxes (E5.4) print raw on the
  sheet: the Custom record description (`extras.rs`) and the GM's rest text (`rest.rs`).
- C5 — found by E5.MC (`artifacts/epic_5/E5.MC_cycle_receipt.md`): the smoke runner's native folder pick let the
  typed path reach the app 3 times in Epic 5 and twice made a campaign folder outside the run's data root; no check
  fails the row.
- E3.14, E3.15 — found by E3.6 (`artifacts/epic_3/E3.6_cycle_receipt.md`): two of the three mechanisms the
  difference table routed to E3.6 need `hub`. E3.14: PCGen's second line for a thrown weapon (207 rows), whose damage
  total is computed in `character_hub.rs`. E3.15: the gunslinger's pistol attack (1 row) holds no firearm term; it is
  two weapons in hand and the pistol's size terms.

- E3.16 — found by E3.12 (`artifacts/epic_3/E3.12_cycle_receipt.md`): the composite rating's attack half (-2 to hit
  when Strength is under the rating) and a plain bow's Strength penalty to damage; the attack rows are built without
  the copy's facts, so the card holds `hub`.

- E3.17, E3.18, E8.12 — found by E3.MC (`artifacts/epic_3/E3.MC_cycle_receipt.md`). E3.17: 4 Inner Sea World Guide
  firearms state their misfire as `FUMBLERANGE`, which nothing reads, so the sheet prints `Misfire —` (DoD row 6).
  E3.18: one slow desktop test is red since E3.14 (a carried dagger's thrown damage row), `hub`. E8.12: E8.5's item
  spell lines left `corpus-sweep` (17 findings) and `sheet-rules-check` (33 problems) red; lane spells.
- E8.13 — found by E8.MC (`artifacts/epic_8/E8.MC_cycle_receipt.md`): the Spells tab opens with "Save DCs and slot
  totals are not computed for this build yet." above level headings that print the engine's per-day rows; `sheet`.
- E6.10 — found by E3.MC attempt 2 (`artifacts/epic_3/E3.MC_cycle_receipt.md`): gate stage `sf-sheet-rules-check` is
  red at `7eed21f1a8`; the two Starfinder package files E6.4 wrote from a map file (`6896a61271`) are not what the
  converter writes; lane systems, a `data` card. E3.MC and E6.MC wait for it.

## Open blockers

- **E7.4: SETTLED by the lead's default, `decisions.md` D-32 (2026-12-06): option (c); the graph refresh is `forward-scope-register.md` P-11.** Was: **E7.4 — graphify, last (r14, blocked-escalated).** Acceptance "the graphify receipt holds the indexed SHA = `origin/tranche-45`" is not met:
  the only graph is the lead checkout's (`built_at_commit` `dbf1b52b66`); a lane tree cannot update it incrementally (126519 of 137984 files
  re-detected as new) and the agent has no LLM backend key. **Ruling needed, one of:** (a) the lead runs the graphify skill's `--update` in the
  lead checkout at the tranche-45 tip (or the develop merge commit after E7.5), with Sonnet sub-agents for the changed documents; (b) a backend
  and token budget for `graphify extract` on the lane tree (a full re-extraction; the 2026-12-03 build: 34,054,745 tokens); (c) amend E7.4's
  acceptance to the 2026-11-17 disposition (failure receipt filed, graph stays) so E7.5 can run. E7.5 waits.
- **E2.12 — attempt 3 (r9 re-dispatch, no commit of code).** Blocked on the operator question above (the four host-only casters). E2.12 stays open; E2.13 waits on the same ruling; E2.8 depends on E2.12.
- **E2.4 — attempt 2 (`3075f3658e`, run r6).** D-25 applied: Divine Hunter ~ Otherworldly Companion is `printed rule`;
  `UNREACHABLE_CARDS` names Resonant Power `E2.9` and Vow Monk `E2.11`. **Companion Andoren Falconry is not closed:** its
  line is open, but no converted record grants it (PCGen: `iswg_companionmods.lst:7` `FOLLOWER:AndorenFalconry=1`; the
  converter reads `FOLLOWER:` rows for Starfinder only). The census holds it as `no seed: | E2.4`. **Ruling needed, one of:**
  (a) write scope for `crates/codex-ingest/src/pcgen_import/sheet_rule/companion_mod.rs` and the `data` token, to convert
  the Pathfinder row and write its grant in place; (b) E2.11 takes the site (rename the `no seed:` entry to `E2.11`);
  (c) the site leaves the census population with the oracle lines as its proof. E2.5 waits.
- **Cleared by the lead, 2026-12-04 (D-26):** E2.4 attempt 2 closed 5 of 6 sites; E2.4 is `complete`; Andoren Falconry (no grant: Pathfinder `FOLLOWER:` rows are not converted) is E2.11's. Run r7 goes on from E2.5.
- **Cleared by the lead, 2026-12-04 (D-25):** site 1 → E2.9; site 2 → new card E2.11; sites 3 and 4 → printed rule. E2.4 runs again (attempt 2, run r6).
- **E2.4 — the six engine-gate sites (attempt 1, `dc214ddf8c`).** 2 of 6 closed in the engine (a held record's own
  `!PREABILITY:<itself>` no longer closes its pool line). The census still prints 4 `unreachable` rows, named `E2.4`
  in `UNREACHABLE_CARDS`. None is a variable that lacks a declarer or a contribution (the card's premise). **Rulings
  needed, one for each site:**
  1. **Resonant Power ~ Physical Enhancement.** The gate needs three copies of Transmutation Implement Focus
     (`MULT:YES STACK:YES`, +1 each). `HeldSet.rules` holds a record once. That is E2.9's mechanism. Ruling: (a) this site
     goes into E2.9's acceptance and E2.4 does not wait for it; or (b) E2.9 is moved ahead of E2.4 in the engine lane.
  2. **Vow Monk** (gate `Allow Vows`, a bare `CATEGORY:Internal` row that `CLASS:Monk.MOD` grants; not converted).
     Needs **write scope** for the converter (`crates/codex-ingest/src/pcgen_import/sheet_rule/`, to convert the
     bare row and resolve the reference) and an in-place `data/sheet_rules` edit by script: a new record that the
     Monk class grants, and the Vow Monk gate's `MissingRule` changed to `Rule`, with the licence step. The card
     grants the engine only.
  3. **Divine Hunter ~ Otherworldly Companion** (`PREDEITYALIGN` + `PREALIGN`). The character record carries no
     alignment and no deity, and 0 of 459 deity records carry an alignment. Ruling: (a) a new card in this package:
     alignment and deity on the character (a saved shape) plus deity alignments in the data; or (b) a gate on a
     fact the character does not carry is printed as a rule, and the census counts it as `printed rule`
     (SD-43 E3.34's "or ruled a printed rule").
  4. **Companion Andoren Falconry** (`PRERACE:1,TYPE=Raptor`, on the animal companion). There is no companion record.
     The same choice as 3: (a) a companion record with its race (a new card); or (b) the printed-rule ruling.
  Tried: the engine reading of each gate, and the pinned oracle for each site (receipt "Read"). E2.5 to E2.10 wait,
  because E2.5 depends on E2.4.

- **E3.4 — the damage ability can change (attempt 2, `9bcdcec998`).** 39 of the census's 68 rules are not applied:
  10 attack ability of a held weapon (E3.11, gate —), 3 a bow's Strength (the copy's `EQMOD BOWSTR|n` is kept as text
  and reaches `damage_total` only through `character_hub.rs`'s `copy_facts` call: gate `hub`), 2 mythic feats (Weapon
  Finesse, Guided Hand: their KEY is the base feat's and no input records a mythic tier, so no input can hold them),
  24 attacks with no weapon row (E3.13, gate `hub`). E3.4's row holds no `hub`. **Ruling needed, one of:** (a) E3.4 is
  `complete` with its remainder owned by the discovered cards on the board (E3.11; E3.12 with gate `hub` added and the
  mythic rows ruled in or out of scope; E3.13), so the gear lane goes on to E3.11; or (b) E3.4 gets gate `hub` and a
  mythic ruling and is dispatched again. Tried: attempt 1 (census, 5 feat rules, `2d4+8`); attempt 2 (the 6
  class-feature rows that need no hub and an input that exists).

- **E8.2 — the domain filter (2 of 6 E8.2 census rows), both add-spell windows.** Needs, all three:
  1. **A cargo slot** (1) for the spells lane: the change is Rust and must build, pass clippy and run its tests.
  2. **Write scope** for `src/rules_core/spell_resolver.rs` (`SpellCatalogRow` gains the record's domain levels),
     the generated per-book spell tables that row is read from and their generator
     (`crates/codex-ingest/src/bin/ingest_spells.rs`; the tables carry no domain data today, so this is a
     re-emit of generated Rust, not a corpus regeneration), and `apps/desktop/src-tauri/src/spell_catalog.rs`
     (`SpellCatalogEntryDto`).
  3. **A ruling on scope:** decisions.md §11 says "filters by level, school and domain"; the card says "domain (for a
     class that has domains)", but no domain picker exists, so a character's domains are unknown. Options: (a) for a
     class that has domains, the Domain drop-down lists every domain the offered records name; (b) wait for a domain
     picker (a new card). No §12 default covers it.
  Tried: attempt 1 finished level + school; attempt 2 (no cargo slot) confirmed the data is absent from
  `SpellCatalogRow` and stopped. E8.3 and later spells-lane cards wait on this.
| E0.1 | 2026-12-03 | complete | (this commit) | `artifacts/epic_0/E0.1_cycle_receipt.md` |
| E0.2 | 2026-12-03 | complete | (this commit) | `artifacts/epic_0/E0.2_cycle_receipt.md` |
| E0.5 | 2026-12-03 | complete | `7c190587e6` | `artifacts/epic_0/E0.5_cycle_receipt.md` |
| E0.3 | 2026-12-03 | complete | (this commit) | `artifacts/epic_0/E0.3_cycle_receipt.md` |
| E0.6 | 2026-12-03 | complete | `499deb4a8b` | `artifacts/epic_0/E0.6_cycle_receipt.md` |
| E0.8 | 2026-12-03 | complete | `99115cd8c5` | `artifacts/epic_0/E0.8_cycle_receipt.md` |
| E5.1 | 2026-12-03 | complete | `8a7cd448fa` | `artifacts/epic_5/E5.1_cycle_receipt.md` |
| E0.9 | 2026-12-03 | complete | `b843a0e4d7` | `artifacts/epic_0/E0.9_cycle_receipt.md` |
| E5.2 | 2026-12-03 | complete | `02c88dad8e` | `artifacts/epic_5/E5.2_cycle_receipt.md` |
| E5.3 | 2026-12-03 | blocked-escalated | `3d330e24a7` | `artifacts/epic_5/E5.3_cycle_receipt.md` |
| E8.1 | 2026-12-03 | complete | `2464d2e0ad` | `artifacts/epic_8/E8.1_cycle_receipt.md` |
| E8.2 | 2026-12-03 | partial | `7b63811fa5` | `artifacts/epic_8/E8.2_cycle_receipt.md` |
| E8.2 (attempt 2) | 2026-12-03 | blocked-escalated | `7b63811fa5` | `artifacts/epic_8/E8.2_cycle_receipt.md` |
| E0.7 | 2026-12-03 | complete | `f65f252dba` | `artifacts/epic_0/E0.7_cycle_receipt.md` |
| E0.10 | 2026-12-03 | complete | `01d3387bd2` | `artifacts/epic_0/E0.10_cycle_receipt.md` |
| E5.3 (r2) | 2026-12-03 | complete | `1d3b5d0cdb` | `artifacts/epic_5/E5.3_cycle_receipt.md` |
| E8.2 (attempt 3, r2) | 2026-12-03 | complete | `3e3cae5790` | `artifacts/epic_8/E8.2_cycle_receipt.md` |

**Cleared by the lead, 2026-12-03 (both cards dispatched again in run r2):**

- **E8.2:** (1) the board row now has Cargo `1`; (2) write scope granted in the dispatch note for `src/rules_core/spell_resolver.rs`, the spell tables' generator `crates/codex-ingest/src/bin/ingest_spells.rs` and the tables it re-emits, and `apps/desktop/src-tauri/src/spell_catalog.rs`, each named as a fence exit in the receipt; (3) the scope question takes lead default D-20.
- **E5.3:** the board row now has Cargo `1`.
- **The cause of both (a board error, class-wide):** a card whose acceptance is a UI smoke row builds the desktop crate, and six such rows said Cargo `no`. Fixed on the board for E3.7, E5.3, E5.4, E6.3, E8.2, E8.3 (`awk -F'|' '$3 ~ /tab|window|text boxes|Tab/ && $8 ~ /no/' kanban.md` now prints E5.5 only, which has no smoke row). E3.7 is still in run r1 with no slot; it will stop there and is dispatched again with a slot.
- **Order across the two live runs (board dependencies, so it is held by the script):** E8.3 now also waits for E2.1 and E3.6 (one writer in `data/`); E2.8 now also waits for E5.4 and E8.3 (one holder of `sheet`).

Open now: (none)
| E0.4 | 2026-12-03 | complete | `(this commit)` | `artifacts/epic_0/E0.4_cycle_receipt.md` |
| E3.2 | 2026-12-03 | declined | `7a04e095a6` | `artifacts/epic_3/E3.2_cycle_receipt.md` |
| E3.2 | 2026-12-03 | complete (attempt 2: already true, standing ruling) | `7a04e095a6` | `artifacts/epic_3/E3.2_cycle_receipt.md` |
| E0.P | 2026-12-03 | complete | `a64da29eaf` | `artifacts/epic_0/E0.P_cycle_receipt.md` |
| E3.3 | 2026-12-03 | complete | `1187538a91` | `artifacts/epic_3/E3.3_cycle_receipt.md` |
| E8.7 | 2026-12-03 | complete | `02894fc3ac` | `artifacts/epic_8/E8.7_cycle_receipt.md` |
| E8.8 | 2026-12-04 | complete | `0aa4a3672f` | `artifacts/epic_8/E8.8_cycle_receipt.md` |
| E1.4 | 2026-12-04 | complete (r3: 54 characters with both difference lists regenerated in one commit; count 1233 → 10643; both parity gates green) | `e4005af0de` | `artifacts/epic_1/E1.4_cycle_receipt.md` |
| E3.4 | 2026-12-04 | partial (census 68 rules: 8 applied, 15 not a weapon roll, 45 open → discovered E3.11, E3.12, E3.13; the swashbuckler Slashing Grace shape reads `2d4+8`) | `2a70c09a11` | `artifacts/epic_3/E3.4_cycle_receipt.md` |
| E3.4 (attempt 2) | 2026-12-04 | blocked-escalated (Gun, Pistol, Musket, Crossbow and Finesse Training applied: census 14 applied; 39 left need gate `hub` (27), an input (2) or E3.11 (10)) | `9bcdcec998` | `artifacts/epic_3/E3.4_cycle_receipt.md` |
| E3.5 | 2026-12-04 | complete (the weapon row's critical and every weapon's threat range row: Improved Critical, Swashbuckler Weapon Training's Improved Critical, keen, one doubling; desktop gate 25 differences closed, 1 reclassified to E4.13g, count 10818 → 10794; root 8755 / desktop 1537 passed) | `f69afa4291` (`d7a3d626ee` before the push rebase onto `325318e329`) | `artifacts/epic_3/E3.5_cycle_receipt.md` |
| E3.10 | 2026-12-04 | complete (the hub test counts the Unarmed row's full attack, 2 rows, among the load's appended rows: 59 → 57 chassis; the print test was green at base, `f69afa4291`; slow tier desktop 272 of 272) | `85a0fe2281` (`0c74b5189d` before the push rebase onto `aa589cd681`) | `artifacts/epic_3/E3.10_cycle_receipt.md` |
| E3.11 | 2026-12-04 | complete (census `open: the attack ability` 11 → 0, applied 14 → 24 of 68: Swashbuckler, Champion's, Inspired and Two-Weapon Finesse, Musketeer Instruction, Classically Trained, Sabre Fighting, Zen Archery, Furious Huntress, Replace All with Wisdom and Dervish Dance's attack half put the higher ability on the attack row, named in its words; Swashbuckler Weapon Training's attack half on the row and the Melee baseline; +20 figure test; root 8780 / desktop 1547 passed at `8ff2b301c3`; verify --quick 38 of 40, the 2 frontend reds a stale lane `node_modules`, 230 of 230 after `npm ci`) | `2a59185a3b`, (this commit) | `artifacts/epic_3/E3.11_cycle_receipt.md` |
| E3.6 | 2026-12-05 | complete (range increment row for every weapon in hand; a band row per range increment holding every attack (thrown 5, projectile 10, firearm 5 with touch AC in the first); misfire and capacity rows; 48 of 69 `Firearm` records carry both lines, 21 named with their PCGen line; converter and script agree (`sheet_rule_convert --check` PASS); 46 range differences closed, 3 to the thrown line, count 10794 → 10751; discovered E3.14, E3.15; root 8784 / desktop 1547 passed, comparison gates 10 of 10) | `52de0027fb` (`a56135e57e` before the push rebase onto `1da1b1cf01`), (this commit) | `artifacts/epic_3/E3.6_cycle_receipt.md` |
| E3.12 | 2026-12-05 | complete (census `open:` 5 → 0 of 68: the 3 bow rows applied through the hub's `copy_facts` (`damage_total::composite_bow_rating`), the 2 mythic rows `no input holds it` (key is the base feat's; the feat guard refuses it twice; import keeps it as a custom feat; no mythic tier input); discovered E3.16) | `718d644e2c` | `artifacts/epic_3/E3.12_cycle_receipt.md` |
| E3.9 | 2026-12-05 | complete (attack 1 of the full attack equals the attack row: a `+1` Longsword at BAB +11 reads 17/12/7, was 16/11/6; a carried `+2` copy reads its own three; a `+2` Dagger's range bands take the +2; desktop 1550 passed, 0 failed) | `5e160a502b` | `artifacts/epic_3/E3.9_cycle_receipt.md` |
| E3.13 | 2026-12-05 | partial (r5: census `no weapon row` 24 → 9 of 68: an alchemist's Bomb gets a weapon row (granted, no Drop; `1d6` + `1d6` per odd level, Intelligence once; attack base attack + Dexterity + size), Throw Anything adds Intelligence to a held splash weapon, Blackstar Bomb reclassified (a bull rush), 12 monster/Race Builder rows `no input holds it` (no race in `RACE_CORPUS_BOOKS` lists them, tested); 9 remain: kinetic blast 3, class-feature natural attack 3, blade skills 2, Hand of the Acolyte 1; root 8795 / desktop 1557 passed) | `5433af02fd` | `artifacts/epic_3/E3.13_cycle_receipt.md` |
| E3.13 | 2026-12-05 | blocked-escalated (attempt 2, r5: census `no weapon row` 9 → 1 of 68: 6 class-feature attacks get granted weapon rows (kinetic blast 3, Dragon Bite, Shifter Claw, Prehensile Hair), 2 blade skills applied as attack rules; Hand of the Acolyte waits on a ruling (E3.14's thrown line); root 8802 / desktop 1557 passed) | `790dfa09ce` | `artifacts/epic_3/E3.13_cycle_receipt.md` |

- **E1.4 — the 54 test characters (`81811b172d`, held on `origin/stc45/e1.4-characters`).** The card's acceptance is
  met there (54 of 54 `.pcg` with export and PDF, every load clean), but landing the folders on `tranche-45` turns
  both parity gates red (`pcg_import_parity`, `pcg_import_parity_desktop`: every new difference is unlisted and the
  total passes `difference-count.txt`). Needs **one cargo slot per workspace** for the tests lane to cherry-pick the
  commit, regenerate `differences-import.tsv` / `differences-sheet.tsv` with `PCG_PARITY_OUT`, raise
  `difference-count.txt`, and push in one commit (receipt, Remainder). E1.5 waits on it.

**Cleared by the lead, 2026-12-04 (E1.4 is dispatched again in the next run):** the board row now has Cargo `all` (both workspaces build for the two parity gates). The brief for the next attempt: cherry-pick `81811b172d` from `origin/stc45/e1.4-characters`, regenerate `differences-import.tsv` and `differences-sheet.tsv` with `PCG_PARITY_OUT`, raise `difference-count.txt`, push in one commit. Cause: a board error of the same class as E5.3 and E8.2 (a card that changes a gate's input had Cargo `no`).

**Closed, 2026-12-04 (r3):** `e4005af0de` lands the 54 characters with `differences-import.tsv` (1376 rows), `differences-sheet.tsv` (9267 rows) and `difference-count.txt` (10643) in one commit; `pcg_import_parity` 4 passed, `pcg_import_parity_desktop --include-ignored` 9 passed (receipt, GREEN r3).

- **E0.MC — the merge check of Epic 0 cannot close (filed 2026-12-04).** The G-E0 rows hold except E0.4's (below);
  the full gate at `8014cb24d7` has two red stages and neither is in this card's write scope.
  1. **`frontend-test` (229 of 231 files; red for the second full run, first at E0.4).** Needs the **`gate` token**:
     the fix is one commit that sets `VERSION="0.45.${GITHUB_RUN_NUMBER}"` in
     `.github/workflows/publish-tester-release.yml:129`, the `0.45.` anchor in
     `apps/desktop/src/release/buildVersionTriple.test.ts:79`, and `Codex 0.45.0-test` in the 7 fixture files. E0.MC
     holds no token. Prepared as **card C4**; E0.MC now depends on it.
  2. **`slow` (root 98 of 98; desktop 267 of 269 at `1016d2cd77`).** The two red tests pin weapon row counts in
     `character_hub.rs` (token `hub`) and the print block: **card E3.10**, gear lane; E3.MC now depends on it.
  3. G-E0 row E0.4 (`--show-actuals`, no differing line for the six names): 5 floors read stale (tests added since
     E0.4) and the sixth is not printed while `frontend-test` is red. `scripts/verify-baselines.env` is under `gate`:
     C4 (c).
  **What clears it:** C4 `complete`, then E0.MC again (it re-runs `frontend-test` and the quick set, not the clean
  stages). No operator ruling is needed unless the lead will not grant `gate` to C4.
  **Closed, 2026-12-04 (E0.MC attempt 2):** items 1 and 2's list half are green at `09a51b70b5` (C4); item 2's one
  red test is E3.10's and E3.MC's; item 3 is corrected in G-E0 (the floors read behind upward; E7.1 writes them).
| E1.6 | 2026-12-04 | complete (one test per workspace; 38 file results with CODEX_SAMPLE_DIR, 30 saved / 37 converted; unset prints the skip; the Skald/Shifter fixture saves) | `595b5a6fdd` | `artifacts/epic_1/E1.6_cycle_receipt.md` |
| E1.7 | 2026-12-04 | complete (10818 table rows = the comparison's printed number; 77 mechanisms, 0 rows without one; 23 cards, 14 of them new: E4.13a – E4.13n; 12 operator questions Q-E1.7-1 to -12) | `325c0fa0db` | `artifacts/epic_1/E1.7_cycle_receipt.md` |
| C2 | 2026-12-04 | complete (20 marker lines -> 0; guard test 29 OK; guard --baseline exit 0) | (this commit) | `artifacts/cycle_0/C2_cycle_receipt.md` |
| E3.7 | 2026-12-05 | complete (WeaponRow gains attack, attacks, range, bands, firearm from the engine rows, a copy from its own; frontend 230/230 test files; UI smoke `sheet-weapons-rifle-attacks-and-range-bands` 1/1 green: Fighter 11 rifle +9/+4/-1, band 2 +7/+2/-3, Misfire 1-2 · Capacity 4) | `06e5ea4e5a` | `artifacts/epic_3/E3.7_cycle_receipt.md` |
| E3.8 | 2026-12-05 | complete (the Weapons block prints under each line the full attack, each range band and a firearm's misfire/capacity, the engine's rows; print_pf_blocks 87/87 incl. slow; desktop suite 0 FAILED; PDF read: pistol `Full attack: +12/+7/+2`, `Band 2 (21-40 ft.): +10/+5/+0`, rifle `Misfire 1-2 · Capacity 4`) | `0663061c36` | `artifacts/epic_3/E3.8_cycle_receipt.md` |
| E3.14 | 2026-12-05 | complete (a thrown weapon's second line: `thrown_line_rows` gives a Melee+Thrown weapon `<weapon>thrown` rows (attack with Dexterity, full attack, threat, range, bands) and the hub its damage total and `+N`; the melee line reads range 0; a Magic-domain character's melee weapon a Hand of the Acolyte line; the print prints `Thrown:` and the bands, the tab reads them; `thrown-weapon-line` 207 → 0 (12 equal, 164 → E4.13f, 16 second copies, 9 line parts, 3 iterative, 3 Strength-on-thrown damage); differences 10751 → 10739; census `no weapon row` 0 of 68; fixed E3.8's missing slow-tier row) | `1941ead223` | `artifacts/epic_3/E3.14_cycle_receipt.md` |
| E8.4 | 2026-12-05 | complete (r11: a spellbook class's Spells tab offers Add to spellbook, levels castable now only, and Copy from a spellbook; each level heading states the engine's spells per day and the book room left; each spellbook spell reads its way in from the level history, which now serves it; a copied spell of a level not castable yet is marked; census E8.4 rows 6 -> 0, three probes re-pointed; UI smoke row green; desktop 1558 passed, 0 failed; frontend 231/231) | `fff63d4d51` | `artifacts/epic_8/E8.4_cycle_receipt.md` |
| E8.10 | 2026-12-05 | partial (r12: 8 of 14 psionic classes on the spell surfaces - power lists from the converted power rules, 403 powers in the spell catalog, one power past the engine's powers-known row refused (a spells_known grant lifts it), the Spells tab's Powers line and Power level sections, the printed power point total with a box per point; census E8.9 class rows 14 -> 0, 6 now name E8.10: gifted_blade, gifted_blade_marksman_power_list, unlocked_talent, psychic_fist, sighted_seeker, war_mind (no engine manifesting rows); root 8810 passed 0 failed, desktop 1572 passed 0 failed, ui-smoke 1/1 green) | `c714a1f146` | `artifacts/epic_8/E8.10_cycle_receipt.md` |
| E8.10 | 2026-12-05 | complete (r12 attempt 2, `0c5261fedf`: the 6 classes left emit power points, powers known and highest power level rows (Gifted Blade and its Marksman-list pseudo-class, Psychic Fist, Sighted Seeker, War Mind, Unlocked Talent) and hold a power list; the 8 base classes' power points are now the base ladder summed (psion 20th base 32 -> 343; 25 sampled engine values moved); census class rows naming E8.9/E8.10 6 -> 0 (awk and Python); root 8807 passed + 9 pinned-value failures fixed, lib re-run 3282 passed 0 failed; desktop 1577 passed 0 failed; audits clean) | `artifacts/epic_8/E8.10_cycle_receipt.md` |

- **E3.13 — Hand of the Acolyte (filed 2026-12-05, attempt 2).** The census's last `no weapon row` row (1 of 68) is a
  Magic-domain cleric's held melee weapon flown at a foe with Wisdom to hit: it needs a thrown line on a held weapon,
  which is E3.14's whole card, and E3.14 depends on E3.13. **Ruling needed:** (a) move the Hand of the Acolyte row into
  E3.14's population and set E3.13 `complete` at 0 of its own, or (b) let E3.14 run first and E3.13 apply Wisdom on its
  line in attempt 3. Receipt: `artifacts/epic_3/E3.13_cycle_receipt.md` (Remainder).

**Cleared by the lead, 2026-12-04:**
- **E3.4:** ruling (a), lead default D-23 (`decisions.md §12`): the row is `complete` on its 29 settled rules; E3.11, E3.12 (now gate `hub`; mythic rows in scope) and E3.13 own the other 39 and E3.MC waits for them.
- **E0.MC:** C4 (gate) and E3.10 (hub) are dispatched in run r5; E0.MC follows C4 in the main lane. The merge checks' RED was the card's own dependency gate and could not fail when the card was ready (E0.MC receipt); it is now `grep -q '^- \*\*Status:\*\* complete' <the receipt>` for every merge check.

**OPERATOR NOTE, 2026-12-05 (quota):** "We hit or quota on limit last night, I used the reset token." This is why r12 could start after r11 died on the weekly limit. That reset token is spent. **OPERATOR, 2026-12-05:** "Full speed.  I have another token that expires on the 15th". So: all lanes stay wide; on the next limit stop the lead reports at once and the operator can use the second token (it expires 2026-12-15).

**OPERATOR REPLY, 2026-12-05 (the three host-only caster classes, E2.12's question):** "3.  Move to stc-47.  We do want characters to play monster classes but it isn't a priority" They are P-8 and `../stc-47-intake.md` item 8. Epic 2 stays closed; no card is added here.

**Cleared by the lead, 2026-12-05 (D-29):** E3.13 is `complete` on 8 of 9 rows, the ninth is E3.14's; E8.4 holds `sheet` now.

**Cleared by the lead, 2026-12-05 (D-28):** E2.12 is `complete`; E2.13 is Psychic Detective by the archetype path and runs now. Still open for the operator: the three host-only caster classes (the question E2.12 filed). The lead's pick: option 1, they leave the hub roster and the engine rule keeps them.

**OPERATOR RULING, 2026-12-04:** "E6 - let's defer cyberpunk red.  keep on with starfinder." E6.6 – E6.9 left the board (108 cards); E6.MC depends on E6.5; DoD row 14 is Starfinder only; P-7 and `../stc-47-intake.md` item 7 hold the work.

**OPERATOR REPLY, 2026-12-04:** "1.  go one with all 14". Option 1 is taken: all 14 E4.13 cards stay in this package. The hold on Run C is lifted (D-24 closed). E4.13n (112 rule rows) and E4.13l (two refused files) still wait on the operator when they are reached.

**ANSWERED (see the reply above). OPERATOR QUESTION, filed 2026-12-04 (the 1.5 rule, `workflow-instruction.md §12.2`):** E1.7's table makes E4.13 fourteen cards (77 mechanisms, 9945 rows; plan figure 0 cards, 6 named mechanisms). Re-measured: Run C 38.5 h at least; 7 days is passed at 108 cards (`artifacts/epic_0/run-plan.md §0`). Options: (1) go on with all 14 in this package [the lead's pick]; (2) go on, but cap Run C and move the largest cards to STC-47; (3) stop and re-plan together. Run C (E4.*, E6.2 on) is held until the reply; Runs A and B go on (D-24). Also waiting on the operator inside Run C: E4.13n (112 rule rows, D-5) and E4.13l (the two refused files).
| E6.4 | 2026-12-05 | partial (r13 attempt 4, `8f5c23885d`: census measurement corrections only, D-31(b) applied - a -1 pool line is no choice site (7 sites gone, 292 -> 285), pool member lists and a chooser's `#bonusN` line are walked (11 rows traced), 30 rows a second walk proves no record grants read `no record grants it` (18 GM awards, 1 helper, 1 template, 5 racial alternates, 5 alternate class features: the last 10 are book choices, D-31(b)'s overrule case); census cannot pick 74 -> 37, cannot change 1; E6.4 rows 65 -> 28: drone companion 16, cache capacitor 6, scholar 2, solarian cross-class skill 1, combat trick bonus feat 1, battleflower pool 1, ability-increase change 1; desktop suite 1330 passed, 0 FAILED, guest test-01) | `8f5c23885d` | `artifacts/epic_6/E6.4_cycle_receipt.md` |
| E6.4 | 2026-12-05 | partial (r14 attempt 5, `d7c761cf20` + `55f0b03bea`: a free-text pick is a `text` slot (the creation form, the choices dialog and the level-up show a text box; a blank or second answer refused in the backend) and a cross-class skill pick offers only the skills no other held rule makes class skills, a repeatable chooser picked twice asking twice (Skill Adept: 2 skills); census cannot pick 37 -> 34, ok 181 -> 184, cannot change 1; E6.4 rows 28 -> 25: drone companion 16, cache capacitor 6, combat trick bonus feat 1, battleflower pool 1, ability-increase change 1; desktop suite 1332 passed 0 failed (guest test-01), frontend 231/231, clippy clean, UI smoke row PASS, audits OK after one `placeholder` token fix) | `artifacts/epic_6/E6.4_cycle_receipt.md` |
| E6.4 | 2026-12-05 | partial (attempt 6, dispatch r13, `6896a61271`: the cache capacitor's progression reads the technomancer's level and the battleflower's training pool lists its seven feats (a 2-row map file, licence audits PASS); a pool whose member list names feats is one more feat in the feats count; the census holds each Abilities-tab member that is a choice site and gives full ranks in a rank-gated skill: cannot pick 34 -> 26, cannot change 1, E6.4 rows 25 -> 17 (drone 16, ability increase 1); census 289 s, 1020 builds, the same 285 rows; root 0 FAILED (8818 passed), desktop 1334 passed) | `artifacts/epic_6/E6.4_cycle_receipt.md` |
| E8.12 | 2026-12-05 | complete (r13, `afc05d660b`: the 33 rule-package problems were a converter regression from E8.5's SPELLS-only token lists (12 rules and 4 grants lost in a fresh conversion), fixed in `closure()` with the package byte-equal and nothing under `data/` written; the corpus sweep matches a line whose deity or renamed-name part is redacted (17 counted); gate on guest test-01: corpus-sweep 0 findings, sheet-rules-check verdict=PASS, `package_on_disk_is_fresh_and_clean` ok, root slow 99/99, desktop slow 276/277 (E3.18's test, fixed on the branch); ingest lib 744 passed; licence audits PASS; retro: correction 1, incident 1) |
