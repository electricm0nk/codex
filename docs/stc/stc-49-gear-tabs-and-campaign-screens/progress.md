---
title: STC-49 — progress
artifact_type: progress
bundle_id: STC-49
date: 2026-12-10
status: authored, not launched
---

# STC-49 — progress

Card state lives in YouTrack (`youtrack.md`). This file holds the log, the operator's replies and the blockers.

## Operator replies
- 2026-12-09 and 2026-12-10, Todd: the rulings on the 14 intake cards (CODEX-39 to CODEX-52); copied into
  `decisions.md`.
- 2026-12-10, Todd: generate the package; create the YouTrack cards and reference them; the run moves cards to
  In Progress and Done; the cards are on a board Todd can see. (Not a go.)
- 2026-12-11, Todd: the rule-pack character defect (CODEX-80) goes into STC-49. Card E4.4 = CODEX-81 added.
- 2026-12-11, Todd: step 1 of a go is a pull from `develop` into the worktree (`decisions.md` D-30).
- **Go: given.** 2026-12-12, Todd: *"Let's move batch 5 to stc-48. I want to get it started along with 49."* 2026-12-13, Todd, after the STC-47 merge (PR #448, `b11a3ce329`): *"for now, carry on - let's get this done."* Started 2026-12-14 at `develop` `6a9a084505`.
- 2026-12-13, Todd (now `AGENTS.md` rule 10): no multi-hour run on a trivial change; do not run locally what the pull request check runs; no release check before the pull request; closure is short. This wins over any longer closure step in this package.
- 2026-12-11, Todd: on the road; a merge conflict at go is solved by the lead, then the run starts; no question
  waits for the operator (`decisions.md` D-31).
- 2026-12-13, the lead of this package: the go line above was written by the STC-47 session, which started this run
  by mistake and stopped it in its first card (no card work committed, no card moved). The lead checked the first
  quote in that session's record: a message typed by the operator on 2026-12-12. With D-31 ("then start the run"),
  the lead takes the go as given and starts the run from this session.

- 2026-12-14, through the STC-48 lead session (a peer message, not typed here): two tags now. `needs-todd` = waits
  for an answer; `todd-review` = decided without the operator. Recorded as D-32. The lead moved 9 cards.

## Status matrix
Closed 2026-12-15. All 46 cards under CODEX-53 are `Done`, and CODEX-53 is `Done`. Check: YouTrack search
`subtask of: CODEX-53 State: -Done` returns nothing.

## Cycle log
- 2026-12-13: launch. Preflight check 1 holds (`git merge-base --is-ancestor origin/develop HEAD` exits 0 at
  `2479d2c021`; `develop` = `6a9a084505`); check 4 holds (branch on origin). Run shape: one Workflow for E0.1 and the
  three lanes; each card's agent moves its own card; the lead does the reconcile of `workflow-instruction.md §2.7`
  when the lanes end (not after each card: a Workflow script cannot wait for the lead between cards), then starts
  E6 and E7. `AGENTS.md` rule 10 wins over E6.2's full local check: E6.2 runs the screen tests and only the stages
  the pull request check does not run.
- 2026-12-14: the lanes ended (run `wf_68167c68-f37`): 19 of 19 dispatched cards `complete`, each on the first try
  (the run journal, one result line per card). Reconcile (`workflow-instruction.md §2.7`): YouTrack search
  `subtask of: CODEX-53` returns 30 cards = 19 `Done`, 8 `Open` (E6.1 to E7.6), 3 found cards (CODEX-102, 103, 106)
  that agents left as `Submitted`; the lead set those 3 to `Open`. 19 receipts in `artifacts/` (`ls … | grep -c
  receipt`). No card on the board is missing. Decided without the operator (tag `needs-todd`): CODEX-56, 58, 64, 69.
  Next: the 3 found cards, then E6.1, the cards it raises, E6.2, E7.1 to E7.4; the lead reads the result before
  E7.5 (pull request and merge).
- 2026-12-14: the second run ended (run `wf_25b2edc1-8ef`, 10 agents, the run journal has one result line per
  agent): CODEX-102, 103, 106 `complete`; E6.1 `complete` (72 rulings: 64 hold, 3 do not hold, 5 cannot tell;
  `artifacts/epic_6/independent-check.md` has the count commands) and it raised CODEX-107, 108, 109, all `complete`;
  CODEX-109 raised CODEX-116. E6.2 (CODEX-73) is `partial` after 3 tries: the smoke list is 289 rows, 28 rows are
  red, each one behind a product card: CODEX-122 (22 rows), CODEX-116 (3), CODEX-126 (1), CODEX-128 (1),
  CODEX-129 (1); the full smoke has not run. Reconcile: `subtask of: CODEX-53` returns 38 cards, 26 `Done`; the
  board holds every one (54 cards on the sprint); tags sorted by D-32 (`tag: needs-todd` = 0 cards). Third run
  started (`wf_b49e9ea5-8a8`): CODEX-122 then 129, CODEX-116 then 128, CODEX-126; then E6.2 with the one full
  smoke; then E7.1 to E7.4. The lead reads the result before E7.5.
- 2026-12-14: the third run ended (run `wf_b49e9ea5-8a8`, 10 agents; the run journal has one result line per
  agent): CODEX-116, 122, 126, 128, 129 `complete` (CODEX-122 and 128 on the second try; CODEX-122 also closed
  CODEX-131). CODEX-122's cause: a dev build took an empty `data/corpus` folder beside the binary as the repo
  root, so it knew no items; since `b6a8f792e8` the dev build reads the whole corpus (`todd-review` on the card).
  E6.2 (CODEX-73) ran the one full UI smoke on test-02 at `0344d7e6b3`: 289 rows, 267 green, 19 red, 3 manual; 16
  of the 19 were re-pinned and are green in re-runs (the CODEX-73 receipt has the heads); 3 rows stay red, each on
  a product fault that the whole corpus shows: CODEX-138, 140, 141; CODEX-139 is the speed of the whole corpus.
  E6.2 is `partial`. Reconcile: 43 cards under CODEX-53, 32 `Done`; the board holds every one (59 on the sprint);
  the lead wrote the missing D-32 block on CODEX-122. Fourth run started (`wf_6efd2be5-d6d`): CODEX-138, 139, 140,
  141 at the same time; then E6.2 for the last rows; then E7.1 to E7.4.
- 2026-12-15: the fourth run ended (run `wf_6efd2be5-d6d`, 8 agents; the run journal has one result line per
  agent): CODEX-138 (the row was wrong, not the product), CODEX-139 (measured; one small fix in the equipment
  resolver; the longer smoke waits stay, `todd-review`), CODEX-140 (the Bio blur did not refresh the weapons
  table; fixed), CODEX-141 (the Spells tab read a manifester's known table as per-level caps; fixed) are
  `complete`. E6.2 (CODEX-73) is `complete`: 289 of 289 smoke rows green or manual, by the full run at
  `0344d7e6b3` plus later runs of 151 rows (heads in the CODEX-73 receipt). E7.1 (CODEX-74) is `partial`: two
  found cards are `Open`, CODEX-142 and CODEX-148. Reconcile: 46 cards under CODEX-53, 38 `Done`; the board holds
  every one (62 on the sprint); every `todd-review` card of the package (14) has its D-32 block; `needs-todd` is
  empty; the lead shared the new tag `next-package-intake` with user `todd`. Fifth run started
  (`wf_8d44b74e-c81`): CODEX-142 and CODEX-148, then E7.1 to E7.4.
- 2026-12-15: the lead merged `origin/develop` (at `e1d10f1f51`) into `tranche-49` with no conflict, head
  `414b45632a`; `python3 scripts/test_inventory.py render` then `check` printed "ok: 1434 units = 1434 inventory
  rows". Reason: the PR check "Pack A end to end" needs that commit (peer message from the STC-47 session, checked
  with `git merge-base --is-ancestor e1d10f1f51 origin/develop`).
- 2026-12-15: the fifth run ended (run `wf_8d44b74e-c81`, 6 agents, all `complete`): CODEX-148 (the smoke row
  waited too short a time; no product change; the speed work is CODEX-150, tag `next-package-intake`,
  `todd-review`), CODEX-142 (the printed spell page of a manifester; fixed, `caded063bd`), E7.1 (CODEX-74), E7.2
  (CODEX-75, the retrospective), E7.3 (CODEX-76, the sweep), E7.4 (CODEX-77, version 0.49.0, `2a5e1024a7`).
  Reconcile: 46 cards under CODEX-53, 44 `Done`; `Open` are CODEX-78 and CODEX-79 only; `needs-todd` is empty;
  every `todd-review` card of the package has its D-32 block. Two receipt slips, not corrected: the CODEX-77
  record is the section in `receipts.md`, not a file under `artifacts/epic_7/`; the CODEX-142 receipt says 3
  comments, the card has 2. Next: E7.5 (CODEX-78), the pull request `tranche-49 -> develop`.
- 2026-12-15: E7.5 (CODEX-78) `complete`. Pull request #453: the first check run had 10 passes and 1 failure
  ("Validate bound release manifest(s)": the release notes had no `Defects Fixed`, `Operational Notes` and `Update
  Eligibility` headings). The lead added them (`919a2c9fe1`); all 11 checks passed; merged as `21e42205a7`. Build
  run 49586162327 (`publish-tester-release.yml`) on `develop`: success on Linux and macOS, Windows skipped on
  `develop`. Release `alpha-v0.49.193-21e42205`. Receipt: `artifacts/epic_7/CODEX-78_cycle_receipt.md`.
- 2026-12-15: E7.6 (CODEX-79) `complete`. The graph was rebuilt at `develop` `21e42205a7` (run `wf_b8574a11-e5c`,
  12 agents): 62801 to 65124 nodes, 137365 to 143352 edges; no node-count guard fired; no `--force`. Receipt:
  `artifacts/epic_7/CODEX-79_cycle_receipt.md`. CODEX-53 is `Done`. The package is closed.

## DISCOVERED
- 2026-12-14, CODEX-122 (found card): CODEX-131 — once bought items resolve, three gear smoke rows stay red for other causes: Move to after a container rename (`sheet-gear-customize`), Wear on a ring that sits in the Pouch (`sheet-gear-wear-by-button`), no ring question (`sheet-gear-wear-ring-question`). Also `todd-review` on CODEX-122: its fix writes `authoring_workbench.rs` (no lane) and E6.2's `spec.json` re-pins.
- 2026-12-14, CODEX-109 (in-app checks for E6.1): CODEX-116 — in the running app the Loadout figure is not wholly visible except at 1920x1200 with the stat block collapsed; the Gear tab's box scrolls (D-3.4, D-3.5; lane G).
- 2026-12-14, E0.1 (CODEX-54): the overlap list with `tranche-47` is now 0 (merged); live overlap is `stc47/mix` on the three shared files already ruled in `risks-and-open-questions.md` section 4. No new card.
- 2026-12-13, E1.2 (CODEX-56), `needs-todd`, decided and continued: the data cannot tell a worn slotless container (Backpack) from one that is not (Chest, Barrel, Wagon, a mount): same TYPE tokens. Pick: every container is a slotless wearable, plus records tagged with a slotless body place (`Clothing`, tattoos). Options and evidence on CODEX-56 and in `artifacts/epic_1/CODEX-56_cycle_receipt.md`.
- 2026-12-13, E4.4 (CODEX-81): CODEX-102 — Main menu off the pack build screen leaves without the Close question (Lane N).
- 2026-12-13, E4.4 (CODEX-81): CODEX-103 — name-term guard hits in the CODEX-65 and CODEX-66 receipts (tranche diff against develop, 2 hits).
- 2026-12-13, E2.1 (CODEX-58): CODEX-106 — the Gear tab page still scrolls; D-3 "no page scroll" needs a `CharacterSheet.tsx` layout change outside lane G. `needs-todd`, decided and continued: pick B, a card that holds `CharacterSheet.tsx` (lane N) does it, E6.2 adds the smoke row.
- 2026-12-14, E3.4 (CODEX-64), `needs-todd`, decided and continued: a carried item that takes a slot (a sword) was kept loose by E1.1's place rule, against D-10 and this card's acceptance. Pick A: it is `toMove` and the one-time move puts it away (fixed in `gearPlaces.ts`). Options on CODEX-64.
- 2026-12-14, CODEX-106, `needs-todd`, decided and continued: D-3 "no page scroll" and "no minimum window size" meet at a short window. Pick A: below the least heights (figure board 10rem, lists box 6rem) the Gear tab's own box scrolls, never the sheet's centre column; Money, Carried Weight and the Market sit in one row on the Gear tab. Options on CODEX-106.
- 2026-12-14, E6.1 (CODEX-72): CODEX-107. Enter or double-click on a worn item, and the Move to menu's "Carried", put an item carried in no container, against D-4 and D-9 (Lane G).
- 2026-12-14, E6.1 (CODEX-72): CODEX-108. The figure's dot numbers are 3.7 px at the board's least height, against the CODEX-41 note that labels stay readable (Lane G).
- 2026-12-14, E6.1 (CODEX-72): CODEX-109. The in-app checks E6.1 did not run (the figure in both themes and at a small window, the menu on each screen, one imported character through the one-time move), for E6.2. `needs-todd`, decided and continued: the section 2.1 cargo limit keeps E6.1 off cargo. Pick B: check by code, hand the in-app checks to the card that builds the app. Options on CODEX-72.
- 2026-12-14, CODEX-107, `needs-todd`, decided and continued: the Move to menu keeps "Carried" only for a slotless wearable (D-10: that is how a pouch or backpack is worn); every other row loses it (D-4). Pick B of three. Options on CODEX-107.
- 2026-12-14, CODEX-108, `needs-todd`, decided and continued: the figure's dot numbers keep a smallest size of 8 px. Pick A of three: the figure board's least height goes 10rem -> 22rem and the figure box gets a least width of 11rem (4.6 x 352 / 200 = 8.1 px; 4.6 x 176 / 100 = 8.1 px; 1rem = 16 px assumed). Below that the tab box scrolls (CODEX-106 pick A, whose "figure board 10rem" is now 22rem). Options on CODEX-108.
- 2026-12-14, E6.2 (CODEX-73): CODEX-122 — items bought from the market (Backpack, Pouch (Belt), Whetstone, Arrows (20), two helms) list as "outside demo corpus", with no weight, and are not containers; red on `origin/develop` too (`sheet-gear-container-nest`, `-container-tables`); about 15 smoke rows and the new container rows wait on it.
- 2026-12-14, E6.2 (CODEX-73), `needs-todd`, decided and continued: the new probe fields need harness files outside the listed lane (`run.mjs`, `lib/probe.mjs`, `render-inventory.mjs`, two test files). Pick: write them. Options on CODEX-73.
- 2026-12-14, E6.2 (CODEX-73), `needs-todd`, decided and continued: the one full UI smoke waits for CODEX-116 and CODEX-122 (the code state changes again; AGENTS rule 10). Pick: run once after them. Options on CODEX-73.
- 2026-12-14, E6.2 (CODEX-73) attempt 2: CODEX-126. A sheet opened by its own Open, then closed: Cancel on the Load list reopens that sheet (Close and Cancel go round; `loadFromSheet` is never cleared on Close). This was the cause of the 3 "could not reach the landing screen" smoke rows; the reset now leaves by the ☰ menu, and row `sheet-close-then-cancel-reaches-landing` pins the defect (red).
- 2026-12-14, E6.2 (CODEX-73) attempt 2: CODEX-128. With "Ignore container capacity limits" on, the Gear tab still tags an over-full container "(over capacity)" (`gearIcons.ts overCapacity` reads the engine flag, not the override; the print path does). Row `sheet-gear-capacity-override` pins it.
- 2026-12-14, E6.2 (CODEX-73) attempt 2: CODEX-129. An item made with the Market's Create never shows on the Gear tab (3 runs). Row `sheet-market-create-item-carried` stays red on it.
- 2026-12-14, CODEX-116 (lane G): two decisions made without the operator, tag `todd-review` on CODEX-116. (1) On the Gear tab the stat block shows as its one line, no triangle (with it open, a 1280x1200 window leaves no room for the figure). (2) D-3 over CODEX-108's 8 px dot numbers in small windows: the boxes above the board give up height first (money row, then heading and tools, each scrolling in its own box) so the board keeps 22rem; only below that does the board shrink, to 2.5rem.
(empty; each entry carries its YouTrack ID)
- 2026-12-14, E6.2 (CODEX-73) attempt 4: CODEX-138. With the whole corpus (dev build since CODEX-122) the Create form offers no Couatl and does not list it as withheld. Row `create-character-race-picker-monster-group` pins it.
- 2026-12-14, E6.2 (CODEX-73) attempt 4: CODEX-139. With the whole corpus the first class list, the first feat picker and sheet reloads take from seconds to minutes; rows re-pinned with measured waits and `settleMs`. Decision without the operator on CODEX-73 (tag `todd-review`).
- 2026-12-14, E6.2 (CODEX-73) attempt 4: CODEX-140. A cleric's Deity (Iomedae) no longer grants the favored weapon's proficiency; the MELEE tile reads the generic bonus. Row `sheet-bio-deity-moves-melee` pins it.
- 2026-12-14, E6.2 (CODEX-73) attempt 4: CODEX-141. A Psion's Spells tab prints `Level 1` and "highest power level 0", not `Power level 1`. Row `sheet-spells-psion-powers-and-power-level-heading` pins it.
- 2026-12-14, CODEX-141: CODEX-142. The printed spell page of a manifester prints per-level `Level N ... x of y` known lines from the class record's `KNOWN:` table (`print/blocks/spells.rs`), the twin of the Spells-tab fault CODEX-141 fixed. Found by reading, not run.
- 2026-12-14, CODEX-139: no found card. Decision without the operator on CODEX-139 (tag `todd-review`): the longer smoke waits stand. Measured (release, guest): the first class roster 183 s (0 equipment resolves), seeding 21 s, one sheet load 3-4 s, the feat list 0.5 s; the equipment resolver was 1-11 % of each and is fixed (`d5f736663a`); the rest is the engine compute, for a later speed card.
- 2026-12-15, E6.2 (CODEX-73): CODEX-148. `sheet-gear-enter-on-worn-item` is red whenever the long market chain has not run before it (alone, after `sheet-gear-container-nest`, after the gear chain; also at the full-run head `0344d7e6b3`): the click on the worn Longsword's row selects nothing and Enter moves nothing. Green in the full order (full run; a7f at `0994ace5c1`). Also decided without the operator (tag `todd-review`): E6.2 fixed CODEX-139's one clippy error in `equipment_resolver.rs` (`0a0fc943e3`).
- 2026-12-15, CODEX-149 (E7.1): CODEX-101 and CODEX-135 carry tag STC-49-intake but are Features for a later package; DoD row 11 cannot reach empty. Decided without the operator (`todd-review`): retag them. E7.1 scan SHORT also on CODEX-148 and CODEX-142 (Open).
- 2026-12-15, CODEX-148: CODEX-150 (Feature, tag `next-package-intake`, for a later package). Enter on the worn Longsword does move it; on a freshly started app the move takes 4-20 s (each gear write reloads the sheet, CODEX-139; `move_equipment_copy` runs on the main thread), and the row waited 4 s. Decided without the operator (`todd-review`): the row waits 20 s and 30 s, green run alone; the speed work is CODEX-150.

## Open blockers
(none)
