# Lane merchants_manifest (CODEX-291)

Book id: merchants_manifest. PCGen path: pathfinder/paizo/player_companion/merchants_manifest. Card: CODEX-291.

| kind | held | excluded | pcgen |
|---|---|---|---|
| class_feature | 0 | 29 | 29 |
| equipment | 0 | 103 | 103 |
| equipment_modifier | 0 | 6 | 6 |
| feat | 0 | 2 | 2 |
| spell | 0 | 2 | 2 |
| template | 4 | 0 | 4 |

Command: jq .kinds data/corpus/merchants_manifest/book.json

## Books needed
```
Advanced Player's Guide	pathfinder/paizo/roleplaying_game/advanced_players_guide	held:advanced_players_guide
Ultimate Combat	pathfinder/paizo/roleplaying_game/ultimate_combat	held:ultimate_combat
Ultimate Magic	pathfinder/paizo/roleplaying_game/ultimate_magic	held:ultimate_magic
Ultimate Equipment	pathfinder/paizo/roleplaying_game/ultimate_equipment	held:ultimate_equipment
```

Run: 24.10 s, 105212 KB. Check exit: 0. Scope check: clean (only data/corpus/merchants_manifest/ changed).

## Todo entries
- class_feature: 29 unit(s) not made in the lane | data/corpus/merchants_manifest/class_feature/ | python3 scripts/book_lane.py run --id merchants_manifest --pcgen-path pathfinder/paizo/player_companion/merchants_manifest (after the join's generators), then check
- equipment: 103 unit(s) not made in the lane | data/corpus/merchants_manifest/equipment/ | python3 scripts/book_lane.py run --id merchants_manifest --pcgen-path pathfinder/paizo/player_companion/merchants_manifest (after the join's generators), then check
- equipment_modifier: 6 unit(s) not made in the lane | data/corpus/merchants_manifest/equipment_modifier/ | python3 scripts/book_lane.py run --id merchants_manifest --pcgen-path pathfinder/paizo/player_companion/merchants_manifest (after the join's generators), then check
- feat: 2 unit(s) not made in the lane | data/corpus/merchants_manifest/feat/ | python3 scripts/book_lane.py run --id merchants_manifest --pcgen-path pathfinder/paizo/player_companion/merchants_manifest (after the join's generators), then check
- spell: 2 unit(s) not made in the lane | data/corpus/merchants_manifest/spell/ | python3 scripts/book_lane.py run --id merchants_manifest --pcgen-path pathfinder/paizo/player_companion/merchants_manifest (after the join's generators), then check
- third-party COPYRIGHT line(s) [3, 4] (1-based, among the COPYRIGHT: lines): review the units they name before records ship | pathfinder/paizo/player_companion/merchants_manifest/*.pcc | grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT/pathfinder/paizo/player_companion/merchants_manifest"/*.pcc
