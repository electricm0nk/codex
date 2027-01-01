# Lane orcs_of_golarion (CODEX-294)

Book id: orcs_of_golarion. PCGen path: pathfinder/paizo/player_companion/orcs_of_golarion. Card: CODEX-294.

## Kinds (command: jq .kinds data/corpus/orcs_of_golarion/book.json)

| kind | held | excluded | pcgen |
|---|---|---|---|
| ability | 5 | 0 | 5 |
| class_feature | 0 | 12 | 12 |
| feat | 0 | 11 | 11 |
| race_trait | 19 | 4 | 23 |
| spell | 0 | 6 | 6 |
| template | 4 | 0 | 4 |

Excluded kinds are made by the whole-tree generators at the batch join (left to the join).

## Books it needs

```
Advanced Player's Guide	pathfinder/paizo/roleplaying_game/advanced_players_guide	held:advanced_players_guide
Ultimate Magic	pathfinder/paizo/roleplaying_game/ultimate_magic	held:ultimate_magic
Advanced Class Guide	pathfinder/paizo/roleplaying_game/advanced_class_guide	held:advanced_class_guide
```

## Run

Wall time 19.51 s, memory 104944 KB. Check exit 0.

## Todo entries

- class_feature: 12 unit(s) not made in the lane | data/corpus/orcs_of_golarion/class_feature/ | python3 scripts/book_lane.py run --id orcs_of_golarion --pcgen-path pathfinder/paizo/player_companion/orcs_of_golarion (after the join's generators), then check
- feat: 11 unit(s) not made in the lane | data/corpus/orcs_of_golarion/feat/ | python3 scripts/book_lane.py run --id orcs_of_golarion --pcgen-path pathfinder/paizo/player_companion/orcs_of_golarion (after the join's generators), then check
- race_trait: 4 unit(s) not made in the lane | data/corpus/orcs_of_golarion/race_trait/ | python3 scripts/book_lane.py run --id orcs_of_golarion --pcgen-path pathfinder/paizo/player_companion/orcs_of_golarion (after the join's generators), then check
- spell: 6 unit(s) not made in the lane | data/corpus/orcs_of_golarion/spell/ | python3 scripts/book_lane.py run --id orcs_of_golarion --pcgen-path pathfinder/paizo/player_companion/orcs_of_golarion (after the join's generators), then check
- third-party COPYRIGHT line(s) [3] (1-based, among the COPYRIGHT: lines): review the units they name before records ship | pathfinder/paizo/player_companion/orcs_of_golarion/*.pcc | grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT/pathfinder/paizo/player_companion/orcs_of_golarion"/*.pcc

## Scope check

Clean: only data/corpus/orcs_of_golarion/ changed besides this receipt.
