# Lane blood_of_shadows (CODEX-249)

PCGen path: pathfinder/paizo/player_companion/blood_of_shadows. Status: complete.

| kind | held | pcgen | excluded (join) |
|---|---|---|---|
| ability | 10 | 10 | 0 |
| class_feature | 0 | 109 | 109 |
| domain | 2 | 2 | 0 |
| equipment | 0 | 24 | 24 |
| equipment_modifier | 0 | 12 | 12 |
| feat | 0 | 20 | 20 |
| monster_ability | 0 | 6 | 6 |
| race_trait | 48 | 50 | 2 |
| spell | 0 | 24 | 24 |
| template | 1 | 1 | 0 |

Command: jq .kinds data/corpus/blood_of_shadows/book.json

## Needs

Command: python3 scripts/book_lane.py needs pathfinder/paizo/player_companion/blood_of_shadows
```
Bestiary	pathfinder/paizo/roleplaying_game/bestiary	held:bestiary
Bestiary ~ Player Options Only	pathfinder/paizo/roleplaying_game/bestiary	held:bestiary
Advanced Player's Guide	pathfinder/paizo/roleplaying_game/advanced_players_guide	held:advanced_players_guide
Ultimate Magic	pathfinder/paizo/roleplaying_game/ultimate_magic	held:ultimate_magic
Advanced Race Guide	pathfinder/paizo/roleplaying_game/advanced_race_guide	held:advanced_race_guide
Advanced Class Guide	pathfinder/paizo/roleplaying_game/advanced_class_guide	held:advanced_class_guide
Occult Adventures	pathfinder/paizo/roleplaying_game/occult_adventures	held:occult_adventures
Pathfinder Unchained	pathfinder/paizo/roleplaying_game/pathfinder_unchained	held:pathfinder_unchained
```

Run after the lane tool fix (B1 follow-up 12f0e5e24c). Check exit: 0.

## Todo
-  class_feature: 109 unit(s) not made in the lane | data/corpus/blood_of_shadows/class_feature/ | python3 scripts/book_lane.py run --id blood_of_shadows --pcgen-path pathfinder/paizo/player_companion/blood_of_shadows (after the join's generators), then check
-  equipment: 24 unit(s) not made in the lane | data/corpus/blood_of_shadows/equipment/ | python3 scripts/book_lane.py run --id blood_of_shadows --pcgen-path pathfinder/paizo/player_companion/blood_of_shadows (after the join's generators), then check
-  equipment_modifier: 12 unit(s) not made in the lane | data/corpus/blood_of_shadows/equipment_modifier/ | python3 scripts/book_lane.py run --id blood_of_shadows --pcgen-path pathfinder/paizo/player_companion/blood_of_shadows (after the join's generators), then check
-  feat: 20 unit(s) not made in the lane | data/corpus/blood_of_shadows/feat/ | python3 scripts/book_lane.py run --id blood_of_shadows --pcgen-path pathfinder/paizo/player_companion/blood_of_shadows (after the join's generators), then check
-  monster_ability: 6 unit(s) not made in the lane | data/corpus/blood_of_shadows/monster_ability/ | python3 scripts/book_lane.py run --id blood_of_shadows --pcgen-path pathfinder/paizo/player_companion/blood_of_shadows (after the join's generators), then check
-  race_trait: 2 unit(s) not made in the lane | data/corpus/blood_of_shadows/race_trait/ | python3 scripts/book_lane.py run --id blood_of_shadows --pcgen-path pathfinder/paizo/player_companion/blood_of_shadows (after the join's generators), then check
-  spell: 24 unit(s) not made in the lane | data/corpus/blood_of_shadows/spell/ | python3 scripts/book_lane.py run --id blood_of_shadows --pcgen-path pathfinder/paizo/player_companion/blood_of_shadows (after the join's generators), then check

Scope check: clean (only data/corpus/blood_of_shadows/ changed).
