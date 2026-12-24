# Lane receipt: giant_hunters_handbook

Book id giant_hunters_handbook; PCGen path pathfinder/paizo/player_companion/giant_hunters_handbook; card CODEX-274.

## Kinds (command: jq .kinds data/corpus/giant_hunters_handbook/book.json)

| kind | held | excluded | pcgen |
|---|---|---|---|
| class_feature | 0 | 22 | 22 |
| equipment | 0 | 24 | 24 |
| equipment_modifier | 0 | 4 | 4 |
| feat | 0 | 15 | 15 |
| spell | 0 | 8 | 8 |
| template | 1 | 0 | 1 |
| trait | 0 | 17 | 17 |

## Needs

- Bestiary	pathfinder/paizo/roleplaying_game/bestiary	held:bestiary
- Advanced Player's Guide	pathfinder/paizo/roleplaying_game/advanced_players_guide	held:advanced_players_guide
- Ultimate Magic	pathfinder/paizo/roleplaying_game/ultimate_magic	held:ultimate_magic

## Run

Wall 20.92 s, peak memory 105072 KB. Check exit 0 (lane check green).

## Todo entries

- class_feature: 21 unit(s) not made in the lane | data/corpus/giant_hunters_handbook/class_feature/ | python3 scripts/book_lane.py run --id giant_hunters_handbook --pcgen-path pathfinder/paizo/player_companion/giant_hunters_handbook (after the join's generators), then check
- equipment: 21 unit(s) not made in the lane | data/corpus/giant_hunters_handbook/equipment/ | python3 scripts/book_lane.py run --id giant_hunters_handbook --pcgen-path pathfinder/paizo/player_companion/giant_hunters_handbook (after the join's generators), then check
- equipment_modifier: 4 unit(s) not made in the lane | data/corpus/giant_hunters_handbook/equipment_modifier/ | python3 scripts/book_lane.py run --id giant_hunters_handbook --pcgen-path pathfinder/paizo/player_companion/giant_hunters_handbook (after the join's generators), then check
- feat: 12 unit(s) not made in the lane | data/corpus/giant_hunters_handbook/feat/ | python3 scripts/book_lane.py run --id giant_hunters_handbook --pcgen-path pathfinder/paizo/player_companion/giant_hunters_handbook (after the join's generators), then check
- spell: 8 unit(s) not made in the lane | data/corpus/giant_hunters_handbook/spell/ | python3 scripts/book_lane.py run --id giant_hunters_handbook --pcgen-path pathfinder/paizo/player_companion/giant_hunters_handbook (after the join's generators), then check
- trait: 12 unit(s) not made in the lane | data/corpus/giant_hunters_handbook/trait/ | python3 scripts/book_lane.py run --id giant_hunters_handbook --pcgen-path pathfinder/paizo/player_companion/giant_hunters_handbook (after the join's generators), then check
- third-party COPYRIGHT line(s) [3, 4, 5] (1-based, among the COPYRIGHT: lines): review the units they name before records ship | pathfinder/paizo/player_companion/giant_hunters_handbook/*.pcc | grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT/pathfinder/paizo/player_companion/giant_hunters_handbook"/*.pcc

## Scope check

git status --porcelain showed only paths under data/corpus/giant_hunters_handbook/. Clean.
