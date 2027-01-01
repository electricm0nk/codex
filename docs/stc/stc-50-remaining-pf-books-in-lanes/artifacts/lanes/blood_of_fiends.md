# Lane receipt: blood_of_fiends

Book id: blood_of_fiends. PCGen path: pathfinder/paizo/player_companion/blood_of_fiends. Card: CODEX-248.

## Kinds (command: jq .kinds data/corpus/blood_of_fiends/book.json)

| kind | held | excluded | pcgen |
|---|---|---|---|
| class_feature | 0 | 33 | 33 |
| domain | 3 | 0 | 3 |
| feat | 0 | 19 | 19 |
| race_trait | 103 | 0 | 103 |
| spell | 0 | 3 | 3 |
| template | 1 | 0 | 1 |
| trait | 0 | 36 | 36 |

## Books needed

- Advanced Player's Guide	pathfinder/paizo/roleplaying_game/advanced_players_guide	held:advanced_players_guide
- Ultimate Magic	pathfinder/paizo/roleplaying_game/ultimate_magic	held:ultimate_magic
- Advanced Class Guide	pathfinder/paizo/roleplaying_game/advanced_class_guide	held:advanced_class_guide

## Run

Wall 22.40 s, peak memory 105284 KB. Check exit 0 (lane check green).

## Todo entries

- class_feature: 33 unit(s) not made in the lane | data/corpus/blood_of_fiends/class_feature/ | python3 scripts/book_lane.py run --id blood_of_fiends --pcgen-path pathfinder/paizo/player_companion/blood_of_fiends (after the join's generators), then check
- feat: 19 unit(s) not made in the lane | data/corpus/blood_of_fiends/feat/ | python3 scripts/book_lane.py run --id blood_of_fiends --pcgen-path pathfinder/paizo/player_companion/blood_of_fiends (after the join's generators), then check
- spell: 3 unit(s) not made in the lane | data/corpus/blood_of_fiends/spell/ | python3 scripts/book_lane.py run --id blood_of_fiends --pcgen-path pathfinder/paizo/player_companion/blood_of_fiends (after the join's generators), then check
- trait: 36 unit(s) not made in the lane | data/corpus/blood_of_fiends/trait/ | python3 scripts/book_lane.py run --id blood_of_fiends --pcgen-path pathfinder/paizo/player_companion/blood_of_fiends (after the join's generators), then check
- third-party COPYRIGHT line(s) [3, 4, 5] (1-based, among the COPYRIGHT: lines): review the units they name before records ship | pathfinder/paizo/player_companion/blood_of_fiends/*.pcc | grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT/pathfinder/paizo/player_companion/blood_of_fiends"/*.pcc

## Scope check

Clean: every changed path is under data/corpus/blood_of_fiends/.
