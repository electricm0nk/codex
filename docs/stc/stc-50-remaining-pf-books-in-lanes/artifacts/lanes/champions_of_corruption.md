# Lane champions_of_corruption

Book id champions_of_corruption; PCGen path pathfinder/paizo/player_companion/champions_of_corruption; card CODEX-255.

## Kinds (jq .kinds data/corpus/champions_of_corruption/book.json)

| kind | held | excluded | pcgen |
|---|---|---|---|
| ability | 3 | 0 | 3 |
| class_feature | 0 | 30 | 30 |
| companion | 0 | 5 | 5 |
| deity | 0 | 5 | 5 |
| domain | 8 | 0 | 8 |
| equipment | 0 | 27 | 27 |
| feat | 0 | 18 | 18 |
| spell | 0 | 3 | 3 |
| trait | 0 | 12 | 12 |

## Needs

```
Bestiary	pathfinder/paizo/roleplaying_game/bestiary	held:bestiary
Advanced Player's Guide	pathfinder/paizo/roleplaying_game/advanced_players_guide	held:advanced_players_guide
Ultimate Magic	pathfinder/paizo/roleplaying_game/ultimate_magic	held:ultimate_magic
Inner Sea World Guide	pathfinder/paizo/campaign_setting/inner_sea_world_guide	held:inner_sea_world_guide
Dragon Empires Gazetteer	pathfinder/paizo/campaign_setting/dragon_empires_gazetteer	lane:dragon_empires_gazetteer
```

Run: 22.27 s wall, 105264 KB. Check exit: 0.

## Todo entries

```
class_feature: 30 unit(s) not made in the lane | data/corpus/champions_of_corruption/class_feature/ | python3 scripts/book_lane.py run --id champions_of_corruption --pcgen-path pathfinder/paizo/player_companion/champions_of_corruption (after the join's generators), then check
companion: 5 unit(s) not made in the lane | data/corpus/champions_of_corruption/companion/ | python3 scripts/book_lane.py run --id champions_of_corruption --pcgen-path pathfinder/paizo/player_companion/champions_of_corruption (after the join's generators), then check
deity: 5 unit(s) not made in the lane | data/corpus/champions_of_corruption/deity/ | python3 scripts/book_lane.py run --id champions_of_corruption --pcgen-path pathfinder/paizo/player_companion/champions_of_corruption (after the join's generators), then check
equipment: 27 unit(s) not made in the lane | data/corpus/champions_of_corruption/equipment/ | python3 scripts/book_lane.py run --id champions_of_corruption --pcgen-path pathfinder/paizo/player_companion/champions_of_corruption (after the join's generators), then check
feat: 18 unit(s) not made in the lane | data/corpus/champions_of_corruption/feat/ | python3 scripts/book_lane.py run --id champions_of_corruption --pcgen-path pathfinder/paizo/player_companion/champions_of_corruption (after the join's generators), then check
spell: 3 unit(s) not made in the lane | data/corpus/champions_of_corruption/spell/ | python3 scripts/book_lane.py run --id champions_of_corruption --pcgen-path pathfinder/paizo/player_companion/champions_of_corruption (after the join's generators), then check
trait: 12 unit(s) not made in the lane | data/corpus/champions_of_corruption/trait/ | python3 scripts/book_lane.py run --id champions_of_corruption --pcgen-path pathfinder/paizo/player_companion/champions_of_corruption (after the join's generators), then check
```

Scope check: clean (only data/corpus/champions_of_corruption/ changed before the receipt).
