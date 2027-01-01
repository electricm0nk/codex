# Lane receipt: dungeons_of_golarion

Book id dungeons_of_golarion; PCGen path pathfinder/paizo/campaign_setting/dungeons_of_golarion; card CODEX-233.

Kinds (command: `jq .kinds data/corpus/dungeons_of_golarion/book.json`)

| kind | held | excluded (left to the join) | pcgen |
|---|---|---|---|
| equipment | 0 | 5 | 5 |
| language | 1 | 0 | 1 |
| monster | 0 | 1 | 1 |
| monster_ability | 0 | 12 | 12 |
| spell | 0 | 2 | 2 |
| template | 4 | 0 | 4 |

Needs (`book_lane.py needs`): Bestiary (held:bestiary); Advanced Player's Guide (held:advanced_players_guide).

Run: 34.79 s wall, 104240 KB max memory. Check exit: 0 (lane check green).

Todo entries (4), each "not made in the lane", for the join's generators, then run and check again:
- equipment: 5 units | data/corpus/dungeons_of_golarion/equipment/
- monster: 1 unit | data/corpus/dungeons_of_golarion/monster/
- monster_ability: 12 units | data/corpus/dungeons_of_golarion/monster_ability/
- spell: 2 units | data/corpus/dungeons_of_golarion/spell/

Scope check: `git status --porcelain` listed only data/corpus/dungeons_of_golarion/ paths (clean).
