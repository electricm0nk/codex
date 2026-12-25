# Lane goblins_of_golarion

Book id goblins_of_golarion; PCGen path pathfinder/paizo/player_companion/goblins_of_golarion; card CODEX-276.

## Kinds (command: jq .kinds data/corpus/goblins_of_golarion/book.json)

| kind | held | excluded (left to join) | pcgen |
|---|---|---|---|
| ability | 4 | 0 | 4 |
| deity | 4 | 0 | 4 |
| domain | 4 | 0 | 4 |
| equipment | 0 | 11 | 11 |
| feat | 0 | 10 | 10 |
| monster_ability | 0 | 1 | 1 |
| race_trait | 11 | 0 | 11 |
| spell | 0 | 3 | 3 |
| trait | 0 | 9 | 9 |

## Needs

    Advanced Player's Guide | pathfinder/paizo/roleplaying_game/advanced_players_guide | held:advanced_players_guide

## Run

Wall 20.89 s, max memory 104636 KB. Check exit 0 (lane check green).

## Todo entries

- equipment: 11 unit(s) not made in the lane | data/corpus/goblins_of_golarion/equipment/ | python3 scripts/book_lane.py run --id goblins_of_golarion --pcgen-path pathfinder/paizo/player_companion/goblins_of_golarion (after the join's generators), then check
- feat: 10 unit(s) not made in the lane | data/corpus/goblins_of_golarion/feat/ | python3 scripts/book_lane.py run --id goblins_of_golarion --pcgen-path pathfinder/paizo/player_companion/goblins_of_golarion (after the join's generators), then check
- monster_ability: 1 unit(s) not made in the lane | data/corpus/goblins_of_golarion/monster_ability/ | python3 scripts/book_lane.py run --id goblins_of_golarion --pcgen-path pathfinder/paizo/player_companion/goblins_of_golarion (after the join's generators), then check
- spell: 3 unit(s) not made in the lane | data/corpus/goblins_of_golarion/spell/ | python3 scripts/book_lane.py run --id goblins_of_golarion --pcgen-path pathfinder/paizo/player_companion/goblins_of_golarion (after the join's generators), then check
- trait: 9 unit(s) not made in the lane | data/corpus/goblins_of_golarion/trait/ | python3 scripts/book_lane.py run --id goblins_of_golarion --pcgen-path pathfinder/paizo/player_companion/goblins_of_golarion (after the join's generators), then check
- third-party COPYRIGHT line(s) [2] (1-based, among the COPYRIGHT: lines): review the units they name before records ship | pathfinder/paizo/player_companion/goblins_of_golarion/*.pcc | grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT/pathfinder/paizo/player_companion/goblins_of_golarion"/*.pcc

## Scope check

git status --porcelain listed only data/corpus/goblins_of_golarion/ before the receipt: clean.
