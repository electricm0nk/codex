---
canonical: true
owner: operator
bundle_id: STC-45
slug: abilities-feedback
canonical_branch: tranche-45
target_version: 0.45.0
artifact_type: forward-scope-register
date: 2026-12-03
status: planning
---

# STC-45 Forward Scope Register

This file is the planning entry point. It sorts the work that came **into** STC-45, and it holds the **planned
capability deferrals** that go **out**: scope that is not in the Definition of Done (`scope-draft.md §4`), each
with a condition, a checker and an accepted cost (`../../governance/deferral-revisit-doctrine.md`).

**What can never be here:** a card of `kanban.md` or any part of a Definition of Done row that the run did not
finish. That is a blocker (`../../governance/blocker-closure-doctrine.md`). No cycle adds a row; only the operator
moves scope into this file.

## 1. What came in from SD-43's register

| SD-43 row | Ruling, 2026-12-03 | Where |
|---|---|---|
| DEF-1 Retraining | Not built. The app polices counts; the Custom tab adds | `decisions.md §2`, `§3`; E2.5 – E2.8 |
| DEF-2 Replace-a-pick | Not built. A manual step for the player | `decisions.md §2` |
| DEF-3 Abilities tab for Starfinder and Cyberpunk RED | In: Starfinder tab; Cyberpunk RED investigation, each gap a card | `decisions.md §4`; E6 |
| DEF-4 Tab extras | Repeatable picks in (E2.9, E2.10). Tree views and the Stacks and Cost columns parked: §4 row P-1 | `decisions.md §5` |
| DEF-5 Layout polish | Parked until the operator's hands-on round: §4 row P-2 | — |
| DEF-6 Drop and Discard of a container | In | `decisions.md §6`; E3.1 |
| DEF-7 Re-merge an emptied container | In | `decisions.md §6`; E3.2 |
| SD-43 E3.33, E3.34 (the 48 unreachable sites) | In | `decisions.md §1`; E2.1 – E2.4 |

## 2. What came in from STC-44

| Item | Where |
|---|---|
| The five changes of the STC-44 retrospective §6 and the two of §8 | E0.1 – E0.3; `workflow-instruction.md §12.2` |
| The six stale baseline values | E0.4 |
| The legacy wire values that 0.47 retires (STC-44 D-16, D-20; first ruled as 0.46, moved by `decisions.md §11d`) | not here: `../stc-47-intake.md` items 3 and 4 |

## 3. What came in new on 2026-12-03

Intake items 4 (the editor), 5 (the import), 6 (agreement with PCGen, weapons), 7 (fields, items, books). All in
the Definition of Done.

## 4. Planned capability deferrals going out

| ID | Capability | Why it is not in the DoD | Condition | Checker | Accepted cost |
|---|---|---|---|---|---|
| P-1 | Tree views (Name, Type, Source, Prerequisite) and the Stacks and Cost columns on the Abilities tab | operator, 2026-12-03: *"the tree views and columns i think are deferred until i go through the ui - i might add those back in later slong with def-5"* | the operator names it after the hands-on round: `ls docs/stc/stc-4[6-9]-*/scope-draft.md 2>/dev/null \| xargs -r grep -li 'tree view' \| awk 'END{print NR}'` ≥ 1 | E7.1 (once); the next scoping session | each sub-tab is a flat list with search |
| P-2 | Layout polish of the SD-43 screens | the same ruling; the operator has not yet used the screens | the operator's hands-on list exists | the operator, on the alpha after E7.5 | the screens keep today's layout |
| P-3 | Every other Paizo Pathfinder 1e book | operator, "1": the split of `decisions.md §11` | STC-47 is scoped: `test -f docs/stc/stc-47-intake.md && grep -c 'Paizo' docs/stc/stc-47-intake.md` ≥ 1 (true today) | STC-47's scoping session, with E0.5's census as its size | an item from a book we lack imports as the player's own item with its numbers (E4.9) and is listed under "Import Errors" |
| P-4 | Pathfinder 1e books of other publishers | operator: *"put the extra publishers in stc-46"*; now STC-47 (`decisions.md §11d`) | the same | the same; a licence check per publisher | the same |
| P-5 | Retraining and replace-a-pick as actions | `decisions.md §2`: ruled out, not postponed | the operator asks | the next scoping session | the player removes and adds by hand |
| P-6 | Haste, two-weapon fighting and natural attacks in the iterative attack lines, **unless** E1.7's difference table names them (then they are cards, not rows here) | D-16; print the rule, do not simulate | a committed test character shows the difference | E1.7 | the printed full attack shows the base attack steps only |
| P-7 | The Cyberpunk RED choice gaps: the census, role sub-choices loaded, printed and asked for, cyberware removal, the deck and housing saved (cards E6.6 – E6.9 of this package, as written in `epic-breakdown.md`) | operator, 2026-12-04: *E6 - let's defer cyberpunk red.  keep on with starfinder.* | the Cyberpunk RED repo's session has the four cards (sent 2026-12-04; `grep -c 'Moved again' docs/stc/stc-47-intake.md` = 1) | that repo's lead; not STC-47 (operator, 2026-12-04: *"the cyberpunk work is moving to a new repo"*) | a saved role sub-choice is not shown or printed; cyberware cannot be removed; a built deck and housing are not saved |
| P-8 | Monster classes for player characters: class levels from a monster race or a creature kit. First three: Guardian Naga, Spirit Naga, Sorcerer/Cleric (Arcane) (left by E2.13) | operator, 2026-12-05: *"3.  Move to stc-47.  We do want characters to play monster classes but it isn't a priority"* | STC-47 is scoped: `grep -c 'play monster classes' docs/stc/stc-47-intake.md` ≥ 1 (true today) | STC-47's scoping session | no player can pick the three classes; the hub test names them as waiting; the engine rule for their spells known is not reached from the hub |
| P-9 | The import: Epic 4 of this package, 28 cards as written in `epic-breakdown.md` (the import always arrives and lists what it left out; fields, names and items; two books; Drizzt; the difference table of 10,735 rows at E3.16), with 26 scout plans in `artifacts/epic_4/scout/` | operator, 2026-12-05: *"Move all of e4.  And find a good place to stop starfinder,moving the remainding work to stc-47.   I want to wrap 45 and then start 46 and 47 in parallel"* | STC-47 is scoped: `grep -c 'The PCGen import' docs/stc/stc-47-intake.md` ≥ 1 (true today) |  |  |
| P-10 | The rest of Starfinder: 17 open census rows of E6.4 and card E6.5 (skill ranks, 10 rows) | the same ruling | STC-47 is scoped: `grep -c 'The rest of the Starfinder picks' docs/stc/stc-47-intake.md` ≥ 1 (true today) |  |  |
| P-11 | The graph refresh: the graphify graph indexes `dbf1b52b66`, not this release (`python3 -c "import json;print(json.load(open('graphify-out/graph.json'))['built_at_commit'])"` in the lead checkout) | `decisions.md` D-32 (lead default, 2026-12-06) | after the merge to `develop`: the graphify skill's `--update` in the lead checkout, never `--force` **OPERATOR, 2026-12-06: "I think we can defer graphify updates until after stc47 or 48". The default stands; the refresh waits until after STC-47 or STC-48.** |

## 5. Considered and not deferred

- **A book a committed test character needs** is in the DoD (row 11), whatever its line. Row 11 moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`); it is P-9.
- **A difference the comparison finds** is in the DoD (row 7). It is a card under E4.13, never a row here. Row 7 and E4.13 moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`); they are P-9.
- **A Starfinder gap the census finds** is in the DoD (row 14), other than the 27 rows of P-10 (amended 2026-12-05, `decisions.md §15`). A Cyberpunk RED gap is P-7 since 2026-12-04.
- **A value PCGen cannot export** is named in E1.1's receipt and compared by another route in E1.2 (the PDF read
  by the lead, with the page quoted). It is not dropped.

## 6. No deferrals for STC-45 blockers

A card that cannot close is `blocked-escalated` in `kanban.md` with an `## Open blockers` entry in `progress.md`,
which pauses the work. The package does not close over it.
