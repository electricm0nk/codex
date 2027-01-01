# Lane receipt: quests_and_campaigns

Book id quests_and_campaigns; PCGen path pathfinder/paizo/player_companion/quests_and_campaigns; card CODEX-301.

Kinds (command: `jq .kinds data/corpus/quests_and_campaigns/book.json`)

| kind | pcgen | held | excluded |
|---|---|---|---|
| ability | 23 | 23 | 0 |
| equipment | 6 | 0 | 6 (left to join) |
| equipment_modifier | 10 | 0 | 10 (left to join) |
| feat | 22 | 0 | 22 (left to join) |
| spell | 9 | 0 | 9 (left to join) |
| trait | 39 | 0 | 39 (left to join) |

Needs: Advanced Player's Guide, pathfinder/paizo/roleplaying_game/advanced_players_guide, held:advanced_players_guide.

Run: 20.22 s, 105560 KB. Check exit: 0.

Todo entries (5), each "not made in the lane", made by the join's generators, then rerun run and check:
- equipment: 6 | data/corpus/quests_and_campaigns/equipment/
- equipment_modifier: 10 | data/corpus/quests_and_campaigns/equipment_modifier/
- feat: 22 | data/corpus/quests_and_campaigns/feat/
- spell: 9 | data/corpus/quests_and_campaigns/spell/
- trait: 39 | data/corpus/quests_and_campaigns/trait/

Scope check: clean (only data/corpus/quests_and_campaigns/ changed).
