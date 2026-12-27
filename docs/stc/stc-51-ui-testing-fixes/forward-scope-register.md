---
title: STC-51 — forward-scope register
artifact_type: forward-scope-register
bundle_id: STC-51
date: 2026-12-27
---

# STC-51 — forward-scope register

What earlier packages pushed to STC-51, and what stays out. Sources: `docs/stc/stc-51-intake.md` (the scope),
`../stc-50-remaining-pf-books-in-lanes/forward-scope-register.md`, `../stc-50-remaining-pf-books-in-lanes/todo.md`,
the STC-50 retrospective `docs/retro/stc-50-remaining-pf-books-in-lanes-retrospective.md` §8, and the intake's section
"Cards already waiting for a next package". The YouTrack tags were read again at package build on 2026-12-27.

## Committed (in scope)

The predecessor named these as STC-51 work, or the operator ruled them in.

| What | Source | Cards |
|---|---|---|
| The STC-49 pack handling: a rule-pack character acts like every other character, depth level 1 | STC-50 register "Excluded" (*"The STC-49 pack handling (ruling 6): STC-51."*); STC-50 intake ruling 6; STC-51 intake ruling 1 | E3.1, E3.2, E3.3 |
| The list of every place the code treats a pack apart from core, made at package build | STC-51 intake ruling 1 | E3.3 |
| CODEX-150: a gear move takes 4 to 20 s; the move runs on the main thread | STC-50 register "Candidates"; STC-51 intake item 11 and answer 5 | E0.4, E7.2, E7.4, E7.6 |
| CODEX-411 (STC-50 todo T-42): build the held set once per compute | STC-50 `todo.md`; STC-51 intake item 11 | E7.5 |
| CODEX-412 (STC-50 todo T-43): fact-granted rules read for every character (the card gives a count; it is an estimate here until E7.5 derives it) | STC-50 `todo.md`; STC-51 intake item 11 | E7.5 |
| CODEX-424 (STC-50 todo T-54): screen labels show bare book codes | STC-50 `todo.md`; STC-51 answer 5 | E6.1 |
| CODEX-143: spiked gauntlet weight beside medium or heavy armour | intake waiting-cards list; answer 5 | E6.2 |
| CODEX-135: pack sheet form marks where the form has no field | STC-50 register "Candidates"; answer 5 | E6.3 |
| The intake items (16: `awk -F'\|' '/^\| [0-9]+ \|/' docs/stc/stc-51-intake.md \| awk 'END{print NR}'`) and the 2 intake rulings | `docs/stc/stc-51-intake.md` | all work cards (`epic-breakdown.md`) |

## Structurally implied (in scope)

The scope above cannot be met without these. No one named them as work.

- **A totals check that reads every operator sample.** Ruling 2 judges an import on totals. Today the check reads one
  sample and never fails on an operator difference (scout record `artifacts/cycle_0/scout/import-totals-check.md`
  findings 1 to 3 and 7). Cards E0.1 to E0.3.
- **A tab-switch measure.** The third answer of 2026-12-27 sets a limit of one second. No timing hook exists in the app or the screen tests
  (scout record `artifacts/cycle_0/scout/performance.md` finding 11). Cards E0.4 and E7.7.
- **The PCGen export holds the skill points left and the languages.** Items 4 and 5 are totals the player reads; the
  export template holds neither key (scout record `import-totals-check.md` finding 6). Card E0.2.
- **A weapon pick list per feat.** Item 10 needs Estoc in the Exotic Weapon Proficiency list. Today every weapon feat
  gets the rows of the core weapon table, without Estoc
  (`python3 -c "import json;d=json.load(open('data/rules_tables/crb/weapon_tables/WEAPON_TABLE.json'));print(len(d['rows']), any(r['key']=='Estoc' for r in d['rows']))"` prints `106 False`) (scout record `artifacts/cycle_0/scout/attack-lines.md`
  finding 10). Card E2.3.
- **The version for tranche 51.** Overlay §12: the tranche digit is the middle number. See `decisions.md` D-9. The card
  plan names no card for it; that is open question Q-8 in `risks-and-open-questions.md`.

## Candidates: not in scope, for a later package

The operator decides. None of these is a card in STC-51.

| What | Why it is out | Source |
|---|---|---|
| Ruling 1, level 2: one save store and one set of commands for core and rule-pack characters | *"level 1 for now"* (ruling 1) | intake ruling 1; `card-plan.json` `later_package` |
| Ruling 1, level 3: one build screen, one sheet view and one print path | same | same |
| Ruling 1, the engine split: rule-pack characters are computed by another engine | none of the three offered levels covers it | scout record `artifacts/cycle_0/scout/pack-list-and-waiting-cards.md` place 12 |
| Campaigns hold only core characters (likely, not proven) | level 2 or 3 | same, place 13 |
| A portrait for a rule-pack character | level 1 skips it | `card-plan.json` `later_package` |
| The rest of the sync commands off the main thread | E7.4 moves only the commands a sheet tab or a sheet write calls | same |
| Re-export of the committed characters with the new export keys | a long run (AGENTS.md rule 10); E0.2 compares a key only where an export holds it | same |
| A record for the gnome knowledge choice | neither Codex's data nor the pinned PCGen data holds it | same |
| Whether the two other built-in rule systems count as packs under ruling 1 | not asked by the operator | same |
| CODEX-193: frozen-book class features that are `.MOD` rescues (the card's title gives a count; not re-derived) | answer 5: *the other waiting cards (converter, tools, test time) stay out* | tag `next-package-intake` |
| CODEX-101: monster, kit and racial-hit-dice classes past the first three | answer 5 | tag `next-package-intake` |
| CODEX-178: the Python script tests run in no gate | answer 5 | tags `STC-49-intake`, `todd-review` |
| The other open STC-50 todo cards (converter, tools, test time, the door that leases: CODEX-345) | answer 5 | `project: CODEX tag: STC-50-todo #Unresolved` |
| STC-50 retrospective §8: the join recipe steps, one pull request per package, the run-script step that sets a card Done at merge, splitting the root slow tier | they change book joins and tools, not screens | `docs/retro/stc-50-remaining-pf-books-in-lanes-retrospective.md` §8 |

Answer 5 quoted in full: *"Waiting cards that join STC-51: those a user sees. CODEX-424 (labels show bare codes),
CODEX-143 (gauntlet weight), CODEX-135 (pack sheet marks). CODEX-150, CODEX-411 and CODEX-412 are in through item 11.
The other waiting cards (converter, tools, test time) stay out."* (the lead's pick; the operator: "yes to all",
2026-12-27).

The one STC-50 retrospective habit that applies here is kept as a rule, not a card: agents log events as they happen
(`workflow-instruction.md`, written by the next author).

## Excluded

The operator passed on these on purpose.

- Ruling 1 levels 2 and 3 in STC-51 (operator, 2026-12-27: *"level 1 for now"*).
- Changing PCGen. Item 10: the fault is in how PCGen 6.08 handles the estoc; PCGen is not ours to change.
- Rewriting the imported estoc. Item 10 ruling: *"I will swap it by hand."* The import stays true to the file.
- A graph refresh at the end of the package (answer 6).
- Fixing only what the operator sees (ruling 1, option 1) and moving pack work to a later package (option 3).
