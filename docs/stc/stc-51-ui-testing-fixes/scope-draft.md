---
title: STC-51 — scope draft
artifact_type: scope-draft
bundle_id: STC-51
date: 2026-12-27
---

# STC-51 — scope draft

## Intent

Operator, 2026-12-27: *"The focus will be assorted improvements and bug fixes as found through ui testing."*

The single source of scope is `docs/stc/stc-51-intake.md`: 16 items
(`awk -F'|' '/^\| [0-9]+ \|/' docs/stc/stc-51-intake.md | awk 'END{print NR}'`), 2 rulings and the answers of
2026-12-27. The card set is `artifacts/cycle_0/card-plan.json`; its readable form is `artifacts/cycle_0/card-plan.md`.
The cards are listed in `epic-breakdown.md`. Earlier work pushed here is in `forward-scope-register.md`.

Three things the operator met in testing drive the package:

- An imported character does not match PCGen (Armor Class, hit points, saves, skill points left, attack lines), and
  stock PCGen lines land as custom feats.
- A rule-pack character is apart from every other character on Load Character.
- A tab switch on a loaded character can take *"upwards of 10 seconds"* (operator, item 11).

## Epics

Each epic is a set of cards from the card plan. The count per epic comes from
`python3 -c "import json;d=json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'));[print(e['id'],len(e['cards'])) for e in d['epics']]"`.

| Epic | What | Cards | Intake parts |
|---|---|---|---|
| E0 | Measured truth: the totals check reads every operator sample; the tab-switch measure | 4 | ruling 2, items 2, 4, 5, 8, 9, 10, 11 |
| E1 | The import: mapping and totals | 4 | items 2, 3, 4, 9 |
| E2 | The attack lines and the estoc | 3 | items 7, 8, 10 |
| E3 | The Load list: a rule-pack character is one row like every other | 3 | item 1, ruling 1 |
| E4 | Languages on the screen | 1 | items 5, 6 |
| E5 | The print | 4 | items 7, 8, 12 to 16 |
| E6 | Waiting cards a user sees | 3 | CODEX-424, CODEX-143, CODEX-135 |
| E7 | Speed after a character is loaded | 7 | item 11, CODEX-150, CODEX-411, CODEX-412 |
| E8 | Closure | 3 | answers 4 and 6 |

29 work cards and 3 closure cards, 32 in all
(`python3 -c "import json;print(json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'))['card_count'])"`).

## Definition of Done

1. Every card of `epic-breakdown.md` is `Done` on the board `Codex STC-51`, with its receipt in `artifacts/`.
2. **Totals.** The totals check reads every operator sample and fails on a difference that its open-work list does
   not hold. After the E1 and E2 cards and the found cards E0.3 files for open rows no card names, each
   sample's open-work list holds no row marked `fixable`. A row that stands
   is `ruled` with a section sign, or `codex-rule` naming a Codex rule in `decisions.md` (D-5). The committed
   difference count stays 0 (`cat tests/fixtures/pcg_characters/difference-count.txt`).
3. **The named values** are PCGen's, from the intake notes of items 2, 4, 8 and 9 (for example
   `grep -a -n -E '^(HP|STAT\.2\.)' $HOME/workspace/outbox/codex/samples/parity/<sample>.txt`). The E0.3 receipt
   and the E1 receipts check them on the import:
   - the first sample (Skald 8 / Shifter 1): Armor Class 26; skill points left 0;
   - the second sample (Swashbuckler 10 / Gunslinger 1): 126 hit points, Fortitude +9, Constitution 18; skill points
     left 0; the named sword's attack line +20/+15/+10.
4. **Item 10.** Exotic Weapon Proficiency forces a weapon pick from a list that holds Estoc. With Estoc picked the
   estoc is a one-handed weapon that takes finesse. With that pick, Slashing Grace may pick the estoc and puts
   Dexterity on its damage (D-5). Each part shows on the attack line the player reads.
5. **Item 1.** On Load Character a rule-pack character is one row of the one list. Select, preview, Load, Delete,
   Clone, Export and Import work for it (ruling 1, level 1). `pack-differences.md` (new, made by E3.3) lists every
   place the code treats a pack apart from core.
6. **Screen and print.** Items 5 to 8 and 12 to 16 hold on the screen and on paper as `acceptance-and-verification.md`
   states them.
7. **Speed.** A tab switch on a loaded character settles in under 1 second (answer 3). The package's check holds the
   limit (E7.7). The operator's reading on the alpha is the acceptance of item 11 (answer 4).
8. **Waiting cards.** CODEX-424, CODEX-143, CODEX-135, CODEX-150, CODEX-411 and CODEX-412 are closed, or carry a
   comment naming what is left and the card that holds it.
9. **Closure.** One local screen-test run on the final code is green (E8.1). The architecture docs say what the code
   now does (E8.2). The `tranche-51 -> develop` pull request is merged with `scripts/merge_pr.sh` after its check is
   green. The build after the merge (`publish-tester-release.yml`) is green. Each intake item's card names the alpha
   version that holds its fix (E8.3).

A card ruled out of the package leaves the Epic and the board in the same step. A ruling that is not given pauses the
cards that wait for it, not the package (`risks-and-open-questions.md`).

## Non-goals

- Ruling 1 levels 2 and 3, and the engine split (`forward-scope-register.md` "Candidates").
- Changing PCGen, or rewriting the imported estoc (item 10 ruling: the import stays true to the file).
- The waiting cards that the fifth answer leaves out: converter, tools, test time.
- A graph refresh (answer 6).
- Re-exporting the committed characters (a long run; E0.2 compares a new key only where an export holds it).
- A release check before the pull request, or a local run of what the PR check runs (AGENTS.md rule 10).

## Dispatch model

- The lead session that built this package runs it (`decisions.md` D-11). It dispatches each card to an agent with a
  `Workflow` run and never edits shipping code itself (overlay §2).
- Every agent call sets its model. The tier per card is in `epic-breakdown.md`.
- Order: the parallel and serial map in `epic-breakdown.md`. A card starts when every card it waits for is `Done`. The
  cards that wait for nothing start at once: E0.1, E0.4, E2.2, E3.3, E4.1, E5.1, E6.1, E6.3.
- A file with more than one owner is written by one card at a time, in the order of the serial-files table.
- Test first in every code card. Tests run through the door `scripts/run_tests.sh`. Each card starts its test step
  with `python3 scripts/affected_tests.py --base tranche-51`.
- One branch: `tranche-51`. Each card lands on it; the lead lands one card at a time.
- The per-card procedure, the receipt form and the board steps are in `workflow-instruction.md` and `youtrack.md`.
