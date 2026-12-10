# STC-47 inventory: work built and not merged, and the cost of the present process

Read-only scan, 2026-12-10, of `.worktrees/tranche-47` after `git fetch origin`. No tree was edited; no cargo or npm ran.
Helper scripts used for sections 2 and 4 were kept in the session scratchpad (`mech.tsv`, `jt.py`, `jr.py`); their logic is quoted below.

## 1. Remote branches `origin/stc47/*`

Commands (per branch `$b` from `git branch -r | awk '/origin\/stc47\//{print $1}'`):
`git rev-list --count origin/tranche-47..$b`; `git diff --stat origin/tranche-47...$b | tail -1`;
`git merge-tree --write-tree --name-only origin/tranche-47 $b` (exit 0 = clean; conflict lines read with `awk '/CONFLICT/'`);
`git diff --dirstat=files,5 origin/tranche-47...$b` for where the change sits.

| Branch | Ahead | Diff stat (three-dot) | Card / board status | Merge-tree | Notes |
|---|---|---|---|---|---|
| stc47/e0.mc | 0 | — | E0.MC complete | clean | residue: nothing ahead; branch not deleted |
| stc47/e6.mc | 0 | — | E6.MC complete | clean | residue: nothing ahead |
| stc47/e4.13n3 | 0 | — | E4.13n3 complete | clean | residue: nothing ahead |
| stc47/e4.1 | 12 | 77 files, +85000 / -1804 | E4.1 complete (182b546811, D-37) | CONFLICT (add/add) in `artifacts/epic_4/E4.1_cycle_receipt.md` only | already folded: `git merge-base --is-ancestor 182b546811 origin/tranche-47` exits 0. The 12 commits are pre-fold history; the branch is residue, not unmerged work. Do NOT merge it (two-dot diff vs tip shows -14069 lines of later tranche work) |
| stc47/e4.2 | 11 | 23 files, +6031 / -173 | E4.2 **todo** | CONFLICT in `docs/testing/test-inventory.md` (rendered twin; close-stage union rule covers it) | last commit 2026-12-10 "fix receipt, verify record and retro event for the two refuted points"; spans apps/desktop, scripts, docs |
| stc47/e4.7 | 13 | 1579 files, +10311 / -5044 | E4.7 **todo** | CONFLICT in `docs/testing/test-inventory.md` only | 72.8% of files in `data/corpus/core_rulebook/equipment/magic_items/` (record renames); last commit "fix-stage receipt (declined on build slot)" |
| stc47/e4.13n2 | 5 | 13 files, +528 / -17 | E4.13n2 **todo** | clean | apps/desktop characterHub, src-tauri, ui-smoke; last commit "attempt 2: the Skills panel line still needs the sheet token" (D-38 since granted it) |
| stc47/e5.1 | 6 | 60224 files, +64106 / -60235 | E5.1 **todo** | clean | ~all under `data/sheet_rules/` — interpreter-generated records (generic data output); last commit 2026-12-10 "build receipt, verify record and retro events (run B4)" |

Built-and-not-merged work = 4 branches (e4.2, e4.7, e4.13n2, e5.1) for 4 todo cards. Two of the three conflicts are only the rendered `test-inventory.md` (regenerate with `python3 scripts/test_inventory.py render`); E4.1's conflict is on a branch whose work is already in.

## 2. Cards not complete on the board

Board status counts: `awk -F'|' '$2 ~ /^ (C|E)[0-9]/{gsub(/ /,"",$5);n[$5]++} END{for(k in n)print n[k],k}' kanban.md` → 40 todo, 18 complete (of 58).
Open cards by cargo column (same awk on `$8`): all 32, desktop 3, root 1, none 4.

Row counts: mechanism = column 5 of `artifacts/epic_0/difference-table.tsv` (10298 data rows: `awk -F'\t' 'NR>1{t++}END{print t}'`);
owner card = column 2 of `artifacts/epic_0/e0.3/mechanisms.tsv` (69 mechanisms). Join:
`awk -F'\t' 'NR==FNR{if(FNR>1)n[$5]++;next} FNR>1{print $2"\t"$1"\t"($1 in n?n[$1]:0)"\t"$4}' difference-table.tsv mechanisms.tsv`.
Every mechanism in the table is in mechanisms.tsv (unmapped check printed nothing); the 69 mechanisms sum to 10298 rows, and all 10298 are owned by open cards.

By mechanism kind (mechanisms.tsv column 4): sheet 41 mechanisms / 8181 rows; import 15 / 1927; ruling 9 / 105; test-set 3 / 79; comparison 1 / 6.

| Card | Tier | Depends on | Tokens | Cargo | Rows owned | Mechanisms (rows) |
|---|---|---|---|---|---|---|
| E4.2 | opus | all | hub,gate,classcore | E0.MC | 0 | — |
| E4.4 | opus | desktop | hub | E4.3, E4.2 | 0 | — |
| E4.5 | opus | desktop | — | E4.4 | 0 | — |
| E4.6 | opus | all | map,diff (fold) | E4.4 | 0 | — |
| E4.7 | opus | all | data,hub,diff (fold) | E0.MC | 0 | — |
| E4.8 | opus | root | map,diff (fold) | E4.7 | 120 | item-kept-not-carried (120) |
| E4.11 | opus | all | data,hub | E4.10, E4.7 | 0 | — |
| E4.12 | opus | desktop | hub,print | E4.4, E4.7, E4.9, E4.11 | 0 | — |
| E5.1 | opus | all | data,hub,classcore | E0.MC, E0.1 | 0 | — |
| E5.2 | opus | all | adapter,classcore | E5.1 | 0 | — |
| E5.3 | opus | all | adapter,classcore,print | E5.2 | 0 | — |
| E5.4 | opus | all | data,map,classcore | E5.3 | 0 | — |
| E5.MC | fable | all | — | E5.1, E5.2, E5.3, E5.4, E0.1 | 0 | — |
| E4.13n2 | opus | all | data,hub,sheet,adapter,print,diff (fold) | E0.MC | 4 | one-skill-per-craft-perform-profession (4) |
| E4.13n4 | opus | all | data,map,hub,diff (fold) | E0.MC, E0.2 | 1 | trait-number-held-by-no-record (1) |
| E4.13b | opus | all | hub,print,diff (fold) | E4.13a, E4.13n2 | 4268 | skill-parts-no-engine-row (4268) |
| E4.13c | opus | all | adapter,print,diff (fold) | E4.13a | 644 | dodge-bonus-counted-in-the-misc-part (6), level-and-spell-resistance-no-engine-row (116), total-parts-no-engine-row (522) |
| E4.13n1 | opus | all | hub,adapter,sheet,print,diff (fold) | E4.13c | 94 | baseline-attack-figure (90), iterative-attack-read-value-differs (4) |
| E4.13d | opus | all | data,hub,diff (fold) | E4.13b, E4.13c, E4.8 | 664 | armour-and-shield-lines-no-engine-row (536), armour-check-penalty (112), armour-or-load-slows-speed (10), armour-or-shield-bonus-of-an-item (6) |
| E4.13e | opus | all | diff (fold) | E4.13d, E4.8, E4.13n3 | 1305 | gear-weight-not-read (1015), load-and-carried-weight-no-engine-row (290) |
| E4.13k | opus | all | hub,map,adapter,classcore,diff (fold) | E4.13c, E4.13d, E4.13h, E4.2 | 49 | antipaladin-charisma-to-saves (3), base-attack-bonus (2), base-save-bonus (24), class-speed-bonus (3), dragon-disciple-ability-boost (9), psionic-body-hit-points (1), uncanny-dodge-flat-footed (7) |
| E4.13f | opus | all | builds,diff (fold) | E4.13a, E4.13b, E4.13c, E4.13d, E4.13e, E4.13n1, E4.8 | 862 | pcgen-prints-no-attack-for-a-weapon (2), weapon-attack-total (4), weapon-line-parts-no-engine-row (147), weapon-row-names-the-base-weapon (709) |
| E4.13o | opus | all | diff (fold) | E4.13f | 224 | second-copy-of-a-weapon (39), shield-as-a-weapon-line (147), weapon-damage-ability (8), weapon-with-no-codex-row (30) |
| E4.13j | opus | all | data,hub,adapter,classcore,diff (fold) | E4.13b, E4.13c, E4.13d, E4.13i, E4.13k, E4.13n2 | 76 | armour-class-dexterity-part (4), armour-class-misc-part (10), armour-class-total-unattributed (5), combat-maneuver-totals (13), item-granted-skill-ranks (1), natural-armour-bonus (18), worn-item-skill-bonus (25) |
| E4.13h | opus | all | map,classcore,print,diff (fold) | E4.13a, E4.13c, E4.1, E4.2 | 380 | casting-no-engine-row (220), casting-row-read-value-differs (18), class-list-spell-codex-lacks (2), class-spell-not-imported (30), per-spell-numbers-no-engine-row (106), spell-only-codex-holds (4) |
| E4.13p | opus | all | map,diff (fold) | E4.13h | 153 | item-spell-not-imported (32), item-spell-numbers (121) |
| E4.13q | opus | all | classcore,diff (fold) | E4.13h, E4.13k | 111 | psionic-manifesting-numbers (111) |
| E4.13i | opus | all | hub,map,builds,diff (fold) | E4.13a, E4.13h | 194 | racial-spell-like-abilities (73), racial-spell-not-imported (22), tiefling-aasimar-ability-modifiers (71), tiefling-aasimar-skill-bonus (6), vision-from-a-source-the-race-row-lacks (16), vision-no-engine-row (6) |
| E4.13g | opus | all | hub,builds,diff (fold) | E4.13a, E4.13f, E4.13d, E4.8 | 667 | class-granted-bonus-feats (102), class-granted-proficiency-feats (41), damage-reduction-no-engine-row (4), feat-only-codex-holds (13), feat-target-not-resolved (73), feat-target-only-codex-holds (3), special-ability-no-engine-row (431) |
| E4.13l1 | opus | all | diff (fold) | E5.4, E4.4, E4.13e | 381 | monster-character-refused (381) |
| E4.13l2 | opus | all | map,diff (fold) | E6.4a, E4.4 | 61 | drone-file-refused (61) |
| E4.13m | opus | all | map,data,diff (fold) | E4.13n3 | 30 | starfinder-ability-names (28), starfinder-bulk-and-credits (2) |
| E4.13n5 | sonnet | all | diff (fold) | E4.13d, E4.13f, E4.13h, E4.13j | 10 | carried-weapon-attack-as-if-wielded (1), domain-slot-counted-apart (2), item-outside-the-equipment-set (1), pcgen-lists-a-both-hands-item-twice (1), pcgen-omits-a-worn-item-skill-bonus (2), pcgen-omits-the-armour-check-penalty (3) |
| E4.13 | fable | all | — | E4.13a, E4.13b, E4.13c, E4.13d, E4.13e, E4.13f, E4.13g, E4.13h, E4.13i, E4.13j, E4.13k, E4.13l1, E4.13l2, E4.13m, E4.13n1, E4.13n2, E4.13n3, E4.13n4, E4.13n5, E4.13o, E4.13p, E4.13q, E4.7, E4.8, E4.9, E4.11 | 0 | — |
| E4.MC | fable | all | — | E4.1, E4.2, E4.3, E4.4, E4.5, E4.6, E4.7, E4.8, E4.9, E4.10, E4.11, E4.12, E4.13, E5.MC, E6.MC | 0 | — |
| E7.1 | fable | all | — | E0.MC, E4.MC, E5.MC, E6.MC | 0 | — |
| E7.2 | sonnet | none | — | E7.1 | 0 | — |
| E7.3 | opus | none | — | E7.2 | 0 | — |
| E7.4 | sonnet | none | — | E7.3 | 0 | — |
| E7.5 | fable | none | gate | E7.4 | 0 | — |

Plan-stage (fable) open cards: E4.4, E5.1, E4.13n1, E4.13l2 (board Plan column).
Largest owners: E4.13b 4268 rows (one mechanism, `skill-parts-no-engine-row`), E4.13e 1305, E4.13f 862, E4.13g 667, E4.13d 664, E4.13c 644 — six "no engine row"-dominated cards hold 8410 of 10298 rows (sum of the six Rows-owned figures above).

## 3. Where a card runs the full regression (workflow-instruction.md §2, §6, §6.1, §10; lead-note-run-b.md)

| Place | What runs | Source |
|---|---|---|
| Build stage, step 7 | ONE pass at the widest scope the change reaches: root crate + reached root suites; desktop suite (`cd apps/desktop/src-tauri && cargo test --locked`); `npm run typecheck && npm test`; script change → `scripts/verify.sh --quick`. Cargo `all` = root and desktop | §6 step 7 (lines 977-984); prefix "ONE VERIFY" (line 389) |
| Build retries | a `partial` build is sent again up to `RETRIES` times; `RETRIES` defaults to 2 → up to 3 build agents, each with its own step-7 verify | skeleton `for (let n = 0; n <= RETRIES; n++)`, `const RETRIES = A.retries === undefined ? 2` (line 556) |
| Fix stage | "runs the same nine steps on the refuted points" → its own step-7 verify; up to `RETRIES` = 2 fix rounds, both lenses re-run after each | §6 preamble (line 916); `refute` loop `round <= RETRIES`, `if (round === RETRIES) break` |
| Fold (28 `diff` cards, 4 `sfcensus`) | rebase; "run both comparison tests once, local" (root and desktop comparison; desktop took 1,467 s and 1,678 s at STC-45 E1.7 per line 171 — not re-measured here) | §6.1 fold (line 1019) |
| Close | no cargo; but returns `partial` (`stale verify`) if a card file changed after the verify SHA → re-dispatch and a fresh verify | §6.1 close check 2 |
| Merge checks (E5.MC, E4.13, E4.MC, E7.1; E0.MC/E6.MC done) | one FULL `verify.sh` through the door (`--clean` allowed), compared with baseline.md | §10 step 4 (line 1161) |
| E7.1 | `scripts/verify.sh --release` (local) | §11 (line 1178) |
| Lead note | a cargo stage ending exit 75 (slot wait) is "run the stage again" — not counted as a pass | lead-note-run-b.md "cargo limit" |

Worst case per card inside one wave (cargo `all`, a `diff` token): 3 build verifies + 2 fix verifies + 1 fold comparison run = **6 wide test passes**, each root + desktop. The two refuter lenses run no cargo. A `declined`/`partial` card then goes to a fable re-plan and is re-dispatched by the lead in a new wave, which restarts the count — there is no cap across waves. Plus every exit-75 re-run. Epic-level: one full verify.sh per merge check.

## 4. Journals: minutes per stage kind, lock and slot waits

The four `journal.jsonl` files carry **no timestamps** (line keys: `type`, `key`, `agentId`, `label`, `phase`, plus `result`, `sessionId`, `toolsUsed`, `remoteControlDeviceReport` on results). Minutes below come instead from the per-agent transcripts in the same folder (`agent-<agentId>.jsonl`, field `timestamp`): minutes = last − first timestamp of that agent, joined to the journal label by `agentId`; stage kind = first word of the label. Script: `python3 -I jt.py <workflows-dir> wf_29801b12-4a7 wf_6c26604f-ea9 wf_c3123e46-675 wf_3550d488-e67`. An agent's wall time includes its lock polling and its test waits.

| Run | Agents (results) | Span (UTC) | build n / total min / mean / max | fix | fold | refute | scout | plan | close | board |
|---|---|---|---|---|---|---|---|---|---|---|
| wf_29801b12-4a7 | 34 (34) | 12-09 14:36 → 23:29 | 10 / 572 / 57.2 / 124 | 2 / 31 | 1 / 0 | 8 / 19 | 9 / 8 | 1 / 4 | 2 / 4 | 1 / 1 |
| wf_6c26604f-ea9 | 41 (41) | 12-09 18:40 → 12-10 05:45 | 5 / 597 / 119.4 / 228 | 5 / 370 (max 290) | 3 / 94 (max 43) | 18 / 52 | 5 / 4 | — | 4 / 10 | 1 / 1 |
| wf_c3123e46-675 | 13 (12; `build E5.1` no result) | 12-09 23:33 → 12-10 15:57 | 4 / 878 / 219.6 / 289 | 1 / 98 | — | 2 / 10 | 4 / 2 | 1 / 4 | — | 1 / 1 |
| wf_3550d488-e67 | 7 (6; `build E4.2` no result) | 12-10 05:46 → 15:57 | 2 / 953 / 476.4 / 610 | — | 1 / 1 | — | 2 / 1 | — | 1 / 2 | 1 / 1 |
| **All** | 95 | | **21 / 3000 / 142.9 / 610** | **8 / 499 / 62.4** | 5 / 95 / 19.0 | 28 / 81 / 2.9 | 20 / 16 / 0.8 | 2 / 9 | 7 / 16 | 4 / 2 |

Build + fix = 3499 of 3718 agent-minutes summed over all stage kinds (94%); refuters 81, scouts 16. The two runs with a build still running at scan time (E5.1, E4.2) count up to the last transcript line.

Non-complete build/fix results (script `jr.py`, reads `status`, `declined`, `summary` of every build/fix/fold/close result; then each lock hit read by hand):

| Run | Stage | Status | Cause | Wait |
|---|---|---|---|---|
| wf_29801b12-4a7 | build E4.13n4 | declined | `data` token held by e4.1 (another run) | 90 min, nothing written |
| wf_29801b12-4a7 | build E5.1 | declined | `classcore` token held by e6.4a (another run) | 90 min, nothing attempted |
| wf_6c26604f-ea9 | build E4.7 | declined | `hub` and `data` held by e4.13n2 | 90 min |
| wf_c3123e46-675 | fix E4.7 | declined | build slot `build-2` held by e6.4a; no cargo ran | 90 min |
| wf_c3123e46-675 | build E5.1 (1st) | partial | `classcore` held by e6.4a | 160 min waited |
| wf_c3123e46-675 | build E5.1 (2nd) | partial | `hub`, `classcore` held by e4.2 (run B5) | 240 min, wrote nothing |
| wf_29801b12-4a7 | build E4.13n2 (2nd) | declined | mixed: token scope (`sheet` not granted; D-38 later granted it) and `sheet` lock held by e4.13n3 | — |
| wf_29801b12-4a7 | build E4.2 / E6.4a | blocked-escalated | operator ruling (Sentinel save; write scope) — not a lock | — |
| wf_29801b12-4a7 | build E4.7 (1st) | declined | 4 desktop tests in a `hub` file; token scope — not a lock | — |
| wf_29801b12-4a7 | build E4.13n2 (1st) | partial | `sheet` token scope — not a lock | — |
| wf_29801b12-4a7 | fix E4.13n3 | partial | Pack B twin has no custom-item surface — not a lock | — |

**Lock/slot-wait results: 6 clean (5 declined-or-partial with nothing done after the wait, 1 partial after 160 min), plus 1 mixed.** Waiting time stated in those results: 90+90+90+90+160+240 = 760 agent-minutes. Token-scope declines (a card needs a file of a token its row lacks): 3 (E4.7, E4.13n2 ×2 incl. the mixed one).

## What this scan did not check

- Did not re-run any test, fold or comparison; did not check that the 4 unmerged branches are green, or that their receipts' figures hold.
- Did not check whether E5.1's 60224 generated sheet_rules files are reproducible by the interpreter at tranche tip (it is the strongest "generic data" evidence, but unverified here).
- Did not open the fold/close agents' result schemas beyond `status`/`declined`/`summary`; fold "status None" lines are a schema difference, not counted.
- Minutes are agent wall time from transcripts, not stage CPU or test-run time; journals themselves have no times. Lock-wait text was classified by regex then read by hand; a wait not stated in a result's text is not counted.
- Did not check the oracle pin (not needed for this inventory).
- Did not judge which mechanisms close generically; this file is the inventory and cost side only.
