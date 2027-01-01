# Lane faiths_and_philosophies (CODEX-269)

Book id: faiths_and_philosophies. PCGen path: pathfinder/paizo/player_companion/faiths_and_philosophies.

| kind | pcgen | held | excluded |
|---|---|---|---|
| ability | 13 | 13 | 0 |
| class_feature | 45 | 0 | 45 |
| deity | 9 | 9 | 0 |
| domain | 4 | 4 | 0 |
| equipment | 14 | 0 | 14 |
| feat | 21 | 0 | 21 |
| monster | 2 | 0 | 2 |
| monster_ability | 2 | 0 | 2 |
| spell | 6 | 0 | 6 |
| template | 1 | 1 | 0 |
| trait | 8 | 0 | 8 |

Command: jq .kinds data/corpus/faiths_and_philosophies/book.json

## Books needed
```
Bestiary	pathfinder/paizo/roleplaying_game/bestiary	held:bestiary
Advanced Player's Guide	pathfinder/paizo/roleplaying_game/advanced_players_guide	held:advanced_players_guide
Ultimate Magic	pathfinder/paizo/roleplaying_game/ultimate_magic	held:ultimate_magic
```

Run: 22.12 s, 105264 KB. Check exit: 0.

## Todo entries (all left to the join)
```
class_feature: 45 unit(s) not made in the lane | data/corpus/faiths_and_philosophies/class_feature/ | python3 scripts/book_lane.py run --id faiths_and_philosophies --pcgen-path pathfinder/paizo/player_companion/faiths_and_philosophies (after the join's generators), then check
equipment: 14 unit(s) not made in the lane | data/corpus/faiths_and_philosophies/equipment/ | python3 scripts/book_lane.py run --id faiths_and_philosophies --pcgen-path pathfinder/paizo/player_companion/faiths_and_philosophies (after the join's generators), then check
feat: 21 unit(s) not made in the lane | data/corpus/faiths_and_philosophies/feat/ | python3 scripts/book_lane.py run --id faiths_and_philosophies --pcgen-path pathfinder/paizo/player_companion/faiths_and_philosophies (after the join's generators), then check
monster: 2 unit(s) not made in the lane | data/corpus/faiths_and_philosophies/monster/ | python3 scripts/book_lane.py run --id faiths_and_philosophies --pcgen-path pathfinder/paizo/player_companion/faiths_and_philosophies (after the join's generators), then check
monster_ability: 2 unit(s) not made in the lane | data/corpus/faiths_and_philosophies/monster_ability/ | python3 scripts/book_lane.py run --id faiths_and_philosophies --pcgen-path pathfinder/paizo/player_companion/faiths_and_philosophies (after the join's generators), then check
spell: 6 unit(s) not made in the lane | data/corpus/faiths_and_philosophies/spell/ | python3 scripts/book_lane.py run --id faiths_and_philosophies --pcgen-path pathfinder/paizo/player_companion/faiths_and_philosophies (after the join's generators), then check
trait: 8 unit(s) not made in the lane | data/corpus/faiths_and_philosophies/trait/ | python3 scripts/book_lane.py run --id faiths_and_philosophies --pcgen-path pathfinder/paizo/player_companion/faiths_and_philosophies (after the join's generators), then check
```

Scope check: clean (only data/corpus/faiths_and_philosophies/ changed).
