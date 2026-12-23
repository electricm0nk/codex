# Lane receipt: alchemy_manual

Book id alchemy_manual; PCGen path pathfinder/paizo/player_companion/alchemy_manual; card CODEX-241.

## Kinds (jq .kinds data/corpus/alchemy_manual/book.json)

| kind | held | excluded | pcgen |
|---|---|---|---|
| ability | 2 | 0 | 2 |
| class_feature | 0 | 6 | 6 |
| equipment | 0 | 145 | 145 |
| feat | 0 | 7 | 7 |

## Needs

```
Bestiary	pathfinder/paizo/roleplaying_game/bestiary	held:bestiary
Advanced Player's Guide	pathfinder/paizo/roleplaying_game/advanced_players_guide	held:advanced_players_guide
Ultimate Magic	pathfinder/paizo/roleplaying_game/ultimate_magic	held:ultimate_magic
```

## Run

Run: 28.66 s wall, 104748 KB. Check exit: 0.

## Todo entries

```
class_feature: 6 unit(s) not made in the lane | data/corpus/alchemy_manual/class_feature/ | python3 scripts/book_lane.py run --id alchemy_manual --pcgen-path pathfinder/paizo/player_companion/alchemy_manual (after the join's generators), then check
equipment: 145 unit(s) not made in the lane | data/corpus/alchemy_manual/equipment/ | python3 scripts/book_lane.py run --id alchemy_manual --pcgen-path pathfinder/paizo/player_companion/alchemy_manual (after the join's generators), then check
feat: 6 unit(s) not made in the lane | data/corpus/alchemy_manual/feat/ | python3 scripts/book_lane.py run --id alchemy_manual --pcgen-path pathfinder/paizo/player_companion/alchemy_manual (after the join's generators), then check
third-party COPYRIGHT line(s) [3, 4, 5] (1-based, among the COPYRIGHT: lines): review the units they name before records ship | pathfinder/paizo/player_companion/alchemy_manual/*.pcc | grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT/pathfinder/paizo/player_companion/alchemy_manual"/*.pcc
```

## Scope check

Clean: only data/corpus/alchemy_manual/ changed (git status --porcelain).
