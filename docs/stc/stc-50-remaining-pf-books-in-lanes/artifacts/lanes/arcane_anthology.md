# Lane arcane_anthology (CODEX-243)

PCGen path: pathfinder/paizo/player_companion/arcane_anthology. Status: complete.

| kind | held | pcgen | excluded (join) |
|---|---|---|---|
| ability | 16 | 16 | 0 |
| class_feature | 0 | 75 | 75 |
| equipment | 0 | 18 | 18 |
| feat | 0 | 11 | 11 |
| spell | 0 | 45 | 45 |
| template | 1 | 1 | 0 |
| trait | 0 | 7 | 7 |

Command: jq .kinds data/corpus/arcane_anthology/book.json

## Needs

Command: python3 scripts/book_lane.py needs pathfinder/paizo/player_companion/arcane_anthology
```
Advanced Player's Guide	pathfinder/paizo/roleplaying_game/advanced_players_guide	held:advanced_players_guide
Advanced Class Guide	pathfinder/paizo/roleplaying_game/advanced_class_guide	held:advanced_class_guide
Advanced Race Guide	pathfinder/paizo/roleplaying_game/advanced_race_guide	held:advanced_race_guide
Ultimate Combat	pathfinder/paizo/roleplaying_game/ultimate_combat	held:ultimate_combat
Ultimate Magic	pathfinder/paizo/roleplaying_game/ultimate_magic	held:ultimate_magic
Paths of Prestige	-	excluded	not in the pinned data
Occult Adventures	pathfinder/paizo/roleplaying_game/occult_adventures	held:occult_adventures
```

Run after the lane tool fix (B1 follow-up 12f0e5e24c). Check exit: 0.

## Todo
-  class_feature: 75 unit(s) not made in the lane | data/corpus/arcane_anthology/class_feature/ | python3 scripts/book_lane.py run --id arcane_anthology --pcgen-path pathfinder/paizo/player_companion/arcane_anthology (after the join's generators), then check
-  equipment: 18 unit(s) not made in the lane | data/corpus/arcane_anthology/equipment/ | python3 scripts/book_lane.py run --id arcane_anthology --pcgen-path pathfinder/paizo/player_companion/arcane_anthology (after the join's generators), then check
-  feat: 11 unit(s) not made in the lane | data/corpus/arcane_anthology/feat/ | python3 scripts/book_lane.py run --id arcane_anthology --pcgen-path pathfinder/paizo/player_companion/arcane_anthology (after the join's generators), then check
-  spell: 45 unit(s) not made in the lane | data/corpus/arcane_anthology/spell/ | python3 scripts/book_lane.py run --id arcane_anthology --pcgen-path pathfinder/paizo/player_companion/arcane_anthology (after the join's generators), then check
-  trait: 7 unit(s) not made in the lane | data/corpus/arcane_anthology/trait/ | python3 scripts/book_lane.py run --id arcane_anthology --pcgen-path pathfinder/paizo/player_companion/arcane_anthology (after the join's generators), then check
-  needed campaign 'Paths of Prestige' excluded: not in the pinned data | pathfinder/paizo/player_companion/arcane_anthology/*.pcc | grep -n -F 'INCLUDES=Paths of Prestige' "$PCGEN_CORPUS_ROOT/pathfinder/paizo/player_companion/arcane_anthology"/*.pcc

Scope check: clean (only data/corpus/arcane_anthology/ changed).
