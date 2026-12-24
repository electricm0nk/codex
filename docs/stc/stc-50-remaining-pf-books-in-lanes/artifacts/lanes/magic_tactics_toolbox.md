# Lane magic_tactics_toolbox (CODEX-289)

Book id: magic_tactics_toolbox. PCGen path: pathfinder/paizo/player_companion/magic_tactics_toolbox.

| kind | held | excluded (join) | pcgen |
|---|---|---|---|
| class_feature | 0 | 103 | 103 |
| equipment | 0 | 11 | 11 |
| feat | 0 | 45 | 45 |
| spell | 0 | 37 | 37 |
| template | 3 | 0 | 3 |

Command: jq .kinds data/corpus/magic_tactics_toolbox/book.json

Needs (python3 scripts/book_lane.py needs):
```
Advanced Player's Guide	pathfinder/paizo/roleplaying_game/advanced_players_guide	held:advanced_players_guide
Ultimate Combat	pathfinder/paizo/roleplaying_game/ultimate_combat	held:ultimate_combat
Ultimate Magic	pathfinder/paizo/roleplaying_game/ultimate_magic	held:ultimate_magic
Ultimate Equipment	pathfinder/paizo/roleplaying_game/ultimate_equipment	held:ultimate_equipment
Advanced Class Guide	pathfinder/paizo/roleplaying_game/advanced_class_guide	held:advanced_class_guide
Dungeoneer's Handbook	pathfinder/paizo/player_companion/dungeoneers_handbook	lane:dungeoneers_handbook
Dirty Tactics Toolbox	pathfinder/paizo/player_companion/dirty_tactics_toolbox	lane:dirty_tactics_toolbox
Occult Adventures	pathfinder/paizo/roleplaying_game/occult_adventures	held:occult_adventures
```

Run: 23.45 s, 105104 KB. Check exit: 0.

Todo entries:
- class_feature: 103 unit(s) not made in the lane | data/corpus/magic_tactics_toolbox/class_feature/ | python3 scripts/book_lane.py run --id magic_tactics_toolbox --pcgen-path pathfinder/paizo/player_companion/magic_tactics_toolbox (after the join's generators), then check
- equipment: 11 unit(s) not made in the lane | data/corpus/magic_tactics_toolbox/equipment/ | python3 scripts/book_lane.py run --id magic_tactics_toolbox --pcgen-path pathfinder/paizo/player_companion/magic_tactics_toolbox (after the join's generators), then check
- feat: 45 unit(s) not made in the lane | data/corpus/magic_tactics_toolbox/feat/ | python3 scripts/book_lane.py run --id magic_tactics_toolbox --pcgen-path pathfinder/paizo/player_companion/magic_tactics_toolbox (after the join's generators), then check
- spell: 37 unit(s) not made in the lane | data/corpus/magic_tactics_toolbox/spell/ | python3 scripts/book_lane.py run --id magic_tactics_toolbox --pcgen-path pathfinder/paizo/player_companion/magic_tactics_toolbox (after the join's generators), then check

Scope check: clean (only data/corpus/magic_tactics_toolbox/ changed).
