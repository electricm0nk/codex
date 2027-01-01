# Lane reign_of_winter_players_guide (CODEX-329, batch 11)

Book id: reign_of_winter_players_guide
PCGen path: pathfinder/paizo/adventure_path/reign_of_winter/players_guide
Card: CODEX-329

## Kinds (command: `jq .kinds data/corpus/reign_of_winter_players_guide/book.json`)

| kind | held | excluded (join) | pcgen |
|---|---|---|---|
| ability | 0 | 8 | 8 |
| class | 0 | 1 | 1 |
| class_feature | 0 | 23 | 23 |
| equipment | 0 | 1 | 1 |
| monster | 0 | 6 | 6 |
| race | 0 | 10 | 10 |
| trait | 0 | 7 | 7 |

## Needs
- Advanced Player's Guide: pathfinder/paizo/roleplaying_game/advanced_players_guide (held:advanced_players_guide)
- Inner Sea World Guide: pathfinder/paizo/campaign_setting/inner_sea_world_guide (held:inner_sea_world_guide)

## Run
Wall time 11.20 s, peak memory 105116 KB. Check exit 0 (lane check green).

## Todo entries (7, one per kind, all for the join's generators)
Each reads "<kind>: N unit(s) not made in the lane", where: ability 8, class 1, class_feature 23, equipment 1, monster 6, race 10, trait 7. Command for each: `python3 scripts/book_lane.py run --id reign_of_winter_players_guide --pcgen-path pathfinder/paizo/adventure_path/reign_of_winter/players_guide` (after the join's generators), then check.

## Scope check
`git status --porcelain` showed only paths under data/corpus/reign_of_winter_players_guide/ before this receipt: clean.
