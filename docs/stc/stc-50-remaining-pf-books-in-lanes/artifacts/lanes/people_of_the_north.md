# Lane people_of_the_north

Book id people_of_the_north; PCGen path pathfinder/paizo/player_companion/people_of_the_north; card CODEX-297.

| kind | held | excluded | pcgen |
|---|---|---|---|
| ability | 9 | 0 (join) | 9 |
| class_feature | 0 | 27 (join) | 27 |
| equipment | 0 | 14 (join) | 14 |
| feat | 0 | 8 (join) | 8 |
| language | 3 | 0 (join) | 3 |
| spell | 0 | 4 (join) | 4 |
| template | 9 | 0 (join) | 9 |
| trait | 0 | 20 (join) | 20 |

Command: jq .kinds data/corpus/people_of_the_north/book.json

## Needs
```
Bestiary	pathfinder/paizo/roleplaying_game/bestiary	held:bestiary
Advanced Player's Guide	pathfinder/paizo/roleplaying_game/advanced_players_guide	held:advanced_players_guide
Ultimate Magic	pathfinder/paizo/roleplaying_game/ultimate_magic	held:ultimate_magic
```

Run: 22.09 s, 104788 KB. Check exit: 0. Scope check: clean (only data/corpus/people_of_the_north/ changed).

## Todo
-  class_feature: 27 unit(s) not made in the lane | data/corpus/people_of_the_north/class_feature/
-  equipment: 14 unit(s) not made in the lane | data/corpus/people_of_the_north/equipment/
-  feat: 8 unit(s) not made in the lane | data/corpus/people_of_the_north/feat/
-  spell: 4 unit(s) not made in the lane | data/corpus/people_of_the_north/spell/
-  trait: 20 unit(s) not made in the lane | data/corpus/people_of_the_north/trait/
