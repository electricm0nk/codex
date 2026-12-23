# Lane disciples_doctrine (CODEX-261)

Book id: disciples_doctrine. PCGen path: pathfinder/paizo/player_companion/disciples_doctrine. Card: CODEX-261.

| kind | held | excluded | pcgen |
|---|---|---|---|
| ability | 7 | 0 | 7 |
| class_feature | 0 | 107 | 107 |
| equipment | 0 | 17 | 17 |
| feat | 0 | 9 | 9 |
| spell | 0 | 12 | 12 |
| template | 1 | 0 | 1 |
| trait | 0 | 13 | 13 |

Excluded units are made by the whole-tree generators at the batch join (workflow-instruction.md 4.1).

## Books it needs
```
Bestiary	pathfinder/paizo/roleplaying_game/bestiary	held:bestiary
Advanced Player's Guide	pathfinder/paizo/roleplaying_game/advanced_players_guide	held:advanced_players_guide
Advanced Race Guide	pathfinder/paizo/roleplaying_game/advanced_race_guide	held:advanced_race_guide
Ultimate Combat	pathfinder/paizo/roleplaying_game/ultimate_combat	held:ultimate_combat
Ultimate Magic	pathfinder/paizo/roleplaying_game/ultimate_magic	held:ultimate_magic
Aquatic Adventures	pathfinder/paizo/campaign_setting/aquatic_adventures	lane:aquatic_adventures
Occult Adventures	pathfinder/paizo/roleplaying_game/occult_adventures	held:occult_adventures
Inner Sea World Guide	pathfinder/paizo/campaign_setting/inner_sea_world_guide	held:inner_sea_world_guide
Inner Sea Gods	pathfinder/paizo/campaign_setting/inner_sea_gods	held:inner_sea_gods
```

Run: 18.70 s, 104636 KB. Check exit: 0 (lane check green).

## Todo entries
- class_feature: 107 unit(s) not made in the lane | data/corpus/disciples_doctrine/class_feature/ | python3 scripts/book_lane.py run --id disciples_doctrine --pcgen-path pathfinder/paizo/player_companion/disciples_doctrine (after the join's generators), then check
- equipment: 17 unit(s) not made in the lane | data/corpus/disciples_doctrine/equipment/ | python3 scripts/book_lane.py run --id disciples_doctrine --pcgen-path pathfinder/paizo/player_companion/disciples_doctrine (after the join's generators), then check
- feat: 9 unit(s) not made in the lane | data/corpus/disciples_doctrine/feat/ | python3 scripts/book_lane.py run --id disciples_doctrine --pcgen-path pathfinder/paizo/player_companion/disciples_doctrine (after the join's generators), then check
- spell: 12 unit(s) not made in the lane | data/corpus/disciples_doctrine/spell/ | python3 scripts/book_lane.py run --id disciples_doctrine --pcgen-path pathfinder/paizo/player_companion/disciples_doctrine (after the join's generators), then check
- trait: 13 unit(s) not made in the lane | data/corpus/disciples_doctrine/trait/ | python3 scripts/book_lane.py run --id disciples_doctrine --pcgen-path pathfinder/paizo/player_companion/disciples_doctrine (after the join's generators), then check

Scope check: clean (only data/corpus/disciples_doctrine/ changed).
