# Lane receipt: legacy_of_fire_players_guide

Book id legacy_of_fire_players_guide; PCGen path pathfinder/paizo/adventure_path/legacy_of_fire/players_guide; card CODEX-326.

| kind | held | excluded (join) | pcgen |
|---|---|---|---|
| ability | 13 | 0 | 13 |
| deity | 0 | 10 | 10 |
| equipment | 0 | 8 | 8 |
| feat | 0 | 8 | 8 |
| monster | 0 | 8 | 8 |
| trait | 0 | 38 | 38 |

Command: `jq .kinds data/corpus/legacy_of_fire_players_guide/book.json`

Needs: Advanced Player's Guide (pathfinder/paizo/roleplaying_game/advanced_players_guide), held:advanced_players_guide.

Run: 23.17 s, 104848 KB. Check exit: 0.

Todo entries (5), each: run the lane run command after the join's generators, then check:
- deity: 10 units not made in the lane
- equipment: 8 units
- feat: 8 units
- monster: 8 units
- trait: 38 units

Scope check: clean, only data/corpus/legacy_of_fire_players_guide/ changed.
