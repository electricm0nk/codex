# Lane andoran_spirit_of_liberty (CODEX-242)

Book id: andoran_spirit_of_liberty. PCGen path: pathfinder/paizo/player_companion/andoran_spirit_of_liberty. Card: CODEX-242.

| kind | pcgen | held | excluded (join) |
|---|---|---|---|
| ability | 7 | 7 | 0 |
| class | 1 | 0 | 1 |
| class_feature | 12 | 0 | 12 |
| equipment | 9 | 0 | 9 |
| feat | 6 | 0 | 6 |
| monster | 1 | 0 | 1 |
| spell | 4 | 0 | 4 |
| template | 4 | 4 | 0 |
| trait | 10 | 0 | 10 |

Command: jq .kinds data/corpus/andoran_spirit_of_liberty/book.json

Needs: Advanced Player's Guide (pathfinder/paizo/roleplaying_game/advanced_players_guide), held:advanced_players_guide.

Run: 27.67 s, 104720 KB. Check exit: 0 (lane check green).

Todo entries:
- class, class_feature, equipment, feat, monster, spell, trait: units not made in the lane; made by the join's generators, then rerun run and check.
- third-party COPYRIGHT line [3]: review the units it names before records ship (grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT/pathfinder/paizo/player_companion/andoran_spirit_of_liberty"/*.pcc).

Scope check: only data/corpus/andoran_spirit_of_liberty/ changed (plus this receipt).
