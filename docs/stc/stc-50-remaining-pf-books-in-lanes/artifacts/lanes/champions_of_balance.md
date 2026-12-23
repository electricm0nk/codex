# Lane champions_of_balance

Book id champions_of_balance; PCGen path pathfinder/paizo/player_companion/champions_of_balance; card CODEX-254.

| kind | held | excluded | pcgen |
|---|---|---|---|
| ability | 10 | 0 | 10 |
| class | 0 | 1 | 1 |
| class_feature | 0 | 66 | 66 |
| deity | 0 | 3 | 3 |
| domain | 8 | 0 | 8 |
| equipment | 0 | 11 | 11 |
| feat | 0 | 12 | 12 |
| monster_ability | 0 | 1 | 1 |
| spell | 0 | 7 | 7 |
| template | 1 | 0 | 1 |
| trait | 0 | 10 | 10 |

Command: jq .kinds data/corpus/champions_of_balance/book.json

## Books it needs

```
Bestiary	pathfinder/paizo/roleplaying_game/bestiary	held:bestiary
Advanced Player's Guide	pathfinder/paizo/roleplaying_game/advanced_players_guide	held:advanced_players_guide
Ultimate Magic	pathfinder/paizo/roleplaying_game/ultimate_magic	held:ultimate_magic
Dragon Empires Gazetteer	pathfinder/paizo/campaign_setting/dragon_empires_gazetteer	lane:dragon_empires_gazetteer
Advanced Class Guide	pathfinder/paizo/roleplaying_game/advanced_class_guide	held:advanced_class_guide
```

Run: 22.64 s wall, 105024 KB. Check exit: 0.

## Todo entries

```
class: 1 unit(s) not made in the lane | data/corpus/champions_of_balance/class/ | python3 scripts/book_lane.py run --id champions_of_balance --pcgen-path pathfinder/paizo/player_companion/champions_of_balance (after the join's generators), then check
class_feature: 66 unit(s) not made in the lane | data/corpus/champions_of_balance/class_feature/ | python3 scripts/book_lane.py run --id champions_of_balance --pcgen-path pathfinder/paizo/player_companion/champions_of_balance (after the join's generators), then check
deity: 3 unit(s) not made in the lane | data/corpus/champions_of_balance/deity/ | python3 scripts/book_lane.py run --id champions_of_balance --pcgen-path pathfinder/paizo/player_companion/champions_of_balance (after the join's generators), then check
equipment: 11 unit(s) not made in the lane | data/corpus/champions_of_balance/equipment/ | python3 scripts/book_lane.py run --id champions_of_balance --pcgen-path pathfinder/paizo/player_companion/champions_of_balance (after the join's generators), then check
feat: 12 unit(s) not made in the lane | data/corpus/champions_of_balance/feat/ | python3 scripts/book_lane.py run --id champions_of_balance --pcgen-path pathfinder/paizo/player_companion/champions_of_balance (after the join's generators), then check
monster_ability: 1 unit(s) not made in the lane | data/corpus/champions_of_balance/monster_ability/ | python3 scripts/book_lane.py run --id champions_of_balance --pcgen-path pathfinder/paizo/player_companion/champions_of_balance (after the join's generators), then check
spell: 7 unit(s) not made in the lane | data/corpus/champions_of_balance/spell/ | python3 scripts/book_lane.py run --id champions_of_balance --pcgen-path pathfinder/paizo/player_companion/champions_of_balance (after the join's generators), then check
trait: 10 unit(s) not made in the lane | data/corpus/champions_of_balance/trait/ | python3 scripts/book_lane.py run --id champions_of_balance --pcgen-path pathfinder/paizo/player_companion/champions_of_balance (after the join's generators), then check
```

Scope check: clean (only data/corpus/champions_of_balance/ changed).
