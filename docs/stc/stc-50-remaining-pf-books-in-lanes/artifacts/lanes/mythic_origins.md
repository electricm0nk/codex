# Lane receipt: mythic_origins

Book id mythic_origins; PCGen path pathfinder/paizo/player_companion/mythic_origins; card CODEX-293.

| kind | held | excluded | pcgen |
|---|---|---|---|
| ability | 71 | 0 | 71 |
| equipment | 0 | 6 (left to the join) | 6 |
| spell | 0 | 5 (left to the join) | 5 |

(command: jq .kinds data/corpus/mythic_origins/book.json)

Needs (book_lane.py needs):
- Advanced Player's Guide, pathfinder/paizo/roleplaying_game/advanced_players_guide, held
- Mythic Adventures, pathfinder/paizo/roleplaying_game/mythic_adventures, held
- Inner Sea Magic, pathfinder/paizo/campaign_setting/inner_sea_magic, held

Run: 24.61 s, 105128 KB. Check exit: 0.

Todo entries:
- equipment: 6 unit(s) not made in the lane | data/corpus/mythic_origins/equipment/ | rerun run then check after the join's generators
- spell: 5 unit(s) not made in the lane | data/corpus/mythic_origins/spell/ | rerun run then check after the join's generators

Scope check: clean (only data/corpus/mythic_origins/ changed).
