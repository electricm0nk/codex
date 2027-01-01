# Lane dragonslayers_handbook

Book id: dragonslayers_handbook. PCGen path: pathfinder/paizo/player_companion/dragonslayers_handbook. Card: CODEX-264.

## Kinds (command: jq .kinds data/corpus/dragonslayers_handbook/book.json)

| kind | held | excluded | pcgen |
|---|---|---|---|
| ability | 2 | 0 | 2 |
| class_feature | 0 | 29 | 29 |
| equipment | 0 | 41 | 41 |
| feat | 0 | 17 | 17 |
| language | 1 | 0 | 1 |
| spell | 0 | 11 | 11 |
| template | 3 | 0 | 3 |
| trait | 0 | 6 | 6 |

## Books it needs

```
Bestiary	pathfinder/paizo/roleplaying_game/bestiary	held:bestiary
Advanced Player's Guide	pathfinder/paizo/roleplaying_game/advanced_players_guide	held:advanced_players_guide
Ultimate Magic	pathfinder/paizo/roleplaying_game/ultimate_magic	held:ultimate_magic
```

## Run

Wall time 24.62 s, peak memory 105260 KB. Check exit code: 0.

## Todo entries

```
class_feature: 27 unit(s) not made in the lane | data/corpus/dragonslayers_handbook/class_feature/ | python3 scripts/book_lane.py run --id dragonslayers_handbook --pcgen-path pathfinder/paizo/player_companion/dragonslayers_handbook (after the join's generators), then check
equipment: 37 unit(s) not made in the lane | data/corpus/dragonslayers_handbook/equipment/ | python3 scripts/book_lane.py run --id dragonslayers_handbook --pcgen-path pathfinder/paizo/player_companion/dragonslayers_handbook (after the join's generators), then check
feat: 16 unit(s) not made in the lane | data/corpus/dragonslayers_handbook/feat/ | python3 scripts/book_lane.py run --id dragonslayers_handbook --pcgen-path pathfinder/paizo/player_companion/dragonslayers_handbook (after the join's generators), then check
spell: 10 unit(s) not made in the lane | data/corpus/dragonslayers_handbook/spell/ | python3 scripts/book_lane.py run --id dragonslayers_handbook --pcgen-path pathfinder/paizo/player_companion/dragonslayers_handbook (after the join's generators), then check
trait: 6 unit(s) not made in the lane | data/corpus/dragonslayers_handbook/trait/ | python3 scripts/book_lane.py run --id dragonslayers_handbook --pcgen-path pathfinder/paizo/player_companion/dragonslayers_handbook (after the join's generators), then check
third-party COPYRIGHT line(s) [3, 4] (1-based, among the COPYRIGHT: lines): review the units they name before records ship | pathfinder/paizo/player_companion/dragonslayers_handbook/*.pcc | grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT/pathfinder/paizo/player_companion/dragonslayers_handbook"/*.pcc
```

## Scope check

Clean: git status --porcelain listed only data/corpus/dragonslayers_handbook/ before the receipt was added.
