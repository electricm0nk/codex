# Lane strange_aeons_players_guide (CODEX-344)

PCGen path: pathfinder/paizo/adventure_path/strange_aeons/players_guide

| kind | held | excluded | pcgen |
|---|---|---|---|
| trait | 0 | 10 (join: made by the whole-tree generators at the batch join) | 10 |

(command: jq .kinds data/corpus/strange_aeons_players_guide/book.json)

Needs: advanced_class_guide, advanced_players_guide, advanced_race_guide (all held).

Run: 14.89 s, 104192 KB. Check exit: 0. Scope check: clean (only data/corpus/strange_aeons_players_guide/).

Todo (1):
- trait: 10 unit(s) not made in the lane | data/corpus/strange_aeons_players_guide/trait/ | python3 scripts/book_lane.py run --id strange_aeons_players_guide --pcgen-path pathfinder/paizo/adventure_path/strange_aeons/players_guide (after the join's generators), then check
