# Lane receipt: ruins_of_azlant_players_guide

- Book id: ruins_of_azlant_players_guide
- PCGen path: pathfinder/paizo/adventure_path/ruins_of_azlant/players_guide
- Card: CODEX-332 (batch 12)

## Kinds (jq .kinds data/corpus/ruins_of_azlant_players_guide/book.json)

| kind | held | excluded | pcgen |
|---|---|---|---|
| trait | 0 | 13 (made by the whole-tree generators at the batch join) | 13 |

## Needs

- Advanced Player's Guide: held:advanced_players_guide
- Inner Sea World Guide: held:inner_sea_world_guide

## Run

- Wall time 11.13 s, peak memory 104732 KB
- check exit code: 0

## Todo entries

- trait: 13 unit(s) not made in the lane | data/corpus/ruins_of_azlant_players_guide/trait/ | python3 scripts/book_lane.py run --id ruins_of_azlant_players_guide --pcgen-path pathfinder/paizo/adventure_path/ruins_of_azlant/players_guide (after the join's generators), then check

## Scope check

Clean: only data/corpus/ruins_of_azlant_players_guide/ changed before the receipt.
