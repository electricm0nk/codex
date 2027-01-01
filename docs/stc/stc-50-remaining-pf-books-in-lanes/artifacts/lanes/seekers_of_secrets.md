# Lane seekers_of_secrets

Book id seekers_of_secrets; PCGen path pathfinder/paizo/campaign_setting/seekers_of_secrets; card CODEX-239.

| kind | held | excluded (join) | pcgen |
|---|---|---|---|
| ability | 330 | 0 | 330 |
| class | 0 | 3 | 3 |
| class_feature | 0 | 36 | 36 |
| equipment | 0 | 97 | 97 |
| equipment_modifier | 0 | 82 | 82 |
| feat | 0 | 3 | 3 |
| spell | 0 | 5 | 5 |

(command: jq .kinds data/corpus/seekers_of_secrets/book.json)

Needs: 0 books (python3 scripts/book_lane.py needs ...).
Run: 32.34 s, 105404 KB. Check exit: 0.

Todo entries (7):
- class 3, class_feature 36, equipment 97, equipment_modifier 82, feat 3, spell 5: not made in the lane, made by the whole-tree generators at the batch join (one entry per kind)
- third-party COPYRIGHT line 3 in the .pcc: review the units it names before records ship (grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT"/pathfinder/paizo/campaign_setting/seekers_of_secrets/*.pcc)

Scope check: clean (only data/corpus/seekers_of_secrets/ changed).
