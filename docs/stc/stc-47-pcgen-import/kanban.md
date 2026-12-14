---
canonical: true
bundle_id: STC-47
slug: pcgen-import
canonical_branch: tranche-47
target_version: 0.47.0
date: 2026-12-06
board: local-file ./kanban.md
status: authored, not launched — every card `todo`
---

# STC-47 Kanban

One row per card of `epic-breakdown.md`. The dispatched agent that closes a card edits that card's row in its own
closing commit; a row moves to `complete` only with its receipt path and commit SHA in the last column.

**Status vocabulary:** `todo` · `in-progress` · `complete` · `partial` (blocks closure) · `blocked-escalated` (an
operator ruling is needed; pauses the card and its dependants; blocks closure) · `declined` (premise refuted or a
dependency is not complete; re-dispatched after the lead's correction).

**Column order is load-bearing:** the closure scan reads ID as awk field `$2`, Tier as `$4`, Status as `$5`.
**`Depends on` is load-bearing:** the script dispatches a card only when every dependency is `complete`.
**Tier** is the `model` the script sets (`fable`, `opus`, `sonnet`, `haiku`); `lead` is never dispatched as work.
**Cargo:** `none`, `root`, `desktop` or `all` (`spine.json` conventions). **Tokens:** the tokens the card holds; *(fold)* = held by the fold step only
(`decisions.md`; `—` = none). **Plan:** the plan tier; `fable` = the script runs a plan step before the card; `—` = none. **Lane:** one worktree and one writer; lane order is a priority, not a dependency.

| ID | Card | Tier | Status | Depends on | Lane | Cargo | Tokens | Run | Plan | Receipt / SHA |
|---|---|---|---|---|---|---|---|---|---|---|
| C0 | Launch: the preflight list, placeholders resolved, the workflow script, the run handle | lead | complete | — | main | none | — | A | — | `artifacts/cycle_0/C0_cycle_receipt.md` |
| C1 | Version 0.47.0 on every surface; every live retirement note says 0.48; the pointer and interim notes | sonnet | complete | C0 | main | desktop | gate | A | — | `artifacts/cycle_0/C1_cycle_receipt.md` 4cc84056f2 |
| E0.1 | Census of monster classes, kit classes and races with racial hit dice in the pinned PCGen data | sonnet | complete | C0 | inst-a | none | — | A | — | artifacts/epic_0/E0.1_cycle_receipt.md, 416a2db08f |
| E0.2 | Census of the traits the test set names that our data lacks, each with its source book and whether we hold it | sonnet | complete | C0 | inst-b | none | — | A | — | `artifacts/epic_0/E0.2_cycle_receipt.md` 5918e3bdf2 |
| E0.4 | The comparison reads three shapes it skips today: a parameterised feat's parameter, a prepared caster's class list, a Starfinder weapon's proficiency part | opus | complete | C0 | cmp | all | diff (fold) | A | — | artifacts/epic_0/E0.4_cycle_receipt.md, f23a6aac18 |
| E0.3 | The difference table re-derived at the base, with an owner card of this board for every row and a population file per card | opus | complete | E0.4 | cmp | all | diff (fold) | A | — | artifacts/epic_0/E0.3_cycle_receipt.md, f1332c09f4 |
| E0.P | The run plan: a measured projection, the E4.13 cards priced by rows, the 7-day rule | opus | complete | E0.1, E0.2, E0.3 | main | none | — | A | — | artifacts/epic_0/E0.P_cycle_receipt.md, decde40d03 |
| E0.MC | Merge check for Run A: re-verify, the full-verify baseline, the STC-46 fence, the name scan, the next run's projection | fable | complete | C1, E0.1, E0.2, E0.3, E0.4, E0.P | main | all | — | A | — | `artifacts/epic_0/E0.MC_cycle_receipt.md` dc730155bf (gate: D-32, 9d32fe0605) |
| E4.1 | Class spell lists from every book we hold | opus | complete | E0.MC | spells | all | data,diff (fold) | B | — | `artifacts/epic_4/E4.1_cycle_receipt.md` 182b546811 (D-37) |
| E4.2 | Every class mix | opus | complete | E0.MC | mix | all | hub,gate,classcore | B | — | artifacts/epic_4/E4.2_cycle_receipt.md, d361b5ba7e |
| E4.3 | The worn-items refusal | opus | complete | E0.MC | hubimport | desktop | adapter | B | — | `artifacts/epic_4/E4.3_cycle_receipt.md` 62b0ea7133 |
| E4.4 | The import leaves out what the engine refuses, and lists it under Import Errors | opus | complete | E4.3, E4.2 | hubimport | desktop | hub | B | fable | moved to STC-48 R10: the run gaps of `artifacts/tail/triage-run-5.md` §3.3 (decisions §7.15); 3dc9117b4c |
| E4.5 | The report prompt | opus | complete | E4.4 | hubimport | desktop | — | B | — | moved to STC-48 R10: the run gaps of `artifacts/tail/triage-run-5.md` §3.3 (decisions §7.15); 3dc9117b4c |
| E4.9 | A player's own item keeps its numbers | opus | complete | E0.MC | ingest | all | map,diff (fold) | B | — | `artifacts/epic_4/E4.9_cycle_receipt.md` de628ae417 |
| E4.13n3 | Q-E1.7-7: a player-made item keeps its whole name; the sheet wraps it | opus | complete | E4.9 | ingest | all | map,adapter,sheet,print,diff (fold) | B | — | `artifacts/epic_4/E4.13n3_cycle_receipt.md` cb61d137b5 |
| E4.6 | Languages, biography and notes in their own fields | opus | complete | E4.4 | ingest | all | map,diff (fold) | B | — | moved to STC-48 R10: the run gaps of `artifacts/tail/triage-run-5.md` §3.3 (decisions §7.15); 3dc9117b4c |
| E4.7 | Wrong record names | opus | complete | E0.MC | names | all | data,hub,diff (fold) | B | — | moved to STC-48 R10: the run gaps of `artifacts/tail/triage-run-5.md` §3.3 (decisions §7.15); `artifacts/epic_4/E4.7_cycle_receipt.md` (close 2026-12-13) 3dc9117b4c |
| E4.8 | Item matching | opus | complete | E4.7 | ingest | root | map,diff (fold) | B | — | `artifacts/tail/triage-run-5.md` §3.1; `receipts.md` §3 tail close 3dc9117b4c |
| E4.10 | The path for a new Pathfinder book | opus | complete | E0.MC | books | root | — | B | fable | `artifacts/epic_4/E4.10_cycle_receipt.md` 7da9ca6a6a |
| E4.11 | Adventurer's Armory 2 and Melee Tactics Toolbox | opus | complete | E4.10, E4.7 | books | all | data,hub | B | — | `artifacts/tail/triage-run-5.md` §3.1; `receipts.md` §3 tail close 3dc9117b4c |
| E4.12 | The starter character of the operator's 2026-12-03 ruling (a drow two-weapon ranger), under its own name | opus | complete | E4.4, E4.7, E4.9, E4.11 | hubimport | desktop | hub,print | B | — | moved to STC-48 R10: the run gaps of `artifacts/tail/triage-run-5.md` §3.3 (decisions §7.15); 3dc9117b4c |
| E5.1 | A monster race is a race; its racial hit dice are class levels (the generic path) | opus | complete | E0.MC, E0.1 | monster | all | data,hub,classcore | B | fable | `artifacts/epic_5/E5.1_cycle_receipt.md` (close 2026-12-13) 3dc9117b4c |
| E5.2 | Guardian Naga and Spirit Naga levels on a naga; the known count policed | opus | complete | E5.1 | monster | all | adapter,classcore | B | — | `artifacts/tail/triage-run-5.md` §3.1; `receipts.md` §3 tail close 3dc9117b4c |
| E5.3 | Sorcerer/Cleric (Arcane) from its host race; a host-granted caster prints its spell rows | opus | complete | E5.2 | monster | all | adapter,classcore,print | B | — | `artifacts/tail/triage-run-5.md` §3.1; `receipts.md` §3 tail close 3dc9117b4c |
| E5.4 | The dragon's age kit and racial traits: the race of pf_goldielocks | opus | complete | E5.3 | monster | all | data,map,classcore | B | — | `artifacts/tail/triage-run-5.md` §3.1; `receipts.md` §3 tail close 3dc9117b4c |
| E5.MC | Merge check for Epic 5 | fable | complete | E5.1, E5.2, E5.3, E5.4, E0.1 | monster | all | — | B | — | `receipts.md` §3 E5.MC: the non-cargo parts pass; `tabled_caster` ok in run 5; the name clause read `origin/develop...HEAD` before the push 3dc9117b4c |
| E6.5 | Starfinder skill ranks at creation and on the sheet; the per-skill maximum refused in the backend | opus | complete | E0.MC | sf-sheet | desktop | sfcensus (fold) | B | — | `artifacts/epic_6/E6.5_cycle_receipt.md` 5f9f2b75c1 |
| E6.4b | An ability increase can be changed after the level-up | sonnet | complete | E6.5 | sf-sheet | desktop | sfcensus (fold) | B | — | `artifacts/epic_6/E6.4b_cycle_receipt.md` 234015a15c |
| E6.4a | The drone's picks are offered, saved and changed | opus | complete | E0.MC | sf-drone | all | classcore,sfcensus (fold) | B | — | `artifacts/epic_6/E6.4a_cycle_receipt.md` 9b292ddd3b (D-36) |
| E6.MC | Merge check for Epic 6: the census made again, 0 gap rows, GAP_CARDS empty | fable | complete | E6.4a, E6.4b, E6.5 | sf-sheet | all | sfcensus (fold) | B | — | `artifacts/epic_6/E6.MC_cycle_receipt.md` 1bf6d79691 (D-40) |
| E4.13a | The comparison reads the engine rows it skips | opus | complete | E0.MC | cmp | all | diff (fold) | B | — | `artifacts/epic_4/E4.13a_cycle_receipt.md` 8209c2fa1f |
| E4.13n2 | Q-E1.7-3: Craft, Perform and Profession are one skill per specialty | opus | complete | E0.MC | skills | all | data,hub,sheet,adapter,print,diff (fold) | B | — | `artifacts/epic_4/E4.13n2_cycle_receipt.md` (close 2026-12-13) 3dc9117b4c |
| E4.13n4 | Q-E1.7-11: the Chance Savior trait record, as a one-record exception | opus | complete | E0.MC, E0.2 | traits | all | data,map,hub,diff (fold) | B | — | `artifacts/tail/triage-run-5.md` §3.1; `receipts.md` §3 tail close 3dc9117b4c |
| E4.13b | A skill's parts are engine rows | opus | complete | E4.13a, E4.13n2 | skills | all | hub,print,diff (fold) | C | — | moved to STC-48 R1, R2, R4, R6: 19 rows left (`LEFT E4.13b`, `artifacts/tail/triage-run-5.md` §3.2; decisions §7.15) 3dc9117b4c |
| E4.13c | The parts of the totals are engine rows | opus | complete | E4.13a | engine | all | adapter,print,diff (fold) | C | — | `artifacts/tail/triage-run-5.md` §3.1; `receipts.md` §3 tail close 3dc9117b4c |
| E4.13n1 | Q-E1.7-1: the melee and ranged attack lines are base attack + ability + size, with every iterative attack | opus | complete | E4.13c | engine | all | hub,adapter,sheet,print,diff (fold) | C | fable | `artifacts/tail/triage-run-5.md` §3.1; `receipts.md` §3 tail close 3dc9117b4c |
| E4.13d | Armour and shield lines, the check penalty and the speed in armour | opus | complete | E4.13b, E4.13c, E4.8 | engine | all | data,hub,diff (fold) | C | — | moved to STC-48 R2, R1, R6: 13 rows left (`LEFT E4.13d`, `artifacts/tail/triage-run-5.md` §3.2; decisions §7.15) 3dc9117b4c |
| E4.13e | Weights and the load | opus | complete | E4.13d, E4.8, E4.13n3 | cmp | all | diff (fold) | C | — | moved to STC-48 R2, R4: 89 rows left (`LEFT E4.13e`, `artifacts/tail/triage-run-5.md` §3.2; decisions §7.15) 3dc9117b4c |
| E4.13k | Class numbers | opus | complete | E4.13c, E4.13d, E4.13h, E4.2 | engine | all | hub,map,adapter,classcore,diff (fold) | C | — | moved to STC-48 R6: 3 rows left (`LEFT E4.13k`, `artifacts/tail/triage-run-5.md` §3.2; decisions §7.15) 3dc9117b4c |
| E4.13f | A weapon row names the item | opus | complete | E4.13a, E4.13b, E4.13c, E4.13d, E4.13e, E4.13n1, E4.8 | engine | all | builds,diff (fold) | C | — | moved to STC-48 R1: 21 rows left (`LEFT E4.13f`, `artifacts/tail/triage-run-5.md` §3.2; decisions §7.15) 3dc9117b4c |
| E4.13o | Weapon lines no open card owned: a shield as a weapon line, a weapon with no Codex row, a second copy of a weapon, the damage ability | opus | complete | E4.13f | engine | all | diff (fold) | C | — | moved to STC-48 R1, R4: 16 rows left (`LEFT E4.13o`, `artifacts/tail/triage-run-5.md` §3.2; decisions §7.15) 3dc9117b4c |
| E4.13j | Worn items the totals miss | opus | complete | E4.13b, E4.13c, E4.13d, E4.13i, E4.13k, E4.13n2 | engine | all | data,hub,adapter,classcore,diff (fold) | C | — | moved to STC-48 R4, R1, R6: 7 rows left (`LEFT E4.13j`, `artifacts/tail/triage-run-5.md` §3.2; decisions §7.15) 3dc9117b4c |
| E4.13h | Casting numbers with no engine row | opus | complete | E4.13a, E4.13c, E4.1, E4.2 | spells | all | map,classcore,print,diff (fold) | C | — | moved to STC-48 R5, R3, R2: 17 rows left (`LEFT E4.13h`, `artifacts/tail/triage-run-5.md` §3.2; decisions §7.15) 3dc9117b4c |
| E4.13p | Item spells: an item's spell is imported and its numbers agree | opus | complete | E4.13h | spells | all | map,diff (fold) | C | — | `artifacts/tail/triage-run-5.md` §3.1; `receipts.md` §3 tail close 3dc9117b4c |
| E4.13q | Psionic manifesting numbers | opus | complete | E4.13h, E4.13k | spells | all | classcore,diff (fold) | C | — | moved to STC-48 R5: 1 rows left (`LEFT E4.13q`, `artifacts/tail/triage-run-5.md` §3.2; decisions §7.15) 3dc9117b4c |
| E4.13i | Races: Tiefling, Aasimar, darkvision, spell-like abilities | opus | complete | E4.13a, E4.13h | builds | all | hub,map,builds,diff (fold) | C | — | `artifacts/tail/triage-run-5.md` §3.1; `receipts.md` §3 tail close 3dc9117b4c |
| E4.13g | Special abilities and granted feats the sheet lacks | opus | complete | E4.13a, E4.13f, E4.13d, E4.8 | builds | all | hub,builds,diff (fold) | C | — | moved to STC-48 R2, R3: 68 rows left (`LEFT E4.13g`, `artifacts/tail/triage-run-5.md` §3.2; decisions §7.15) 3dc9117b4c |
| E4.13l1 | pf_goldielocks imports and its rows clear | opus | complete | E5.4, E4.4, E4.13e | cmp | all | diff (fold) | C | — | moved to STC-48 R7: 100 rows left (`LEFT E4.13l1`, `artifacts/tail/triage-run-5.md` §3.2; decisions §7.15) 3dc9117b4c |
| E4.13l2 | A drone companion file imports onto its mechanic; the sf_mechanic_drone rows clear | opus | complete | E6.4a, E4.4 | ingest | all | map,diff (fold) | C | fable | moved to STC-48 R3: 59 rows left (`LEFT E4.13l2`, `artifacts/tail/triage-run-5.md` §3.2; decisions §7.15) 3dc9117b4c |
| E4.13m | Starfinder names, bulk and credits | opus | complete | E4.13n3 | ingest | all | map,data,diff (fold) | C | — | moved to STC-48 R3: 7 rows left (`LEFT E4.13m`, `artifacts/tail/triage-run-5.md` §3.2; decisions §7.15) 3dc9117b4c |
| E4.13n5 | The six ruled rows: Q-E1.7-2, -4, -6, -8, -9, -10 | sonnet | complete | E4.13d, E4.13f, E4.13h, E4.13j | cmp | all | diff (fold) | C | — | `artifacts/tail/triage-run-5.md` §3.1; `receipts.md` §3 tail close 3dc9117b4c |
| E4.13 | The difference table is clear: every row had an owner, every owner is complete, the committed count is 0 | fable | complete | E4.13a, E4.13b, E4.13c, E4.13d, E4.13e, E4.13f, E4.13g, E4.13h, E4.13i, E4.13j, E4.13k, E4.13l1, E4.13l2, E4.13m, E4.13n1, E4.13n2, E4.13n3, E4.13n4, E4.13n5, E4.13o, E4.13p, E4.13q, E4.7, E4.8, E4.9, E4.11 | main | all | — | C | — | moved to STC-48 R7, R5, R1: 16 rows left (`LEFT E4.13`, `artifacts/tail/triage-run-5.md` §3.2; decisions §7.15) 3dc9117b4c |
| E4.MC | Merge check for Epic 4: gate G-E4, DoD rows 1 to 6 | fable | complete | E4.1, E4.2, E4.3, E4.4, E4.5, E4.6, E4.7, E4.8, E4.9, E4.10, E4.11, E4.12, E4.13, E5.MC, E6.MC | main | all | — | C | — | `receipts.md` §3 E4.MC: the count-0 and local-sample clauses moved to STC-48 (R1 to R7, R10; decisions §7.15); the rest pass 3dc9117b4c |
| E7.1 | The final scan, forward scope, the retrospective and the sweep (gate) | fable | complete | E0.MC, E4.MC, E5.MC, E6.MC | main | all | — | D | — | release check and UI smoke rows moved to STC-48 R10; sweep: 52 worktrees, 52 local and 51 origin stc47 branches removed, 1 kept (stc47/mix, 3 plus lines in git cherry); `receipts.md` §3 E7.1 sweep |
| E7.2 | Release notes, final; the pointer resolves to them | sonnet | complete | E7.1 | main | none | — | D | — | `receipts.md` §3 E7.2: E7_2_OK a3107f4863 |
| E7.3 | Architecture docs, with a claims critic over every added line | opus | complete | E7.2 | main | none | — | D | — | `receipts.md` §3 E7.3 truth-up and claims critic (open claims 0): E7_3_OK b45cc2f224 |
| E7.4 | Graphify, last, on a clean tree equal to origin/tranche-47 | sonnet | complete | E7.3 | main | none | — | D | — | `receipts.md` §3 E7.4: graphify ran at b11a3ce329, exit 0 |
| E7.5 | The pull request, the merge, and the publish watch on three systems (gate) | fable | complete | E7.4 | main | none | gate | D | — | `receipts.md` §3 E7.5: PR 448 merged b11a3ce329, publish run 49177883559 success (linux, macos; windows skipped on develop) |
| E7.6 | The merged develop goes into the tranche-48 and tranche-49 trees | sonnet | complete | E7.5 | main | none | — | D | — | `receipts.md` §3 E7.6: E7_6_OK; tranche-48 and tranche-49 merged locally, not pushed (no origin copy) |
