# Lane people_of_the_stars (CODEX-298)

Book id people_of_the_stars; PCGen path pathfinder/paizo/player_companion/people_of_the_stars; card CODEX-298.

## Kinds (jq .kinds data/corpus/people_of_the_stars/book.json)
| kind | held | excluded | pcgen |
|---|---|---|---|
| class_feature | 0 | 27 | 27 |
| deity | 4 | 0 | 4 |
| domain | 2 | 0 | 2 |
| equipment | 0 | 22 | 22 |
| feat | 0 | 7 | 7 |
| monster_ability | 0 | 2 | 2 |
| race_trait | 42 | 2 | 44 |
| spell | 0 | 7 | 7 |

## Needs
- Advanced Player's Guide: held:advanced_players_guide
- Inner Sea World Guide: held:inner_sea_world_guide

## Run
Wall time 23.04 s, peak memory 105168 KB; check exit 0.

## Todo entries
- class_feature: 27 unit(s) not made in the lane | data/corpus/people_of_the_stars/class_feature/ | python3 scripts/book_lane.py run --id people_of_the_stars --pcgen-path pathfinder/paizo/player_companion/people_of_the_stars (after the join's generators), then check
- equipment: 22 unit(s) not made in the lane | data/corpus/people_of_the_stars/equipment/ | python3 scripts/book_lane.py run --id people_of_the_stars --pcgen-path pathfinder/paizo/player_companion/people_of_the_stars (after the join's generators), then check
- feat: 7 unit(s) not made in the lane | data/corpus/people_of_the_stars/feat/ | python3 scripts/book_lane.py run --id people_of_the_stars --pcgen-path pathfinder/paizo/player_companion/people_of_the_stars (after the join's generators), then check
- monster_ability: 2 unit(s) not made in the lane | data/corpus/people_of_the_stars/monster_ability/ | python3 scripts/book_lane.py run --id people_of_the_stars --pcgen-path pathfinder/paizo/player_companion/people_of_the_stars (after the join's generators), then check
- race_trait: 2 unit(s) not made in the lane | data/corpus/people_of_the_stars/race_trait/ | python3 scripts/book_lane.py run --id people_of_the_stars --pcgen-path pathfinder/paizo/player_companion/people_of_the_stars (after the join's generators), then check
- spell: 7 unit(s) not made in the lane | data/corpus/people_of_the_stars/spell/ | python3 scripts/book_lane.py run --id people_of_the_stars --pcgen-path pathfinder/paizo/player_companion/people_of_the_stars (after the join's generators), then check
- third-party COPYRIGHT line(s) [3, 4, 5, 6] (1-based, among the COPYRIGHT: lines): review the units they name before records ship | pathfinder/paizo/player_companion/people_of_the_stars/*.pcc | grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT/pathfinder/paizo/player_companion/people_of_the_stars"/*.pcc

## Scope check
Clean: only data/corpus/people_of_the_stars/ changed.
