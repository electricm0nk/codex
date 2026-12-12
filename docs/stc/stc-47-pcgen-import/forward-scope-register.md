---
canonical: true
owner: operator
bundle_id: STC-47
slug: pcgen-import
canonical_branch: tranche-47
artifact_type: forward-scope-register
date: 2026-12-06
status: authored, not launched
---

# STC-47 Forward-Scope Register

This file is the planning entry point. §1 – §3 sort the work that came **into** STC-47 from STC-45. §4 holds the
**planned capability deferrals** that go **out**: scope that is not in the Definition of Done
(`scope-draft.md §4`), each with a condition, a checker and an accepted cost
(`../../governance/deferral-revisit-doctrine.md`). §5 lists what is excluded. §6 lists what STC-48 receives.

**What can never be here:** a card of `kanban.md`, or any part of a Definition of Done row that the run did not
finish. That is a blocker (`../../governance/blocker-closure-doctrine.md`). No cycle adds a row; only the operator
moves scope into this file. E7.1 re-checks every condition below and writes the result in its receipt.

Every command runs from the repo root on `tranche-47` at `b7de7a56a5`. `S` is `docs/stc/stc-45-abilities-feedback`.

## §1 Committed (came in with a handoff)

| Item | From | Where here |
|---|---|---|
| The PCGen import: STC-45's Epic 4, 28 cards, none started (`awk '/^### E4\./{n++}END{print n}' $S/epic-breakdown.md` prints 28) | operator, 2026-12-05: *"Move all of e4."* (`../stc-47-intake.md` item 9; `$S/decisions.md §15`; STC-45 deferral P-9) | Epic E4 (36 cards: 28 moved, E4.13l and E4.13n split, three new); DoD rows 1 – 6 |
| The 26 scout plans for those cards (`ls $S/artifacts/epic_4/scout \| awk 'END{print NR}'` prints 26) | the same move. Leads, not evidence | each card's read step; `decisions.md §4` |
| The difference table: the committed ceiling of 10,735 rows (`cat tests/fixtures/pcg_characters/difference-count.txt`) | STC-45 Epic 1 and card E3.16 | E0.3 re-derives it; E4.13 closes it at 0; DoD row 1 |
| The three monster classes: Guardian Naga, Spirit Naga, Sorcerer/Cleric (Arcane) | operator, 2026-12-05: *"Move to stc-47. We do want characters to play monster classes but it isn't a priority"*; scope of 2026-12-06: "Keep the first 3 in 47" (`../stc-47-intake.md` item 8; STC-45 deferral P-8) | Epic E5; DoD row 7 |
| The rest of Starfinder: the 27 open census rows of 219 choice rows (`awk -F'\t' 'NR>1{n[$9]++}END{for(k in n)print n[k],k}' $S/artifacts/epic_6/sf-choice-census.tsv`): 10 skill ranks, 15 never offered, 1 other, 1 ability increase | the same ruling of 2026-12-05; skill ranks ruled "Creation + sheet" on 2026-12-06 (`../stc-47-intake.md` item 10; STC-45 deferral P-10) | Epic E6; DoD row 8 |
| The ten rulings on the rule differences: Q-E1.7-1, -3, -7 are fixes, Q-E1.7-11 adds a data record, six are `ruled` rows | operator, 2026-12-06 (`decisions.md §2`) | E4.13n1 – E4.13n5 |
| The two refused files: both made to work | operator, 2026-12-06: "Make both work" (`decisions.md §1.6`) | E4.13l1 (via E5.4), E4.13l2 (via E6.4a) |
| The graphify refresh the STC-45 closure left open (STC-45 deferral P-11) | operator, 2026-12-06: *"I think we can defer graphify updates until after stc47 or 48"*. Not deferred here: this package's closure runs it, last | E7.4; DoD row 12 |
| Retargeting every "retire in 0.47" note to 0.48 | operator, 2026-12-06 (`decisions.md §1.5`); STC-45 card C2 did the same for 0.46 | C1; DoD row 9 |

## §2 Structurally implied

| Item | Why it is required | Where here |
|---|---|---|
| The instruments STC-45 built, read again at this base | the comparison and the difference table were made on `tranche-45`; the three shapes the comparison skips and every row's owner must be known before a card is priced | E0.3, E0.4 |
| The monster class, kit class and racial-hit-dice count | the scope of "the three" is only a boundary if the rest is counted; the later package is sized from it | E0.1 |
| The missing-trait count | row 1 of the Definition of Done names it; Q-E1.7-11 added one trait and the test set may name more | E0.2 |
| A run plan with a measured projection | no run may pass 7 days without a re-plan (standing rule) | E0.P |
| The Dragon racial class, the Gold Dragon race and its age kit | `pf_goldielocks` cannot import with 0 rows without them (`decisions.md §4`, D-2) | E5.4, then E4.13l1 |
| Save keys on the drone's picks | the drone file cannot import onto its mechanic until the picks can be saved | E6.4a, then E4.13l2 |
| Three cards for the 489 rows no open card owned (E4.13o, E4.13p, E4.13q) | their STC-45 owner cards are closed; a row with no open owner cannot reach 0 (`decisions.md §4`, D-8) | E4.13o – E4.13q |
| A test that gives 2 ranks in Profession (Dancer) at creation | ten battleflower archetypes cannot be taken at creation today | E6.5 |
| Shared-file rebases with STC-46 | both packages write the `main.rs` handler list, the test inventory and the UI smoke spec (`scope-draft.md §6`) | `decisions.md §8`; C0 |
| The closure cards of the chassis: scan, notes, architecture docs, graphify, PR | nothing else opens the PR; the sweep is a standing rule | E7.1 – E7.5 |

## §3 Candidate (named by STC-45, built here only if a measurement says so)

| Item | Condition that makes it a card | Checker |
|---|---|---|
| Haste, two-weapon fighting and natural attacks in the printed iterative attack lines (STC-45 deferral P-6) | the widened comparison (card E0.4) or a card E4.13 pass shows a difference on a committed character. Today the table names none: `awk 'tolower($0)~/haste\|natural attack/{n++}END{print n+0}' $S/artifacts/epic_1/difference-table.tsv` prints 0 | E0.4; E4.13 (its receipt names the result). If found, it is a card under E4.13, never a row in §4 |
| Monster and kit classes past the first three that the pinned data holds | E0.1's count is above 0 | E0.1 commits the count; E7.1 files it in `../stc-48-intake.md` (§4 row F-3) |
| Rule differences found after E1.7 (Q-5 of `decisions.md §7`) | none now: the operator ruled all four on 2026-12-06, each as the lead default (`decisions.md §7.5` – `§7.8`); Q-5c makes 2 `ruled` rows (`§2.11`), not a card | `progress.md ## Operator replies`; E4.13h, E4.13k, E4.13d, E4.13j apply the rulings |

## §4 Planned capability deferrals going out

| ID | Capability | Why it is not in the DoD | Condition | Checker | Accepted cost |
|---|---|---|---|---|---|
| F-1 | The 121 first-party PF1e books we lack, of 158 book rows | operator, 2026-12-06: "Import now, books to 48" (`decisions.md §1.3`). Earlier ruling it rests on: *"anything missing is a huge bug"* | the operator opens STC-48: `test -d docs/stc/stc-48-*/ && echo opened` prints `opened` | E7.1 (once): runs the command and the census count `awk -F'\t' 'NR>1 && $1=="paizo"{p++; if($4=="none")u++} END{print p,u}' $S/artifacts/epic_0/book-census.tsv` (→ `158 121`), and carries the 121 as an open item in its receipt; the operator at the next scoping session | those books stay missing. An item from a book we lack imports as the player's own item with its numbers (E4.9) and is listed under "Import Errors" |
| F-2 | Removing the `release_notes_path` label and the other legacy wire values (`STC-CODEX-SD-16`, `codex-tranche-2-5`, the labels `tranche-2.5` and `sd-16-e8`) | operator, 2026-12-06: *"My testers are not upgraded yet. I don't want to break the upgrade thing yet."* (`decisions.md §1.5`) | the testers are on 0.45 or newer, **stated by the operator** in the STC-48 `progress.md`. Not met on 2026-12-06 | STC-48's first card, before any card of items 1 and 3 runs. E7.1 checks the six legacy values are still listed: `git grep -n -i 'STC-CODEX-SD-16' -- scripts \| awk 'END{print NR}'` ≥ 1 | the old label and values stay in the update files and the guard's list. Installed apps of 0.43 and older keep working |
| F-3 | Monster classes, kit classes and racial-hit-dice races past the first three | operator, 2026-12-06: "Keep the first 3 in 47". The rest go to a later package, sized by the count | E0.1's count is committed and the operator opens the package | E7.1 files the item in `../stc-48-intake.md` with the count and its command; the operator at the next scoping session | those classes are not playable |
| F-4 | The Pathfinder folder move (data under `data/pathfinder-1e/`) | STC-46 deferral L-2: after L-1, or when STC-47 closes, whichever is later (`../stc-46-rule-packs/forward-scope-register.md §3`) | STC-47 has closed: E7.5's `develop` publish is green on all three OSes and the G-12 and G-13 gates pass after the last tree is removed | the lead, at its final step (`workflow-instruction.md §11` step 9), after that run passes: it writes the date of that run in this row and tells the operator once. E7.1 does not record it, because E7.2 – E7.5, the merge and the publish watch run after E7.1 and can still raise a blocker. STC-46's own checker owns the move after that | Pathfinder data stays directly under `data/` |
| F-5 | The choice gaps of Pack B's game (the four cards STC-45 E6.6 – E6.9 held; STC-45 deferral P-7) | operator, 2026-12-04: the Pack B work moves to its own repo (`../stc-47-intake.md` item 7). Not this repo's work | the receiving session confirms it read the four cards, and the operator or E7.1 writes the line `Pack B receipt confirmed <date>` under `../stc-47-intake.md` item 7: `grep -c 'Pack B receipt confirmed' docs/stc/stc-47-intake.md` prints 1. It prints 0 today; the confirmation is **not** in hand | E7.1 asks the operator and, if confirmed, writes that line. The item stays open here until the receipt is confirmed | a saved role sub-choice is not shown or printed; cyberware cannot be removed; a built deck and housing are not saved |
| F-6 | Pathfinder 1e books of other publishers | operator, 2026-12-06: *"The non […] books need their own repo and will use the packaging system."* They become add-on packs in a private repo on the STC-46 pack system | not this repo's work. If the operator moves any of it back, it is a new scope ruling | the operator. E7.1 lists it as "not ours" | those books are not in this app |

Rows F-1 to F-3 each name a package that does not exist yet. That is why each condition is a state the operator
creates and each checker is a named card or a named session.

## §5 Excluded from this scope

| Item | Where it went |
|---|---|
| Retraining and replace-a-pick (STC-45 P-5) | ruled out by STC-45 (`$S/decisions.md §2`), not postponed. A player removes and adds by hand. It stays STC-45's and is not reopened here |
| Tree views and the Stacks and Cost columns on the Abilities tab; layout polish of the SD-43 screens (STC-45 P-1, P-2) | wait on the operator's hands-on round, as written there (`$S/forward-scope-register.md §4`). Not an STC-47 deferral |
| Rule packs, the pack-defined build screens, the pack listing | STC-46 (`../stc-46-rule-packs/forward-scope-register.md`) |
| Pack A's content | its own private repo |
| Starfinder content outside the 27 census rows | not in this package. A new gap the census finds is a blocker or a card (row 8), never a row here |
| Rewriting git history | operator: *"I'm not going to sweat history."* |

## §6 What STC-48 receives

STC-48's intake holds three items today: `awk '/^[0-9]+\. /{n++}END{print n}' docs/stc/stc-48-intake.md` prints 3.

| STC-48 item | What | Package action in STC-47 |
|---|---|---|
| 1 | Retire the `release_notes_path` label | C1 retargets every "retire in 0.47" string to 0.48 (DoD row 9). No removal here (F-2) |
| 2 | The 121 missing first-party PF1e books | E7.1 carries the count as an open item (F-1) |
| 3 | The other legacy wire values | the same as item 1 (F-2) |
| 4 (new) | Monster, kit and racial-hit-dice classes past the first three | E7.1 files it, with E0.1's count and command (F-3) |
| 5 (new) | Anything E7.1's scan finds that is not a card of this package and not a blocker | E7.1 files each as an item with its evidence. It never moves a blocker here (`../../governance/blocker-closure-doctrine.md`) |

STC-48 checks the testers' version before it runs items 1 and 3 (F-2).

## §7 No deferrals for STC-47 blockers

A card that cannot close is `blocked-escalated` in `kanban.md`, with an `## Open blockers` entry in `progress.md`.
That entry pauses the work. The package does not close over it, and E7.1 does not file it here.

**Exception, operator ruling 2026-12-12 (`decisions.md` §7.13):** the difference rows that batch 4 leaves move to
STC-48 as cards. The list is added below when batch 4 ends. A red test or a high review finding does not move.
