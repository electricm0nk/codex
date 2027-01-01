# Lane black_markets (CODEX-246)

Book id: black_markets. PCGen path: pathfinder/paizo/player_companion/black_markets.

| kind | held | excluded (join) | pcgen |
|---|---|---|---|
| ability | 2 | 0 | 2 |
| class_feature | 0 | 60 | 60 |
| equipment | 0 | 40 | 40 |
| feat | 0 | 9 | 9 |
| spell | 0 | 26 | 26 |
| trait | 0 | 7 | 7 |

(derive: `jq .kinds data/corpus/black_markets/book.json`)

Needs: bestiary, advanced_players_guide, ultimate_magic, ultimate_combat, ultimate_equipment, advanced_class_guide, occult_adventures (all held).

Run: 23.84 s, 104448 KB. Check exit: 0 ("lane check green").

Todo entries (5), each: run the lane again after the join's generators, then check:
- class_feature: 60 units not made in the lane
- equipment: 40 units not made in the lane
- feat: 9 units not made in the lane
- spell: 26 units not made in the lane
- trait: 7 units not made in the lane

Scope check: clean, only data/corpus/black_markets/ changed besides this receipt.
