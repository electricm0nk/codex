# Lane receipt: bastards_of_golarion

Book id bastards_of_golarion; PCGen path pathfinder/paizo/player_companion/bastards_of_golarion; card CODEX-245.

## Kinds (command: jq .kinds data/corpus/bastards_of_golarion/book.json)

| kind | held | excluded | pcgen |
|---|---|---|---|
| ability | 3 | 0 | 3 |
| class_feature | 0 | 8 | 8 |
| equipment | 0 | 3 | 3 |
| feat | 0 | 9 | 9 |
| language | 3 | 0 | 3 |
| race_trait | 20 | 4 | 24 |
| spell | 0 | 1 | 1 |
| template | 16 | 0 | 16 |
| trait | 0 | 30 | 30 |

## Needs

- Bestiary, Advanced Player's Guide, Ultimate Magic, Inner Sea World Guide, Advanced Class Guide (all held)

## Run

Wall 24.35 s, max memory 104268 KB. check exit 0.

## Todo entries

- class_feature: 8 unit(s) not made in the lane | data/corpus/bastards_of_golarion/class_feature/ | python3 scripts/book_lane.py run --id bastards_of_golarion --pcgen-path pathfinder/paizo/player_companion/bastards_of_golarion (after the join's generators), then check
- equipment: 3 unit(s) not made in the lane | data/corpus/bastards_of_golarion/equipment/ | python3 scripts/book_lane.py run --id bastards_of_golarion --pcgen-path pathfinder/paizo/player_companion/bastards_of_golarion (after the join's generators), then check
- feat: 9 unit(s) not made in the lane | data/corpus/bastards_of_golarion/feat/ | python3 scripts/book_lane.py run --id bastards_of_golarion --pcgen-path pathfinder/paizo/player_companion/bastards_of_golarion (after the join's generators), then check
- race_trait: 4 unit(s) not made in the lane | data/corpus/bastards_of_golarion/race_trait/ | python3 scripts/book_lane.py run --id bastards_of_golarion --pcgen-path pathfinder/paizo/player_companion/bastards_of_golarion (after the join's generators), then check
- spell: 1 unit(s) not made in the lane | data/corpus/bastards_of_golarion/spell/ | python3 scripts/book_lane.py run --id bastards_of_golarion --pcgen-path pathfinder/paizo/player_companion/bastards_of_golarion (after the join's generators), then check
- trait: 30 unit(s) not made in the lane | data/corpus/bastards_of_golarion/trait/ | python3 scripts/book_lane.py run --id bastards_of_golarion --pcgen-path pathfinder/paizo/player_companion/bastards_of_golarion (after the join's generators), then check

## Scope check

Clean: only data/corpus/bastards_of_golarion/ changed.
