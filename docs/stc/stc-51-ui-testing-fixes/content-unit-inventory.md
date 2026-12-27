---
title: STC-51 — content-unit inventory
artifact_type: content-unit-inventory
bundle_id: STC-51
date: 2026-12-27
---

# STC-51 — content-unit inventory

What this package counts, and its baseline at package build (2026-12-27, `tranche-51` as cut from `origin/develop`).
A baseline the package has not measured yet says "measured by card <id>"; it is not guessed here.

## 1. Counts

| Unit | Baseline | Command |
|---|---|---|
| Intake items | 16 | `awk -F'\|' '/^\| [0-9]+ \|/' docs/stc/stc-51-intake.md \| awk 'END{print NR}'` |
| Intake rulings | 2 (ruling 1, ruling 2) | `grep -n -E '^[12]\. \*\*' docs/stc/stc-51-intake.md` |
| Answers of 2026-12-27 | 4 (answers 3 to 6) | `grep -n -E '^[3-6]\. \*\*' docs/stc/stc-51-intake.md` |
| Cards | 32: 29 work, 3 closure | `python3 -c "import json;print(json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'))['card_count'])"` |
| Epics | 9 (E0 to E8) | `python3 -c "import json;print(len(json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'))['epics']))"` |
| Files with more than one owner | 22 | `python3 -c "import json;print(len(json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'))['serial_files']))"` |
| Open questions for the operator | 7 (Q-1 to Q-7) | `python3 -c "import json;print(len(json.load(open('docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/card-plan.json'))['rulings_needed']))"` |
| Operator samples | 2 `.pcg` files | `ls $HOME/workspace/outbox/codex/samples/*.pcg \| awk 'END{print NR}'` |
| Operator samples with a PCGen export | 1 (the second sample) | `ls $HOME/workspace/outbox/codex/samples/parity/*.txt \| awk 'END{print NR}'` |
| Committed import characters | 55 | `ls tests/fixtures/pcg_characters/*/*.pcg \| awk 'END{print NR}'` |
| Committed import difference count | 0 | `cat tests/fixtures/pcg_characters/difference-count.txt` |
| Accepted rows, committed characters (import side / desktop side) | 52 / 232, all `ruled` | `awk 'NR>1&&NF' scripts/oracle_harness/pcg_import_parity/explained.tsv \| awk 'END{print NR}'` and the same on `explained_desktop.tsv`; marks: `awk -F'\t' 'NR>1&&NF{n[$5]++} END{for(k in n) print n[k], k}' <file>` |
| Places where the code treats a rule pack apart | 13 places and 1 non-difference, by the scout; recounted by card E3.3 | `awk -F'\|' '/^\| [0-9n\/a]+ \| (1\|2\|3\|engine\|2 or 3\|none) \|/' docs/stc/stc-51-ui-testing-fixes/artifacts/cycle_0/scout/pack-list-and-waiting-cards.md \| awk 'END{print NR}'` prints 14 |

## 2. Operator-sample difference rows

This is the unit of ruling 2. A row is one total where Codex and PCGen differ on an operator sample. A row marked
`fixable` is open work (`technical-design.md` §1).

**Old lists, dated 2026-11-19** (`ls -la --time-style=long-iso $HOME/workspace/outbox/codex/samples/parity/`). Both
key every row by build `operator`, and the check read the second sample only (scout record
`artifacts/cycle_0/scout/import-totals-check.md` finding 1). So these rows are the second sample's.

| List (outside the repo) | Rows | By mark | Command |
|---|---|---|---|
| `parity/explained.tsv` (import side) | 12 | 6 `codex-rule`, 3 `desktop-computes`, 2 `fixable`, 1 `oracle-departs` | `awk -F'\t' 'NR>1&&NF{n[$5]++;t++} END{for(k in n) print n[k], k; print t, "all"}' $HOME/workspace/outbox/codex/samples/parity/explained.tsv` |
| `parity/explained_desktop.tsv` (desktop side) | 28 | 20 `fixable`, 8 `codex-rule` | the same command on `explained_desktop.tsv` |

**Today's rows, per sample: measured by card E0.3.** The first sample was never compared; its rows are not known.
The second sample's rows may have moved since 2026-11-19. E0.3 writes, per sample, every difference row with its mark
and the open-row count, each with its command. The count per sample goes on the board.

**Target at closure:** no `fixable` row on either sample; every row that stands is `ruled` with a section sign or
`codex-rule` naming a rule of `decisions.md` (D-5); the committed difference count stays 0.

## 3. Named totals per sample

PCGen's values come from the intake notes, each with its command there. Codex's values today are the operator's
reading; the package's own reading is **measured by card E0.3**.

| Sample | Total | PCGen | Codex (operator, 2026-12-27) | Cards |
|---|---|---|---|---|
| first (Skald 8 / Shifter 1) | Armor Class | 26 (intake item 2, by hand count from the file) | 29 | E1.1 |
| first | skill points left | 0 | 5 | E1.4 |
| second (Swashbuckler 10 / Gunslinger 1) | hit points | 126 | 115 | E1.3 |
| second | Fortitude | +9 | +8 | E1.3 |
| second | Constitution | 18 | 16 (old desktop list) | E1.3 |
| second | named sword attack line | +20/+15/+10 | +20 | E2.1, E5.2 |
| second | skill points left | 0 | not given; measured by card E0.3 | E1.4 |

## 4. Tab-switch times

**Baseline: measured by card E0.4.** No time was measured at package build (scout record
`artifacts/cycle_0/scout/performance.md`: "no time was measured"). The operator's reading: *"Switching between tabs
can take upwards of 10 seconds."* E0.4's receipt holds, per sheet tab and Abilities sub-tab, on a committed character
and the default character (and both samples on this host), the click-to-settle ms and the ms of each command inside
it. **Target:** under 1000 ms per row (D-7), held by card E7.7.

## 5. Intake items and their cards

From the card plan's scope map (`artifacts/cycle_0/card-plan.md` "Scope map"). Every item has a card.

| # | Screen | Cards |
|---|---|---|
| 1 | Load character | E3.1, E3.2, E8.1, E8.2 |
| 2 | PCGen import, then the character in Codex | E0.1, E0.3, E1.1 |
| 3 | PCGen import log, then the feats | E0.3, E1.1, E1.2, E1.3 |
| 4 | PCGen import, then the skills | E0.2, E0.3, E1.4 |
| 5 | Character sheet, Biography | E0.2, E4.1, E8.1 |
| 6 | Character sheet, Skills panel, Languages line | E4.1, E8.1 |
| 7 | Character sheet, attack lines (range bands) | E0.3, E2.1, E5.2, E8.1 |
| 8 | Character sheet, attack lines, after an import (full attack) | E0.1, E0.3, E2.1, E5.2, E8.1 |
| 9 | Character sheet, hit points, after an import | E0.1, E0.3, E1.3 |
| 10 | Gear and attack lines: the estoc | E0.1, E2.2, E2.3, E8.1 |
| 11 | The whole app: speed after a character is loaded | E0.4, E7.1 to E7.7 |
| 12 | Printed sheet, weapons | E5.3 |
| 13 | Printed sheet, skills table | E5.1 |
| 14 | Printed sheet, languages | E5.4 |
| 15 | Printed sheet, attack boxes | E5.2 |
| 16 | Printed sheet, feats | E5.1 |

Waiting cards: CODEX-424 (E6.1), CODEX-143 (E6.2), CODEX-135 (E6.3), CODEX-150 (E0.4, E7.2, E7.4, E7.6), CODEX-411 and
CODEX-412 (E7.5); all close at E8.3.
