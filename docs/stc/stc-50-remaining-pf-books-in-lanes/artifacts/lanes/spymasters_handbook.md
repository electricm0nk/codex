# Lane spymasters_handbook (CODEX-304)

PCGen path: pathfinder/paizo/player_companion/spymasters_handbook

| kind | held | excluded | pcgen |
|---|---|---|---|
| ability | 53 | 0 | 53 |
| equipment | 0 | 6 | 6 |
| equipment_modifier | 0 | 3 | 3 |
| feat | 0 | 14 | 14 |
| spell | 0 | 10 | 10 |
| trait | 0 | 13 | 13 |

Excluded kinds are left to the batch join generators.

## Books it needs
```
Bestiary	pathfinder/paizo/roleplaying_game/bestiary	held:bestiary
Advanced Player's Guide	pathfinder/paizo/roleplaying_game/advanced_players_guide	held:advanced_players_guide
Ultimate Magic	pathfinder/paizo/roleplaying_game/ultimate_magic	held:ultimate_magic
Ultimate Combat	pathfinder/paizo/roleplaying_game/ultimate_combat	held:ultimate_combat
Advanced Class Guide	pathfinder/paizo/roleplaying_game/advanced_class_guide	held:advanced_class_guide
Ultimate Intrigue	pathfinder/paizo/roleplaying_game/ultimate_intrigue	held:ultimate_intrigue
Pathfinder Unchained	pathfinder/paizo/roleplaying_game/pathfinder_unchained	held:pathfinder_unchained
Occult Adventures	pathfinder/paizo/roleplaying_game/occult_adventures	held:occult_adventures
```

Run: 23.37 s, 104980 KB. Check exit: 0.

## Todo entries
```
equipment: 6 unit(s) not made in the lane | data/corpus/spymasters_handbook/equipment/ | python3 scripts/book_lane.py run --id spymasters_handbook --pcgen-path pathfinder/paizo/player_companion/spymasters_handbook (after the join's generators), then check
equipment_modifier: 3 unit(s) not made in the lane | data/corpus/spymasters_handbook/equipment_modifier/ | python3 scripts/book_lane.py run --id spymasters_handbook --pcgen-path pathfinder/paizo/player_companion/spymasters_handbook (after the join's generators), then check
feat: 14 unit(s) not made in the lane | data/corpus/spymasters_handbook/feat/ | python3 scripts/book_lane.py run --id spymasters_handbook --pcgen-path pathfinder/paizo/player_companion/spymasters_handbook (after the join's generators), then check
spell: 10 unit(s) not made in the lane | data/corpus/spymasters_handbook/spell/ | python3 scripts/book_lane.py run --id spymasters_handbook --pcgen-path pathfinder/paizo/player_companion/spymasters_handbook (after the join's generators), then check
trait: 13 unit(s) not made in the lane | data/corpus/spymasters_handbook/trait/ | python3 scripts/book_lane.py run --id spymasters_handbook --pcgen-path pathfinder/paizo/player_companion/spymasters_handbook (after the join's generators), then check
third-party COPYRIGHT line(s) [3] (1-based, among the COPYRIGHT: lines): review the units they name before records ship | pathfinder/paizo/player_companion/spymasters_handbook/*.pcc | grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT/pathfinder/paizo/player_companion/spymasters_handbook"/*.pcc
```

Scope check: clean (only data/corpus/spymasters_handbook/ changed).
