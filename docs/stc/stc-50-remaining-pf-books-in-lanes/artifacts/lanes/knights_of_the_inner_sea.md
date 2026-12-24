# Lane receipt: knights_of_the_inner_sea

Book id knights_of_the_inner_sea; PCGen path pathfinder/paizo/player_companion/knights_of_the_inner_sea; card CODEX-285.

Kinds (command: `jq .kinds data/corpus/knights_of_the_inner_sea/book.json`)

| kind | pcgen | held | excluded (left to the join) |
|---|---|---|---|
| ability | 24 | 24 | 0 |
| class_feature | 16 | 0 | 16 |
| equipment | 11 | 0 | 11 |
| feat | 1 | 0 | 1 |
| spell | 8 | 0 | 8 |
| trait | 25 | 0 | 25 |

Needs: 0 (`python3 scripts/book_lane.py needs pathfinder/paizo/player_companion/knights_of_the_inner_sea`).
Run: 21.72 s, 104952 KB max. Check exit: 0 (lane check green).

Todo entries (5), each "not made in the lane", for the join's generators:
- class_feature: 16 units, data/corpus/knights_of_the_inner_sea/class_feature/
- equipment: 11 units, .../equipment/
- feat: 1 unit, .../feat/
- spell: 8 units, .../spell/
- trait: 25 units, .../trait/
Command for each: re-run `python3 scripts/book_lane.py run --id knights_of_the_inner_sea --pcgen-path pathfinder/paizo/player_companion/knights_of_the_inner_sea` after the join's generators, then check.

Scope check: clean (only data/corpus/knights_of_the_inner_sea/ changed before the receipt).
