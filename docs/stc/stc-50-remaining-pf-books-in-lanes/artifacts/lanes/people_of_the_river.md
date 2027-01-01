# Lane people_of_the_river (CODEX-309)

Book id people_of_the_river; PCGen path pathfinder/paizo/player_companion/people_of_the_river; card CODEX-309.

## Kinds (command: jq .kinds data/corpus/people_of_the_river/book.json)
| kind | pcgen | held | excluded |
|---|---|---|---|
| ability | 11 | 11 | 0 (join) |
| class_feature | 73 | 0 | 73 (join) |
| equipment | 10 | 0 | 10 (join) |
| feat | 11 | 0 | 11 (join) |
| language | 1 | 1 | 0 (join) |
| spell | 8 | 0 | 8 (join) |
| template | 12 | 12 | 0 (join) |
| trait | 29 | 0 | 29 (join) |

## Books it needs
```
Advanced Player's Guide	pathfinder/paizo/roleplaying_game/advanced_players_guide	held:advanced_players_guide
```

Run: 19.91 s, 105168 KB. Check exit: 0. Scope check: clean (only data/corpus/people_of_the_river/).

## Todo entries
```
class_feature: 73 unit(s) not made in the lane | data/corpus/people_of_the_river/class_feature/ | python3 scripts/book_lane.py run --id people_of_the_river --pcgen-path pathfinder/paizo/player_companion/people_of_the_river (after the join's generators), then check
equipment: 10 unit(s) not made in the lane | data/corpus/people_of_the_river/equipment/ | python3 scripts/book_lane.py run --id people_of_the_river --pcgen-path pathfinder/paizo/player_companion/people_of_the_river (after the join's generators), then check
feat: 11 unit(s) not made in the lane | data/corpus/people_of_the_river/feat/ | python3 scripts/book_lane.py run --id people_of_the_river --pcgen-path pathfinder/paizo/player_companion/people_of_the_river (after the join's generators), then check
spell: 8 unit(s) not made in the lane | data/corpus/people_of_the_river/spell/ | python3 scripts/book_lane.py run --id people_of_the_river --pcgen-path pathfinder/paizo/player_companion/people_of_the_river (after the join's generators), then check
trait: 29 unit(s) not made in the lane | data/corpus/people_of_the_river/trait/ | python3 scripts/book_lane.py run --id people_of_the_river --pcgen-path pathfinder/paizo/player_companion/people_of_the_river (after the join's generators), then check
```
