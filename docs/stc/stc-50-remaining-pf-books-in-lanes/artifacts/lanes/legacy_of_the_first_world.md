# Lane receipt: legacy_of_the_first_world

Book id legacy_of_the_first_world; PCGen path pathfinder/paizo/player_companion/legacy_of_the_first_world; card CODEX-288.

## Kinds (command: jq .kinds data/corpus/legacy_of_the_first_world/book.json)

| kind | pcgen | held | excluded |
|---|---|---|---|
| ability | 4 | 4 | 0 (join generators) |
| class_feature | 162 | 0 | 162 (join generators) |
| companion | 12 | 0 | 12 (join generators) |
| equipment | 10 | 0 | 10 (join generators) |
| feat | 19 | 0 | 19 (join generators) |
| race_trait | 19 | 19 | 0 (join generators) |
| spell | 15 | 0 | 15 (join generators) |
| template | 7 | 7 | 0 (join generators) |
| trait | 5 | 0 | 5 (join generators) |

## Needs

```
Advanced Player's Guide	pathfinder/paizo/roleplaying_game/advanced_players_guide	held:advanced_players_guide
Ultimate Combat	pathfinder/paizo/roleplaying_game/ultimate_combat	held:ultimate_combat
Ultimate Magic	pathfinder/paizo/roleplaying_game/ultimate_magic	held:ultimate_magic
Ultimate Equipment	pathfinder/paizo/roleplaying_game/ultimate_equipment	held:ultimate_equipment
Advanced Class Guide	pathfinder/paizo/roleplaying_game/advanced_class_guide	held:advanced_class_guide
Dungeoneer's Handbook	pathfinder/paizo/player_companion/dungeoneers_handbook	lane:dungeoneers_handbook
Dirty Tactics Toolbox	pathfinder/paizo/player_companion/dirty_tactics_toolbox	lane:dirty_tactics_toolbox
Occult Adventures	pathfinder/paizo/roleplaying_game/occult_adventures	held:occult_adventures
```

## Run

Wall 25.28 s, peak memory 105104 KB. check exit 0.

## Todo entries (6 kinds left to the join, 1 copyright review)

```
class_feature: 162 unit(s) not made in the lane | data/corpus/legacy_of_the_first_world/class_feature/ | python3 scripts/book_lane.py run --id legacy_of_the_first_world --pcgen-path pathfinder/paizo/player_companion/legacy_of_the_first_world (after the join's generators), then check
companion: 12 unit(s) not made in the lane | data/corpus/legacy_of_the_first_world/companion/ | python3 scripts/book_lane.py run --id legacy_of_the_first_world --pcgen-path pathfinder/paizo/player_companion/legacy_of_the_first_world (after the join's generators), then check
equipment: 10 unit(s) not made in the lane | data/corpus/legacy_of_the_first_world/equipment/ | python3 scripts/book_lane.py run --id legacy_of_the_first_world --pcgen-path pathfinder/paizo/player_companion/legacy_of_the_first_world (after the join's generators), then check
feat: 19 unit(s) not made in the lane | data/corpus/legacy_of_the_first_world/feat/ | python3 scripts/book_lane.py run --id legacy_of_the_first_world --pcgen-path pathfinder/paizo/player_companion/legacy_of_the_first_world (after the join's generators), then check
spell: 15 unit(s) not made in the lane | data/corpus/legacy_of_the_first_world/spell/ | python3 scripts/book_lane.py run --id legacy_of_the_first_world --pcgen-path pathfinder/paizo/player_companion/legacy_of_the_first_world (after the join's generators), then check
trait: 5 unit(s) not made in the lane | data/corpus/legacy_of_the_first_world/trait/ | python3 scripts/book_lane.py run --id legacy_of_the_first_world --pcgen-path pathfinder/paizo/player_companion/legacy_of_the_first_world (after the join's generators), then check
third-party COPYRIGHT line(s) [3] (1-based, among the COPYRIGHT: lines): review the units they name before records ship | pathfinder/paizo/player_companion/legacy_of_the_first_world/*.pcc | grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT/pathfinder/paizo/player_companion/legacy_of_the_first_world"/*.pcc
```

## Scope check

git status --porcelain listed only data/corpus/legacy_of_the_first_world/: clean.
