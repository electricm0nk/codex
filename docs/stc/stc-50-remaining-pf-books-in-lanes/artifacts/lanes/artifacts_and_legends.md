# Lane artifacts_and_legends (CODEX-225)

Book id: artifacts_and_legends. PCGen path: pathfinder/paizo/campaign_setting/artifacts_and_legends. Card: CODEX-225.

Kinds (command: jq .kinds data/corpus/artifacts_and_legends/book.json). Excluded = left to the join.

| kind | held | excluded | pcgen |
|---|---|---|---|
| ability | 2 | 0 | 2 |
| equipment | 0 | 162 | 162 |
| equipment_modifier | 0 | 1 | 1 |
| feat | 0 | 1 | 1 |
| spell | 0 | 1 | 1 |
| template | 1 | 0 | 1 |

## Books needed
```
Bestiary	pathfinder/paizo/roleplaying_game/bestiary	held:bestiary
Advanced Player's Guide	pathfinder/paizo/roleplaying_game/advanced_players_guide	held:advanced_players_guide
```

Run: 32.48 s, 104336 KB. Check exit: 0 (lane check green).

## Todo entries
```
equipment: 162 unit(s) not made in the lane | data/corpus/artifacts_and_legends/equipment/ | python3 scripts/book_lane.py run --id artifacts_and_legends --pcgen-path pathfinder/paizo/campaign_setting/artifacts_and_legends (after the join's generators), then check
equipment_modifier: 1 unit(s) not made in the lane | data/corpus/artifacts_and_legends/equipment_modifier/ | python3 scripts/book_lane.py run --id artifacts_and_legends --pcgen-path pathfinder/paizo/campaign_setting/artifacts_and_legends (after the join's generators), then check
feat: 1 unit(s) not made in the lane | data/corpus/artifacts_and_legends/feat/ | python3 scripts/book_lane.py run --id artifacts_and_legends --pcgen-path pathfinder/paizo/campaign_setting/artifacts_and_legends (after the join's generators), then check
spell: 1 unit(s) not made in the lane | data/corpus/artifacts_and_legends/spell/ | python3 scripts/book_lane.py run --id artifacts_and_legends --pcgen-path pathfinder/paizo/campaign_setting/artifacts_and_legends (after the join's generators), then check
third-party COPYRIGHT line(s) [3, 4] (1-based, among the COPYRIGHT: lines): review the units they name before records ship | pathfinder/paizo/campaign_setting/artifacts_and_legends/*.pcc | grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT/pathfinder/paizo/campaign_setting/artifacts_and_legends"/*.pcc
```

Scope check: clean (only data/corpus/artifacts_and_legends/ changed besides this receipt).
