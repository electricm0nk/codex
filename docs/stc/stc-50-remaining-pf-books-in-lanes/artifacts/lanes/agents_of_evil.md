# Lane agents_of_evil (CODEX-240)

PCGen path: pathfinder/paizo/player_companion/agents_of_evil. Status: complete.

| kind | held | pcgen | excluded (join) |
|---|---|---|---|
| class_feature | 0 | 40 | 40 |
| equipment | 0 | 22 | 22 |
| equipment_modifier | 0 | 7 | 7 |
| feat | 0 | 16 | 16 |
| race_trait | 5 | 5 | 0 |
| spell | 0 | 12 | 12 |
| template | 2 | 2 | 0 |
| trait | 0 | 17 | 17 |

Command: jq .kinds data/corpus/agents_of_evil/book.json

## Needs

Command: python3 scripts/book_lane.py needs pathfinder/paizo/player_companion/agents_of_evil
```
Bestiary	pathfinder/paizo/roleplaying_game/bestiary	held:bestiary
Bestiary ~ Player Options Only	pathfinder/paizo/roleplaying_game/bestiary	held:bestiary
Bestiary 2	pathfinder/paizo/roleplaying_game/bestiary_2	held:bestiary_2
Bestiary 2 ~ Player Options Only	pathfinder/paizo/roleplaying_game/bestiary_2	held:bestiary_2
Advanced Player's Guide	pathfinder/paizo/roleplaying_game/advanced_players_guide	held:advanced_players_guide
Ultimate Magic	pathfinder/paizo/roleplaying_game/ultimate_magic	held:ultimate_magic
Ultimate Combat	pathfinder/paizo/roleplaying_game/ultimate_combat	held:ultimate_combat
Ultimate Equipment	pathfinder/paizo/roleplaying_game/ultimate_equipment	held:ultimate_equipment
Pathfinder Unchained	pathfinder/paizo/roleplaying_game/pathfinder_unchained	held:pathfinder_unchained
```

Run after the lane tool fix (B1 follow-up 12f0e5e24c). Check exit: 0.

## Todo
-  class_feature: 40 unit(s) not made in the lane | data/corpus/agents_of_evil/class_feature/ | python3 scripts/book_lane.py run --id agents_of_evil --pcgen-path pathfinder/paizo/player_companion/agents_of_evil (after the join's generators), then check
-  equipment: 22 unit(s) not made in the lane | data/corpus/agents_of_evil/equipment/ | python3 scripts/book_lane.py run --id agents_of_evil --pcgen-path pathfinder/paizo/player_companion/agents_of_evil (after the join's generators), then check
-  equipment_modifier: 7 unit(s) not made in the lane | data/corpus/agents_of_evil/equipment_modifier/ | python3 scripts/book_lane.py run --id agents_of_evil --pcgen-path pathfinder/paizo/player_companion/agents_of_evil (after the join's generators), then check
-  feat: 16 unit(s) not made in the lane | data/corpus/agents_of_evil/feat/ | python3 scripts/book_lane.py run --id agents_of_evil --pcgen-path pathfinder/paizo/player_companion/agents_of_evil (after the join's generators), then check
-  spell: 12 unit(s) not made in the lane | data/corpus/agents_of_evil/spell/ | python3 scripts/book_lane.py run --id agents_of_evil --pcgen-path pathfinder/paizo/player_companion/agents_of_evil (after the join's generators), then check
-  trait: 17 unit(s) not made in the lane | data/corpus/agents_of_evil/trait/ | python3 scripts/book_lane.py run --id agents_of_evil --pcgen-path pathfinder/paizo/player_companion/agents_of_evil (after the join's generators), then check
-  third-party COPYRIGHT line(s) [3] (1-based, among the COPYRIGHT: lines): review the units they name before records ship | pathfinder/paizo/player_companion/agents_of_evil/*.pcc | grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT/pathfinder/paizo/player_companion/agents_of_evil"/*.pcc

Scope check: clean (only data/corpus/agents_of_evil/ changed).
