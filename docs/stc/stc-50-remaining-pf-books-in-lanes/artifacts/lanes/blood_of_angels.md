# Lane receipt: blood_of_angels

Book id: blood_of_angels. PCGen path: pathfinder/paizo/player_companion/blood_of_angels. Card: CODEX-247.

## Kinds (command: jq .kinds data/corpus/blood_of_angels/book.json)

| kind | held | excluded | pcgen |
|---|---|---|---|
| ability | 35 | 0 | 35 |
| class_feature | 0 | 1 | 1 |
| domain | 3 | 0 | 3 |
| feat | 0 | 13 | 13 |
| monster_ability | 0 | 2 | 2 |
| race_trait | 103 | 0 | 103 |
| skill | 1 | 0 | 1 |
| spell | 0 | 3 | 3 |
| template | 1 | 0 | 1 |
| trait | 0 | 20 | 20 |

Excluded units are left to the join generators (workflow-instruction.md 4.1).

## Needs

- Advanced Player's Guide: held:advanced_players_guide
- Ultimate Magic: held:ultimate_magic
- Advanced Class Guide: held:advanced_class_guide

## Run

Wall 26.23 s, memory 104728 KB. Check exit 0 (lane check green).

## Todo entries (5)

- class_feature: 1 unit(s) not made in the lane | data/corpus/blood_of_angels/class_feature/ | python3 scripts/book_lane.py run --id blood_of_angels --pcgen-path pathfinder/paizo/player_companion/blood_of_angels (after the join's generators), then check
- feat: 13 unit(s) not made in the lane | data/corpus/blood_of_angels/feat/ | python3 scripts/book_lane.py run --id blood_of_angels --pcgen-path pathfinder/paizo/player_companion/blood_of_angels (after the join's generators), then check
- monster_ability: 2 unit(s) not made in the lane | data/corpus/blood_of_angels/monster_ability/ | python3 scripts/book_lane.py run --id blood_of_angels --pcgen-path pathfinder/paizo/player_companion/blood_of_angels (after the join's generators), then check
- spell: 3 unit(s) not made in the lane | data/corpus/blood_of_angels/spell/ | python3 scripts/book_lane.py run --id blood_of_angels --pcgen-path pathfinder/paizo/player_companion/blood_of_angels (after the join's generators), then check
- trait: 20 unit(s) not made in the lane | data/corpus/blood_of_angels/trait/ | python3 scripts/book_lane.py run --id blood_of_angels --pcgen-path pathfinder/paizo/player_companion/blood_of_angels (after the join's generators), then check

## Scope check

Clean: every changed path is under data/corpus/blood_of_angels/.
