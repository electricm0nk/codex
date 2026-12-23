# Lane receipt: aquatic_adventures

Book id aquatic_adventures; PCGen path pathfinder/paizo/campaign_setting/aquatic_adventures; card CODEX-224.

Per kind (command: jq .kinds data/corpus/aquatic_adventures/book.json)

| kind | held | excluded | pcgen |
|---|---|---|---|
| class_feature | 0 | 109 | 109 |
| companion | 0 | 8 | 8 |
| equipment | 0 | 29 | 29 |
| equipment_modifier | 0 | 4 | 4 |
| feat | 0 | 17 | 17 |
| spell | 0 | 14 | 14 |
| template | 2 | 0 | 2 |

Needs (6 books, all held): advanced_players_guide, ultimate_magic, ultimate_combat, advanced_class_guide, bestiary, occult_adventures.

Run: 34.24 s, 104068 KB max resident. Check exit: 0 (lane check green).

Todo entries (7):

- class_feature: 106 unit(s) not made in the lane | data/corpus/aquatic_adventures/class_feature/ | python3 scripts/book_lane.py run --id aquatic_adventures --pcgen-path pathfinder/paizo/campaign_setting/aquatic_adventures (after the join's generators), then check
- companion: 7 unit(s) not made in the lane | data/corpus/aquatic_adventures/companion/ | python3 scripts/book_lane.py run --id aquatic_adventures --pcgen-path pathfinder/paizo/campaign_setting/aquatic_adventures (after the join's generators), then check
- equipment: 26 unit(s) not made in the lane | data/corpus/aquatic_adventures/equipment/ | python3 scripts/book_lane.py run --id aquatic_adventures --pcgen-path pathfinder/paizo/campaign_setting/aquatic_adventures (after the join's generators), then check
- equipment_modifier: 4 unit(s) not made in the lane | data/corpus/aquatic_adventures/equipment_modifier/ | python3 scripts/book_lane.py run --id aquatic_adventures --pcgen-path pathfinder/paizo/campaign_setting/aquatic_adventures (after the join's generators), then check
- feat: 17 unit(s) not made in the lane | data/corpus/aquatic_adventures/feat/ | python3 scripts/book_lane.py run --id aquatic_adventures --pcgen-path pathfinder/paizo/campaign_setting/aquatic_adventures (after the join's generators), then check
- spell: 14 unit(s) not made in the lane | data/corpus/aquatic_adventures/spell/ | python3 scripts/book_lane.py run --id aquatic_adventures --pcgen-path pathfinder/paizo/campaign_setting/aquatic_adventures (after the join's generators), then check
- third-party COPYRIGHT line(s) [3, 4, 5, 6, 7] (1-based, among the COPYRIGHT: lines): review the units they name before records ship | pathfinder/paizo/campaign_setting/aquatic_adventures/*.pcc | grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT/pathfinder/paizo/campaign_setting/aquatic_adventures"/*.pcc

Scope check: clean; only data/corpus/aquatic_adventures/ changed before this receipt.
