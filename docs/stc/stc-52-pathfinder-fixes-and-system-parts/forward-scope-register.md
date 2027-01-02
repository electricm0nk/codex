---
title: STC-52 — forward-scope register
artifact_type: forward-scope-register
bundle_id: STC-52
date: 2027-01-01
---

# STC-52 — forward-scope register

What earlier packages and the intake pushed to STC-52, what the scope needs without anyone naming it, what goes on to
STC-53, and what stays out. Sources: `docs/stc/stc-52-intake.md` (rulings, items 1 to 8, rows 5.1 to 5.15, problems
P1 to P5, the cards table and its two refreshes); `../stc-51-ui-testing-fixes/forward-scope-register.md` and the
key `later_package` of `../stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json`; the STC-50 retrospective
`docs/retro/stc-50-remaining-pf-books-in-lanes-retrospective.md`, section 8; the seven scout records
`artifacts/cycle_0/scout-*.md`. The YouTrack tags were read again at package build on 2027-01-01 (`decisions.md`
D-4).

The machine-readable form of the two lower lists is `artifacts/cycle_0/card-plan.json`, keys `later_package` and
`items_without_card`.

## Committed (in scope)

The operator ruled these in, or moved them here.

| What | Source | Cards |
|---|---|---|
| P1: error lines about a withheld monster race under the Create button | intake, problems table; ruling 11 | E1.1 |
| P2: Create Character opens the main character editor screen | same | E1.2 |
| P3: the Spells button of a new druid lists nothing to choose | same; ruling 13 | E2.1, E2.2 |
| P4: the print has boxes per spell level, not per spell | same; ruling 13 | E2.1, E2.4 |
| P5: the Spells view lists every known spell with its description | same; ruling 13 | E2.1, E2.3 |
| CODEX-517: converted gates that ask for at least N of fewer than N terms | intake cards table (operator ruling of 2026-12-30) | E3.1 |
| CODEX-516: the sleuth's luck pool has no points figure and no share in the combined pool | same | E3.2 |
| Row 5.10: the save guard for skill and school chooser feats; a wider feat pick list | intake item 5; STC-51 `decisions.md` D-19 | E3.3, E3.4 |
| Row 5.8: a record for the gnome knowledge choice | intake item 5 | E3.5 |
| CODEX-521: two screen-test agent names can get the same display | intake cards table | E4.1 |
| The launch limit of a cold desktop build | intake, second refresh (a candidate there); the operator's frame for the package build | E4.1 |
| CODEX-525: the ruled-rows tool can put back parity rows that were removed by hand | intake cards table | E4.2 |
| CODEX-178 (row 5.13): the Python script tests run in no gate | intake item 5 | E4.3 |
| Row 5.15: STC-50 retrospective section 8 | intake item 5 | E4.3, E5.3, E6.5, E7.3 (`decisions.md` D-26) |
| Ruling 1: the owner map, and a check that stops a session that writes outside its part | intake ruling 1 | E5.1, E5.2 |
| Rulings 1 and 4: the plan, and a part that builds alone in a cloud session | intake rulings 1 and 4 | E5.3, E5.4 |
| Ruling 7: count first, then pick the one rule-data language | intake ruling 7 | E6.1, E6.2 |
| Ruling 6 (rows 5.1 to 5.4): the plan for pack sameness levels 2 and 3 and the engine split | intake ruling 6 | E6.3 |
| Row 5.9: do the two other built-in rule systems count as packs | intake item 5 | E6.3 |
| Ruling 10 (item 8): the run record with a strict player part | intake ruling 10 | E6.4, E6.5, E7.2 |

## Structurally implied (in scope)

The scope above cannot be met without these. No one named them as work.

- **A fact that says "this class knows its whole list".** P3, P4 and P5 all need the same answer. Today it is a list
  of class names written by hand in one screen file
  (`grep -n WHOLE_LIST_CASTERS apps/desktop/src/characterHub/spellDialogModel.ts`). Card E2.1.
- **The converter lane is one chain.** E2.1, E3.1 and E3.2 each write the whole tree `data/sheet_rules`
  (`decisions.md` D-13).
- **The Starfinder rule tree is written fresh.** By the scout's reading it is stale: it holds one gate of the shape
  the converter already fixed
  (`python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/walk.py data/starfinder-1e | head -1`
  prints 1 gate). No workflow runs its freshness check. Cards E3.1 and E4.3.
- **The screen-test rows that click Create.** P2 changes where the button leads, and the rows that go on with `Back`
  break. No workflow runs them. Card E7.1.
- **Two screen-test agents must not share an app before they run side by side.** E4.1 lands before two cards run
  screen rows at one time.
- **The map cannot spell one folder word.** The name guard holds the short folder word of the third built-in
  system. Card E5.1 (`decisions.md` D-27). The same holds for the run-record checker, card E6.4 (D-34).
- **The STC-51 release notes get the player part with the checker.** Otherwise the release-notes check is red while
  `docs/stc/current-release.json` names STC-51. Card E6.4.
- **A pull request into `develop` needs a `Write-scope:` line once the check is in.** This package's own pull
  request too. Cards E5.2 and E7.3.
- **The version for tranche 52.** Overlay section 12. Card E7.2 (`decisions.md` D-38).

## Candidates: not in scope, for STC-53

The operator decides. None of these is a card in STC-52. The list is the key `later_package` of the card plan
(`python3 -c "import json;[print('-',x['what']) for x in json.load(open('docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/card-plan.json'))['later_package']]"`).
A card that a checkpoint moves under ruling 12 is added to that key by the lead, in the same step.

| What | Why it is out of STC-52 | Source |
|---|---|---|
| Pack sameness level 2: one save store and one set of commands | ruling 6: built in STC-53; E6.3 designs it | intake row 5.1 |
| Pack sameness level 3: one build screen, one sheet view, one print path | ruling 6 | intake row 5.2 |
| The engine split: rule-pack characters are computed by another engine | ruling 6 | intake row 5.3 |
| Campaigns hold only core characters | ruling 6 | intake row 5.4 |
| A portrait for a rule-pack character | the intake's sort: pack screen work | intake row 5.5 |
| The rest of the sync commands off the main thread | the intake's sort: it joins only if the operator's test shows a slow action; P1 to P5 name none | intake row 5.6 |
| Re-export of the committed characters with the new export keys | a long run; no player sees it | intake row 5.7 |
| CODEX-193: frozen-book class features that are `.MOD` rescues | converter work | intake row 5.11 |
| CODEX-101: monster, kit and racial-hit-dice classes past the first three | new content | intake row 5.12 |
| The other open STC-50 todo cards, less CODEX-389 and CODEX-436 | `decisions.md` D-4: none is one of the operator's problems | intake row 5.14 |
| The lists every session edits, as split or generated files | it collides with every card that adds a test; first card of STC-53 | `decisions.md` D-29 |
| The test module of `character_hub.rs` in its own file; then the commands by topic | it collides with E1 and E3 on that file | `decisions.md` D-29 |
| One script that runs the join order of a book batch | needed only when new books join | intake row 5.15; `decisions.md` D-26 |
| The root slow tier as two jobs | the reason is mostly gone (`decisions.md` D-26) | intake row 5.15; CODEX-436 |
| Create opens the sheet for the two other built-in systems | the first goal is Pathfinder | `decisions.md` D-6 |
| A feat that adds spells to a class list | no such mechanism exists; question O-5 | scout record `scout-p3-p5-spells-app.md` |
| "Add Spell" goes to the first held class, so a Fighter / Sorcerer cannot add sorcerer spells | found by reading, not by the operator's test (ruling 11) | same |
| The create command takes selected spells with no count check | found by reading | same |
| Domain spells, spirit magic and archetype changes of a class list | no scout checked them | scout records, "Does not cover" |
| A book filter for the long spell list | no setting exists today | `decisions.md` D-7 |
| Weapon lists of four more weapon feats | one rule per feat | `decisions.md` D-18 |
| The default gnome trait's +2 on one Craft or Profession | same shape as row 5.8; not probed | scout record `scout-tools-521-525-cold-178.md` |
| CODEX-575: a gnome made in the app can name the Knowledge skill of Academician (the pick screen) | operator ruling of 2027-01-02, `decisions.md` D-50; the app saves racial trait keys only | E3.5 receipt, "Remainder" |
| The wider gates, and gates that count one term twice | counted, not read | `decisions.md` D-15 |
| The shell self-tests in the PR check (`git ls-files 'scripts/tests/test_*.sh'` lists them) | `decisions.md` D-25 | CODEX-178 |
| Data of the parked systems in the pinned PCGen fetch | needed only when a cloud session works on a parked system | scout record `scout-owner-map-and-scope-check.md`, section 7 |
| A tool that builds one change list from all release notes | ruling 10: it can follow later with no loss | intake ruling 10 |
| The build cards of the pack language changes | after the operator's pick (O-11) | E6.1, E6.2 |
| L-1: packs on packs (add-on packs) | the operator's goal: the existing core moves into the pack system; built after the design. E6.3 places L-1 to L-4 in order | `docs/stc/stc-46-rule-packs/forward-scope-register.md`, section 3 |
| L-2: Pathfinder first edition and Starfinder first edition as bundled open packs; the folder move of the existing data | the same; E5.3 sets the folder move against the owner map | same |
| L-3: the PCGen game modes as bundled packs | the same; after L-2 | same |
| L-4: the second pack on the pack path; the cleanup of game names in existing files | the same | same |
| CODEX-345: the door leases a test machine by itself | the broker's wrapper is the fast lane today | intake row 5.15; `decisions.md` D-26 |

The operator's goal in the intake names the move of the core itself: *"We also have a plan to move even the existing
core into the pack system"*. The rows L-1 to L-4 above are that move, in the order STC-46 gave them. E6.3's page
places them for STC-53 and says what Pathfinder as a pack needs (`decisions.md` D-33).

The intake's own list of what the operator wants from STC-53: the split into game systems as fast as possible;
Pathfinder first edition itself cut into parts that several sessions work on at the same time; a rhythm of a run of
6 days and 1 day for the operator to close it and start the next; several sessions on the first day.

## Excluded (the operator passed on these)

| What | The operator's word | Source |
|---|---|---|
| Wiring a new game system into the app | ruling 1: the operator picked option 1 of three; no system is wired | intake ruling 1 |
| The three books with a permission sentence, and the book that needs a private-deal book | *"keep them out"* | intake ruling 2 |
| The private repo and the private-deal books | *"no more private books right now"*; no date | intake ruling 3 |
| Signing the Windows installer; any paid service | *"stay unsigned"* | intake ruling 5 |
| Building pack sameness level 2 in STC-52 | the operator picked option 1: design now, build in STC-53 | intake ruling 6 |
| A picker for the day in the app | *"we don't need a for-the-day-picker, the checkboxes on the printed sheet will do that"* | intake ruling 13 |
| One running change list for the whole repo | the operator picked option 1: one file per package | intake ruling 10 |
| A search of the screens for more problems by an agent | ruling 11 | intake ruling 11 |
| CODEX-473 as a package item | "a retrospective item, not a package item" (the operator's brief for the intake) | intake cards table |
| CODEX-368: the public website | done before the intake; another session updates the site | intake item 7 |
| A graph refresh at closure | no, by default; the operator may change it | overlay section 16; `decisions.md` D-37 |
