# Lane faiths_of_balance (CODEX-270)

Book id: faiths_of_balance. PCGen path: pathfinder/paizo/player_companion/faiths_of_balance.

| kind | held | excluded (left to the join) | pcgen |
|---|---|---|---|
| deity | 14 | 0 | 14 |
| equipment | 0 | 14 | 14 |
| feat | 0 | 6 | 6 |
| spell | 0 | 9 | 9 |
| trait | 0 | 24 | 24 |

Command: `jq .kinds data/corpus/faiths_of_balance/book.json`

Needs: Advanced Player's Guide (pathfinder/paizo/roleplaying_game/advanced_players_guide, held:advanced_players_guide).

Run: 19.49 s, 104832 KB. Check exit: 0.

Todo entries (what | where | command):
- equipment: 14 unit(s) not made in the lane | data/corpus/faiths_of_balance/equipment/ | rerun book_lane.py run after the join's generators, then check
- feat: 6 unit(s) not made in the lane | data/corpus/faiths_of_balance/feat/ | same
- spell: 9 unit(s) not made in the lane | data/corpus/faiths_of_balance/spell/ | same
- trait: 24 unit(s) not made in the lane | data/corpus/faiths_of_balance/trait/ | same

Scope check: clean (only data/corpus/faiths_of_balance/ changed before this receipt).
