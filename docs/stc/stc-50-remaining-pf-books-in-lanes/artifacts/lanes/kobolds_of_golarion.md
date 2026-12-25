# Lane kobolds_of_golarion (CODEX-286)

PCGen path: pathfinder/paizo/player_companion/kobolds_of_golarion. Status: complete.

| kind | held | pcgen | excluded (join) |
|---|---|---|---|
| class_feature | 0 | 59 | 59 |
| deity | 1 | 1 | 0 |
| domain | 3 | 3 | 0 |
| equipment | 0 | 24 | 24 |
| feat | 0 | 19 | 19 |
| race_trait | 17 | 17 | 0 |
| spell | 0 | 9 | 9 |
| trait | 0 | 31 | 31 |

Command: jq .kinds data/corpus/kobolds_of_golarion/book.json

## Needs

Command: python3 scripts/book_lane.py needs pathfinder/paizo/player_companion/kobolds_of_golarion
```
Core Rulebook	pathfinder/paizo/roleplaying_game/core_rulebook	held:core_rulebook
Bestiary	pathfinder/paizo/roleplaying_game/bestiary	held:bestiary
Bestiary ~ Player Options Only	pathfinder/paizo/roleplaying_game/bestiary	held:bestiary
Bestiary 2	pathfinder/paizo/roleplaying_game/bestiary_2	held:bestiary_2
Bestiary 2 ~ Player Options Only	pathfinder/paizo/roleplaying_game/bestiary_2	held:bestiary_2
Bestiary 3	pathfinder/paizo/roleplaying_game/bestiary_3	held:bestiary_3
Bestiary 3 ~ Player Options Only	pathfinder/paizo/roleplaying_game/bestiary_3	held:bestiary_3
Advanced Player's Guide	pathfinder/paizo/roleplaying_game/advanced_players_guide	held:advanced_players_guide
Ultimate Magic	pathfinder/paizo/roleplaying_game/ultimate_magic	held:ultimate_magic
Ultimate Equipment	pathfinder/paizo/roleplaying_game/ultimate_equipment	held:ultimate_equipment
Advanced Race Guide	pathfinder/paizo/roleplaying_game/advanced_race_guide	held:advanced_race_guide
Inner Sea World Guide	pathfinder/paizo/campaign_setting/inner_sea_world_guide	held:inner_sea_world_guide
```

Run after the lane tool fix (B1 follow-up 12f0e5e24c). Check exit: 0.

## Todo
-  class_feature: 59 unit(s) not made in the lane | data/corpus/kobolds_of_golarion/class_feature/ | python3 scripts/book_lane.py run --id kobolds_of_golarion --pcgen-path pathfinder/paizo/player_companion/kobolds_of_golarion (after the join's generators), then check
-  equipment: 24 unit(s) not made in the lane | data/corpus/kobolds_of_golarion/equipment/ | python3 scripts/book_lane.py run --id kobolds_of_golarion --pcgen-path pathfinder/paizo/player_companion/kobolds_of_golarion (after the join's generators), then check
-  feat: 19 unit(s) not made in the lane | data/corpus/kobolds_of_golarion/feat/ | python3 scripts/book_lane.py run --id kobolds_of_golarion --pcgen-path pathfinder/paizo/player_companion/kobolds_of_golarion (after the join's generators), then check
-  spell: 9 unit(s) not made in the lane | data/corpus/kobolds_of_golarion/spell/ | python3 scripts/book_lane.py run --id kobolds_of_golarion --pcgen-path pathfinder/paizo/player_companion/kobolds_of_golarion (after the join's generators), then check
-  trait: 31 unit(s) not made in the lane | data/corpus/kobolds_of_golarion/trait/ | python3 scripts/book_lane.py run --id kobolds_of_golarion --pcgen-path pathfinder/paizo/player_companion/kobolds_of_golarion (after the join's generators), then check

Scope check: clean (only data/corpus/kobolds_of_golarion/ changed).
