# Lane weapon_masters_handbook

Book id weapon_masters_handbook; PCGen path pathfinder/paizo/player_companion/weapon_masters_handbook; card CODEX-308.

| kind | held | excluded | pcgen |
|---|---|---|---|
| ability | 166 | 0 | 166 |
| equipment | 0 | 9 | 9 |
| equipment_modifier | 0 | 14 | 14 |
| feat | 0 | 70 | 70 |
| trait | 0 | 11 | 11 |

Command: `jq .kinds data/corpus/weapon_masters_handbook/book.json`. Excluded = made by the join's generators.

Needs (6): advanced_players_guide, ultimate_equipment, advanced_class_guide, inner_sea_combat, inner_sea_gods, inner_sea_world_guide.

Run: 20.16 s, 105304 KB. Check exit: 0.

Todo entries (4), each: unit(s) not made in the lane, to be made after the join's generators, then `book_lane.py check`:
- equipment: 9
- equipment_modifier: 14
- feat: 70
- trait: 11

Scope check: clean (only data/corpus/weapon_masters_handbook/ changed).
