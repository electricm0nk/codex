# Lane gnomes_of_golarion (CODEX-275)

Book id: gnomes_of_golarion. PCGen path: pathfinder/paizo/player_companion/gnomes_of_golarion. Card: CODEX-275.

Kinds (command: `jq .kinds data/corpus/gnomes_of_golarion/book.json`):

| kind | held | excluded (left to join) | pcgen |
|---|---|---|---|
| ability | 3 | 0 | 3 |
| deity | 3 | 0 | 3 |
| equipment | 0 | 10 | 10 |
| feat | 0 | 13 | 13 |
| spell | 0 | 1 | 1 |
| trait | 0 | 12 | 12 |

Needs: Advanced Player's Guide (pathfinder/paizo/roleplaying_game/advanced_players_guide), held:advanced_players_guide.

Run: 20.94 s, 104828 KB. Check exit: 0.

Todo entries:
- equipment: 10 unit(s) not made in the lane | data/corpus/gnomes_of_golarion/equipment/ | rerun book_lane.py run after the join's generators, then check
- feat: 13 unit(s) not made in the lane | data/corpus/gnomes_of_golarion/feat/ | same
- spell: 1 unit(s) not made in the lane | data/corpus/gnomes_of_golarion/spell/ | same
- trait: 12 unit(s) not made in the lane | data/corpus/gnomes_of_golarion/trait/ | same

Scope check: git status listed only data/corpus/gnomes_of_golarion/. Clean.
