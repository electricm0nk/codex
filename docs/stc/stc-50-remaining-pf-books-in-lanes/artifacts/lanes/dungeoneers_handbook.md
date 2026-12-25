# Lane dungeoneers_handbook

Book id dungeoneers_handbook; PCGen path pathfinder/paizo/player_companion/dungeoneers_handbook; card CODEX-265.

| kind | held | pcgen | excluded (left to the join) |
|---|---|---|---|
| class_feature | 0 | 35 | 35 |
| equipment | 0 | 29 | 29 |
| equipment_modifier | 0 | 4 | 4 |
| feat | 0 | 9 | 9 |
| spell | 0 | 6 | 6 |
| template | 1 | 1 | 0 |
| trait | 0 | 4 | 4 |

Source: jq .kinds data/corpus/dungeoneers_handbook/book.json

## Needs
```
Bestiary	pathfinder/paizo/roleplaying_game/bestiary	held:bestiary
Advanced Player's Guide	pathfinder/paizo/roleplaying_game/advanced_players_guide	held:advanced_players_guide
Ultimate Equipment	pathfinder/paizo/roleplaying_game/ultimate_equipment	held:ultimate_equipment
```

Run: 24.22 s, 104832 KB. Check exit: 0.

## Todo entries
- class_feature: 35 unit(s) not made in the lane | data/corpus/dungeoneers_handbook/class_feature/ | python3 scripts/book_lane.py run --id dungeoneers_handbook --pcgen-path pathfinder/paizo/player_companion/dungeoneers_handbook (after the join's generators), then check
- equipment: 29 unit(s) not made in the lane | data/corpus/dungeoneers_handbook/equipment/ | python3 scripts/book_lane.py run --id dungeoneers_handbook --pcgen-path pathfinder/paizo/player_companion/dungeoneers_handbook (after the join's generators), then check
- equipment_modifier: 4 unit(s) not made in the lane | data/corpus/dungeoneers_handbook/equipment_modifier/ | python3 scripts/book_lane.py run --id dungeoneers_handbook --pcgen-path pathfinder/paizo/player_companion/dungeoneers_handbook (after the join's generators), then check
- feat: 9 unit(s) not made in the lane | data/corpus/dungeoneers_handbook/feat/ | python3 scripts/book_lane.py run --id dungeoneers_handbook --pcgen-path pathfinder/paizo/player_companion/dungeoneers_handbook (after the join's generators), then check
- spell: 6 unit(s) not made in the lane | data/corpus/dungeoneers_handbook/spell/ | python3 scripts/book_lane.py run --id dungeoneers_handbook --pcgen-path pathfinder/paizo/player_companion/dungeoneers_handbook (after the join's generators), then check
- trait: 4 unit(s) not made in the lane | data/corpus/dungeoneers_handbook/trait/ | python3 scripts/book_lane.py run --id dungeoneers_handbook --pcgen-path pathfinder/paizo/player_companion/dungeoneers_handbook (after the join's generators), then check
- third-party COPYRIGHT line(s) [3, 4] (1-based, among the COPYRIGHT: lines): review the units they name before records ship | pathfinder/paizo/player_companion/dungeoneers_handbook/*.pcc | grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT/pathfinder/paizo/player_companion/dungeoneers_handbook"/*.pcc

Scope check: clean (only data/corpus/dungeoneers_handbook/ changed).
