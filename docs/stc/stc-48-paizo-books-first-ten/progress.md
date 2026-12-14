---
title: STC-48 — progress
artifact_type: progress
bundle_id: STC-48
date: 2026-12-09
status: authored, not launched
---

# STC-48 — progress

Card state lives in YouTrack (`youtrack.md`). This file holds the log, the operator's replies and the blockers.

## Operator replies
- 2026-12-09, Todd: write the package, **do not start it**. (Not a go.)
- 2026-12-09, Todd: the ten books stay; Heroes of Golarion stays; do not check any book's OGL page; license rules in `decisions.md` D-4, D-5; cloud run shelved.
- 2026-12-11, Todd: the sheet-PDF requirement (CODEX-82) *"belongs in either 48 or 49"*; the STC-49 lead chose 48; Todd told this lead to put it in the package and make the cards. Done the same day: Epic E6, CODEX-83…87.
- **Open questions to Todd (on CODEX-83, `needs-todd`, asked 2026-12-11):** what "template" means; the licence; the 58 MB size. E6.2–E6.5 wait for all three.
- 2026-12-11, Todd: step 1 of the go is a pull of `develop` into the worktree. A merge conflict: the lead resolves it and starts the run; no questions at the go (`decisions.md` D-22).
- **Go: given.** 2026-12-12, Todd: *"Let's move batch 5 to stc-48. I want to get it started along with 49."* 2026-12-13, Todd, after the STC-47 merge (PR #448, `b11a3ce329`): *"for now, carry on - let's get this done."* Started 2026-12-14 at `develop` `6a9a084505`.
- 2026-12-13, Todd (now `AGENTS.md` rule 10): no multi-hour run on a trivial change; do not run locally what the pull request check runs; no release check before the pull request; closure is short. This wins over any longer closure step in this package.
- 2026-12-14, lead: the work STC-47 moved here (`docs/stc/stc-48-intake.md`: the 436 difference rows as packets R1 to R11) gets its cards from a first intake step of the run; the packets run after the E6 chain, before E2.2. The operator is away: a question that would wait for the operator is decided by the agent's recommended option, flagged `needs-todd` as "decided without the operator, may be overturned", and the run goes on (the operator's words of 2026-12-11 quoted in `workflow-instruction.md §0`). Not permitted by this: a forced push, a commit on `develop`, a publisher file or art in the repo.

- 2026-12-13, Todd, to this lead (the STC-48 session): *"Start this package using ultracode"*. The start of 2026-12-14 written above was made by the STC-47 session by mistake and stopped by it (its hand-over message); nothing ran after E0.1 and a few minutes of E0.2. This lead starts the run at `develop` `6a9a084505` (`git rev-parse --short origin/develop`), `tranche-48` `fe85cc12a6`.
- 2026-12-13, lead: E0.1's finding (STC-47 E4.11 acceptance lines (a) and (b) missing from B6/B7) is written into `epic-breakdown.md` B6 and B7 by the lead in the launch commit; no separate card (a docs-only change of two sentences, done before E1.1). Line (c) was already covered.
- 2026-12-13, lead: the three questions on CODEX-83 follow the away rule of the line above: E6.1 takes the lead's pick for the meaning of "template" (fill the PDF form) and for the size (a smaller copy in the pack), and goes on as if the licence answer is yes. Reason it is safe: no publisher file enters this repo in either case (`decisions.md` D-17); a "no" on the licence later only means the pack does not carry the form. The tag `needs-todd` stays on CODEX-83 until Todd answers.
- 2026-12-13, E6.1 (CODEX-83), the three answers. Found while reading the handover (outside the repo, last changed 2026-12-11): Todd had answered two of them on 2026-12-11, to the STC-49 lead; the package text was written without it. Evidence and counts: `artifacts/epic_6/E6.1_cycle_receipt.md` §3–4.
  1. **Template (D-16): fill the PDF form.** 2026-12-11, Todd, verbatim (handover §3): *"fill in the pdf. the pdf needs to ship inside of the pack. we can't expect the user to have the file and that the file they have is the exact same version"*. D-16 is confirmed. The form has 270 usable fields (receipt §1), so no fallback to text at fixed places.
  2. **Licence (D-21): yes.** Todd did not say the word; the handover reads "the pdf needs to ship inside of the pack" as his decision. Away rule: yes. Decided without the operator, may be overturned.
  3. **Size (D-18): the 50 MB limit stays; the pack carries a copy without the drawing program's private editing data (about 3 MB, an estimate).** This **departs from the handover**, which records (not in Todd's words) a limit of 500 MB and "no smaller copy is needed". Reason: 54,928,596 of 57,803,864 stream bytes (95.0%) are editing data no viewer reads (receipt §3), so the copy keeps every page, field and picture; a limit change is a major rules version (`docs/packs/versions.md`). Decided without the operator, may be overturned: if Todd keeps 500 MB, E6.2 is a 2.0 step, not 1.1. `needs-todd` stays on CODEX-83.
  For the lead: D-16's "NOT yet confirmed" and D-21's "open" are now answered as above; E6.4 must write appearance streams for filled text fields (69 text widgets have none, `NeedAppearances` absent; receipt §3).

## Status matrix
Launched 2026-12-13. 28 work cards, all `Open`, on the board `Codex STC-48`. Check: YouTrack search `subtask of: CODEX-1 State: -Open` returns nothing.

## Cycle log
- 2026-12-13, lead: run 1 started, `Workflow` run `wf_c12fafaa-c14` at `tranche-48` `21076091a8`. It holds E0.2, E0.3 (cards for the work STC-47 moved here), E1.1 to E1.10, E3.1, E6.1 to E6.5, the import packets, E2.1 and E2.2. Each card has an independent checker after it. It stops before E4 and E5; the lead starts run 2.
- E0.2 (CODEX-17) | complete (attempt 2: receipt evidence added) | see `git log --grep E0.2` on tranche-48 | `artifacts/epic_0/E0.2_cycle_receipt.md`
- E0.3 (CODEX-88) | complete | `922408732b` | `artifacts/epic_0/E0.3_cycle_receipt.md` (intake CODEX-89 Done; Epic E7 = CODEX-90…100; item 5 -> CODEX-101; `decisions.md` D-23, `needs-todd` on CODEX-88)
- E3.1 (CODEX-30) | complete | see `git log --grep E3.1` on tranche-48 | `artifacts/epic_3/E3.1_cycle_receipt.md` (32 rows; Dreamscarred gate Q1 `needs-todd` on CODEX-30, pick A)

- E6.1 (CODEX-83) | complete | `883f75bc5b` | `artifacts/epic_6/E6.1_cycle_receipt.md` (270 fields, no active content; three rulings in Operator replies, decided without the operator, `needs-todd` kept)
- E6.2 (CODEX-84) | complete | `bfb78724d0` | `artifacts/epic_6/E6.2_cycle_receipt.md` (rules 1.1: one form at `form/sheet.pdf`, field map `form/fields.json`, `LinkError::FormMap`; 1.0 example passes unchanged; 23 pack doc/schema tests, 96 crate tests)
- E6.3 (CODEX-85) | complete | `f011e99b8d` | `artifacts/epic_6/E6.3_cycle_receipt.md` (8 rules, 8 tests, 8 error kinds; form read with lopdf; codex-pack 105 passed, packs-full PASS; a map with no form is refused)
- E7.11 (CODEX-100) | complete | `ecf71c12b4` | `artifacts/epic_7/E7.11_cycle_receipt.md` (T-1 response AC 18 vs sheet 19 fixed; T-2 CMD words 39 vs value 35 fixed; T-5 Recompute writes no sets file; T-6 found real: Chain Shirt Barding read as light armour, fixed; T-4 D-52 kept, dropped race kind printed as a note)
- E7.11 (CODEX-100) attempt 2 | complete | `ecf71c12b4` (code, unchanged) | `artifacts/epic_7/E7.11_cycle_receipt.md` (receipt names the landed SHA ecf71c12b4 and its rebase base 6b3ef4651284 with the patch-id proof; root 26, desktop 77, parity 2 passed on the landed tree 9fb5a8be03, guest test-02)
- E7.11 (CODEX-100) attempt 3 | complete | `3f3e6577e1` | `artifacts/epic_7/E7.11_cycle_receipt.md` (D-52 id taken out of scripts/book_onboarding_check.py, rule stated in words, test asserts no D-<n> id in the note; receipt YouTrack comment count corrected to 5)
- E6.4 (CODEX-86) | complete | `2552f6394b` | `artifacts/epic_6/E6.4_cycle_receipt.md` (form filled from engine rows; overflow: … in the field + whole value on an added page + warning; foot line a locked note on every page; packs:: 35 passed, desktop 1704 passed)
- E6.5 (CODEX-87) | complete | see `git log --grep E6.5` on tranche-48 | `artifacts/epic_6/E6.5_cycle_receipt.md` (example pack form built by scripts/build_example_form.py, rules 1.1; example character fills it; packs:: 36 passed, packs-full PASS)
- E7.3 (CODEX-92) | partial | `95c3f5ee03` | `artifacts/epic_7/E7.3_cycle_receipt.md` (0 of 84 rows closed, `LEFT48 R3` -> 84; second AI saved under Control Net's slot; remainder: drone 59, engine-required default rows 14, PF feat targets 3, SF exocortex 6, SF bulk/credits 2; scope decision `needs-todd` on CODEX-92: re-dispatch with the unowned engine files after E7.2 lands CODEX-111)
- E7.3 (CODEX-92) attempt 2 | partial | `ab34aa4a63` (rebased SHA in git log --grep 'E7.3: sf_mechanic bulk') | `artifacts/epic_7/E7.3_cycle_receipt.md` (1 row ruled: sf_mechanic bulk, Armory diffraction cloak bulk 1; `LEFT48 R3` -> 83, count 435; wizard 2 traced -> CODEX-117 (E7.4), witch 1 traced -> CODEX-118 (E7.8); E7.2 still Open so CODEX-111 not landed; remainder 59 + 14 + 3 + 6 + 1)
- E7.1 (CODEX-90) | partial (32 of 39; LEFT48 R1 39 -> 7) | `0e1bc68c51` | `artifacts/epic_7/E7.1_cycle_receipt.md` (Throw Anything, GBoA damage, alchemical silver, ACP on attacks in non-proficient armour, finesse on tagged weapons, Shield Focus, Dragon Disciple natural armour; 2 thrown #N rows ruled; count 435 -> 403; remainder CODEX-113, CODEX-114, CODEX-115)
- E7.3 (CODEX-92) attempt 3 | partial | rebased SHA in `git log --grep 'E7.3: fighter bonus Weapon Focus'` | `artifacts/epic_7/E7.3_cycle_receipt.md` (9 rows closed by engine change: fighter bonus Weapon Focus on any weapon 3, empty spellbook no refusal 4, Rapid Reload / Improved Natural Attack picks 2; count 426; `LEFT48 R3` -> 74 = drone 59 (CODEX-112) + granted feats 4 (found CODEX-119, E7.2) + psion power target 1 + exocortex 6 (CODEX-111) + credits 1 + witch 1 (CODEX-118) + wizard 2 (CODEX-117))
- E7.1 (CODEX-90) attempt 2 | complete (39 of 39; LEFT48 R1 7 -> 0, R1_OK) | `a5ee506e30` | `artifacts/epic_7/E7.1_cycle_receipt.md` (Power Attack toggle on in the engine: pf_Paladin flail 3 closed, its spiked gauntlet 3 new rows ruled (CRB all melee attacks); masterwork tools MWORKT: pf_Rogue Disable Device 2 closed; shifter off-hand gauntlet 2 ruled (CRB Two-Weapon Fighting); ruled_rows.py: several rulings per mechanism; count 394 -> 387; CODEX-113/114/115 closed)
- E1.1 (CODEX-18) | complete | `39b6a882f9` | `artifacts/epic_1/E1.1_cycle_receipt.md` (adventurers_armory: equipment 293/293, feat 4/4 held; find() prefers a numeric equipment printing; found CODEX-104 Done, CODEX-105, CODEX-120; CODEX-110 withdrawn)
- E7.4 (CODEX-93) attempt 2 | complete (35 of 35; LEFT48 R4 -> 0; skald claw category row printed by the engine, CODEX-124; count 349) | rebased SHA in `git log --grep "E7.4: a class feature"` | `artifacts/epic_7/E7.4_cycle_receipt.md` (attempt 1 was: partial 34 of 35)
- E7.4 (CODEX-93) attempt 3 | complete (35 of 35; `LEFT48 R4` -> 0, `R4_OK` pasted in the receipt; Dragon Bite and Hair category rows unit-tested; CODEX-124 Done and on the board) | rebased SHA in `git log --grep "E7.4: attempt 3"` | `artifacts/epic_7/E7.4_cycle_receipt.md`
- E7.4 (CODEX-93) | partial (34 of 35; LEFT48 R4 35 -> 1) | rebased SHA in `git log --grep 'E7.4: the comparison reads'` | `artifacts/epic_7/E7.4_cycle_receipt.md` (SF bulk read as gear weight 23, skald shifter claw line 7, Perception pair 4 ruled Q-E1.7-9, 3 new SF bulk-L rows ruled; also CODEX-117 wizard cantrips of the file's books: R3 -2, R5 -1; count 387 -> 350; remainder 1 row: engine category row, CODEX-124, E7.1's files)
- E1.1 (CODEX-18) attempt 2 | complete | see `git log --grep 'E1.1 attempt 2'` on tranche-48 | `artifacts/epic_1/E1.1_cycle_receipt.md` (receipt only: B7 inventory command corrected, other-book files 61 not 62, section 6 audit output pasted, B4 and B3 evidence, desktop suites of the card re-run at 2083688b1a; found CODEX-125)
- E1.1 (CODEX-18) attempt 3 | complete | see `git log --grep 'E1.1 attempt 3'` on tranche-48 | `artifacts/epic_1/E1.1_cycle_receipt.md` (receipt only: the reach tests ran red at the parent 72ab801df8, 0 passed 3 failed; starter_seed already fails at 72ab801df8 with the same one-line Weapon Focus drift, so CODEX-125 predates the card; marketFilters.test.ts passes on the changed fixtures, 1/1)
- E7.5 (CODEX-94) | partial (13 of 16 by this card, wizard row closed by E7.4; LEFT48 R5 16 -> 2; remainder: psion caster level CODEX-121, unchained summoner times 6 vs 7 CODEX-123; count 349 -> 336) | rebased SHA in `git log --grep 'E7.5: casting numbers'` | `artifacts/epic_7/E7.5_cycle_receipt.md`
- E7.6 (CODEX-95) | partial (13 of 14; `LEFT48 R6` 14 -> 1) | `49e48dc1e3` | `artifacts/epic_7/E7.6_cycle_receipt.md` (fast movement with two classes 2, untrained Knowledge parts 8, headband ranks 2, fighter speed ruled CRB Armor Training 1, `needs-todd`; count 336 -> 323; remainder 1: oracle move.walk follows its load, E7.2 CODEX-91)
- E7.6 (CODEX-95) attempt 2 | partial (13 of 14; `LEFT48 R6` -> 1, `LEFT48 R2` -> 140) | no code change, receipt commit in `git log --grep 'E7.6: attempt 2'` | `artifacts/epic_7/E7.6_cycle_receipt.md` (remainder 1: oracle move.walk 30/20 follows Celestial Armor's weight, corpus `weight_lbs` null -> Chainmail (Base) WT:40; E7.2 CODEX-91 files, card not started)

## DISCOVERED
- CODEX-101 (from E0.3): monster, kit and racial-hit-dice classes past the first three (`docs/stc/stc-48-intake.md` item 5); `Feature`, tag `STC-49-intake`, no parent, not on the board.
- CODEX-111 (from E7.3): the converter emits no record for the mechanic's AI level divestment options; 6 R3 rows wait on it; E7.2's files.
- CODEX-112 (from E7.3): the drone needs an engine total, its print, and the import gate's `companion_view` (E7.4's file); 59 R3 rows.
- CODEX-117 (from E7.3): the import gate's wizard cantrip list reads every book, the file loads three; 2 R3 rows; E7.4's file.
- CODEX-118 (from E7.3): "Accursed Hex" resolves to the mythic printing (`find`, newest feat printing) and grants its mythic output; 1 R3 row; E7.8's file.
- CODEX-113 (from E7.1): masterwork tools from an import give no skill bonus (pf_Rogue Disable Device, 2 rows); importer + engine.
- CODEX-114 (from E7.1): shifter off-hand spiked gauntlet line, PCGen 10 / 1d4+4 vs Codex 2 / 1d4+2 (2 rows); undiagnosed.
- CODEX-115 (from E7.1): Power Attack toggle from an import (pf_Paladin heavy flail, 3 rows); `needs-todd`, decided without the operator: engine support.
- CODEX-119 (from E7.3 attempt 3): four granted feats PCGen does not hold come from the converted package (alchemist Extra Bombs, bloodrager Eschew Materials at 3, cavalier Skill Focus via Expert Trainer); 4 R3 rows; E7.2's files.
- CODEX-104 (from E1.1): `book_onboarding_check.py` asked every book for a `rules_catalog` module; fixed in E1.1 (the place applies to a book with spells). `Task`, on the board.
- CODEX-120 (from E1.1): Rosewood's source row joins `SPROP:` onto `BONUS:COMBAT|AC|2|TYPE=Armor`, so its +2 armour bonus reaches no AC row and it shows no words. `Task`, on the board, `needs-todd` (pick: own card, converter token split).
- CODEX-105 (from E1.1): `enrich_equipment_raw_tokens` (whole corpus) and `gen_equipment_gap_tables` rewrite held books' committed data; E1.1 reverted them. `Task`, on the board, `needs-todd` (pick: fold into E7.2).
- CODEX-124 (from E7.4): the engine prints no `combat.weapon_category.<slug>` row for a class feature's attack (shifter claws); 1 R4 row (skald); E7.1's files.
- CODEX-125 (from E1.1 attempt 2): `character_hub::starter_seed_tests::starter_seed_the_imported_starter_json_is_the_converters_output_for_its_build` fails at tranche-48 `2083688b1a`: the converter now keeps the file's Weapon Focus (Scimitar) as the fighter bonus pick where the committed `starter_drow_ranger.import.json` holds longsword (`CODEX_WRITE_IMPORTED_STARTER=1`, then a `jq -S` diff: 1 line). Read from dd905409d3 and 1b1b72b812 (E7.3), not bisected. The PR check runs this test, so it is on the Definition of Done. `Task`, on the board, related to CODEX-92, `needs-todd` (pick: E7.3's owner rewrites the JSON after checking the pick).

## Open blockers
Launch gate: STC-47 is not merged to `develop` (`decisions.md` D-6). This is a gate, not a blocker entry; E0.1 checks it.
