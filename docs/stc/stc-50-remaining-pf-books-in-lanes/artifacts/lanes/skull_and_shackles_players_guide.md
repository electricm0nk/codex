# Lane receipt: skull_and_shackles_players_guide

Book id skull_and_shackles_players_guide; PCGen path pathfinder/paizo/adventure_path/skull_and_shackles/players_guide; card CODEX-343.

| kind | held | excluded | pcgen |
|---|---|---|---|
| language | 0 | 1 (join) | 1 |
| trait | 0 | 12 (join) | 12 |

(command: jq .kinds data/corpus/skull_and_shackles_players_guide/book.json)

Needs: Advanced Player's Guide (pathfinder/paizo/roleplaying_game/advanced_players_guide, held:advanced_players_guide).

Run: 15.56 s, 103684 KB. Check exit: 0.

Todo entries:
- language: 1 unit(s) not made in the lane | data/corpus/skull_and_shackles_players_guide/language/ | run again after the join's generators, then check
- trait: 12 unit(s) not made in the lane | data/corpus/skull_and_shackles_players_guide/trait/ | run again after the join's generators, then check
- third-party COPYRIGHT line [3]: review the units it names before records ship | grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT/pathfinder/paizo/adventure_path/skull_and_shackles/players_guide"/*.pcc

Scope check: clean (only data/corpus/skull_and_shackles_players_guide/ changed).
