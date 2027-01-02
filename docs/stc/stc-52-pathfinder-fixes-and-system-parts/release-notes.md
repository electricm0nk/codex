---
bundle_id: STC-52
slug: pathfinder-fixes-and-system-parts
status: written at closure E7.2 (CODEX-551); three cards are open (Known Issues); the pull request check and the build after the merge are the test evidence
---

# STC-52 Release Notes

Version 0.52.<build> (`decisions.md` D-38).

## Summary

STC-52 fixes what the operator found in his own Pathfinder first edition test (the problems P1 to P5), two cards and
two intake rows that waited, and adds tools and plans so that sessions can work on parts of the repo alone. The state
of each card is in `progress.md`, "Status matrix". Three cards are not done; "Known Issues" names them. The
screen-test rows for the changed screens ran on the built app: `artifacts/epic_7/E7.1_cycle_receipt.md`.

## What changed for a player

```json player-changes
[
  {"system": "pathfinder-1e", "since": "0.52", "text": "The new-character form no longer shows a list of creatures held back by rule as \"Races not offered\"."},
  {"system": "pathfinder-1e", "since": "0.52", "text": "Create Character now opens the new character's sheet."},
  {"system": "pathfinder-1e", "since": "0.52", "text": "When you pick a class that prepares from its whole class list, such as a druid or a cleric, the new-character form says so instead of asking you to choose spells."},
  {"system": "pathfinder-1e", "since": "0.52", "text": "The Spells tab of such a class lists every spell it can cast, in one folding section per spell level, with each spell's description, or a line that says the app has none."},
  {"system": "pathfinder-1e", "since": "0.52", "text": "The printed sheet puts each spell on its own line with its tick boxes; a class that prepares from its whole list gets every spell it can cast."},
  {"system": "pathfinder-1e", "since": "0.52", "text": "Some feats and class features that no character could meet can now be met, and some limits that never applied now do: Extra Stamina can be taken at most three times."},
  {"system": "pathfinder-1e", "since": "0.52", "text": "A sleuth's luck points now show on the sheet and the print, and count in the combined pool with grit and panache."},
  {"system": "pathfinder-1e", "since": "0.52", "text": "Skill Focus, Spell Focus, Greater Spell Focus, Master Craftsman and Expanded Knowledge can be taken when you create a character, and always ask for their skill, school or power."},
  {"system": "pathfinder-1e", "since": "0.52", "text": "Weapon Specialization, Greater Weapon Focus and Greater Weapon Specialization offer exactly the weapons of the feat they follow, such as the estoc."},
  {"system": "pathfinder-1e", "since": "0.52", "text": "A gnome imported from PCGen with the Academician trait now gets its +2 on the chosen Knowledge skill, on the sheet and the print."}
]
```

## User-Visible Changes

- **Spells of a whole-list caster.** The Spells tab lists the class list at each spell level that has spells per day,
  with Level and School filters. The list is worked out for the view and is not saved in the character. Some druid
  spells read "Unnamed <school> spell" (`artifacts/epic_2/E2.3_cycle_receipt.md`).
- **Print.** A heading per spell level holds the save DC, the spells per day and the number known. Under it each spell
  has its own line with one box per spell per day of that level (one at level 0). A held spell that is not on the class
  list of a whole-list caster has no box and says so. A caster with spells known also keeps the boxes of the level.
- **Prerequisites that count.** Feats and class features that asked for N of fewer than N things are fixed
  (`artifacts/epic_3/E3.1_cycle_receipt.md`). A feat is also met by another printing of the same feat.
- **Feats that name a target** are refused without one, when the character is made, on the sheet and at level-up. A saved
  character that holds one without a target still loads and saves.

## Defects Fixed

- The five problems of the operator's test, P1 to P5 (`docs/stc/stc-52-intake.md`).
- CODEX-517: the walk over the converted data printed 51 gates before and prints 0 now, in both the Pathfinder and
  the Starfinder tree
  (`python3 docs/stc/stc-52-pathfinder-fixes-and-system-parts/artifacts/cycle_0/scout-tools/walk.py data/sheet_rules`).
- CODEX-516, and the intake's rows 5.10 (chooser feats) and 5.8 (the gnome's skill; only for an imported gnome).
- Tools: a launched app belongs to one agent and the launch limit does not count the build (CODEX-521); the ruled-rows
  tool and its ledgers agree (CODEX-525).

## Operational Notes

- **Tools for sessions.** `scripts/owner-map.toml` gives every tracked file a part. The pull request check now refuses
  a pull request whose body has no `Write-scope:` line, or that changes a file outside the parts the line names.
  `docs/architecture/parts.md` is the page a fresh session starts from; one fresh cloud session did so.
- **The pull request check** also runs every Python script test and the Starfinder tree's freshness check. The proof
  that a failing script test turns it red is not done yet (Known Issues, E4.3).
- **Release notes** now need the section "What changed for a player"; the validator checks it.
- **Plans, nothing built:** the count and the decision page for one rule-data language
  (`artifacts/epic_6/one-language.md`; the pick is the operator's), the pack design (`artifacts/epic_6/pack-design.md`)
  and the split plan (`artifacts/epic_5/split-plan.md`).
- **Questions worked on a pick** (`decisions.md`, "Open for the operator"), each open for the operator: O-1 all spell
  text open, in folding sections; O-2 the print lists every spell at castable levels; O-3 as many boxes as spells per
  day; O-4 the level's boxes go for a caster who prepares; O-5 the feat that adds spells to a class list is not built;
  O-6 Extra Stamina follows its text, the sleuth feats stay as PCGen has them; O-7 the gnome's +2 follows the book;
  O-8 code parts use their own pull request, data parts go through the join; O-9 GitHub should refuse a red merge
  (a setting the operator makes); O-10 one owner for shared code; O-11 the operator picks the language; O-12 only the
  STC-51 notes got the player part; O-13 the skill files change after the operator has read the diff; O-15 a tool card
  that has not started moves with the planning. O-14 (graph refresh): no, by default.

## Verification Evidence

The pull request check is the gate (`AGENTS.md` rule 10). No release check and no local full suite ran at closure. The
one long local run is E7.1's screen-test run: 56 of 56 rows green on the built app (the command and the result file are
in `artifacts/epic_7/E7.1_cycle_receipt.md`). Each card's receipt under `artifacts/` holds its own test runs.

## Known Issues

Three cards are open:

- **E3.5 (CODEX-537), partial, waits for the operator's answer.** The +2 of the Academician trait works for an imported
  gnome only; a gnome made in the app cannot name the skill. Three rows of the operator's ruled list are needed, so the
  parity check that runs on this host only is red on one row until then.
- **E6.5 (CODEX-549), blocked on question O-13.** The change to three skill and template files outside the repo is
  prepared (`artifacts/epic_6/skills.diff`) and not applied.
- **E4.3 (CODEX-540), partial by plan.** Its last proof, a scratch commit with a failing script test that turns the
  pull request check red, is made on this package's pull request.

Found and not fixed here, each with its command on its card:

- A feat that adds spells to a class list (the druid sample has one) is not applied.
- Four druid spells have no readable name in the spell list, and 12 druid spells of levels 0 to 6 have no description
  in the app (for two of them, Ice Spears and Planar Inquiry, a second book holds a text). CODEX-562;
  `artifacts/epic_2/E2.3_cycle_receipt.md`.
- A debug build aborts when a Human druid's first level is added at creation; by reading, a release build is not
  affected (CODEX-571).
- After a level-up, a feat, a spell add or a skill save the sheet forgets traits and alternate racial traits until the
  character is opened again (CODEX-568).
- Seven feats are still refused to everybody: their prerequisite names a record with another label (CODEX-566).
- A count that depends on a condition loses the condition; Wings of Heaven reads 0 uses (CODEX-569).
- Nine psionic player races are not offered when a character is made (CODEX-553).
- A feat taken twice shows as two blocks that each list both picks (CODEX-572); a long file path runs out of the
  sheet's alert (CODEX-559).
- In a rule pack, a build step's effects change no number (CODEX-555) and a field no schema names is not printed
  (CODEX-556).

## Update Eligibility

Apps on 0.45 or newer read the new update files. This package changes no update file, channel file or update code
(`git diff --name-only origin/develop...HEAD | grep -iE 'updat|channel|release-manifest'`, its output in
`artifacts/epic_7/E7.2_cycle_receipt.md`). The update is for testers on the alpha channel; the channel manifest is
`docs/stc/stc-16/tranche-2.5/manifest.yaml`.
