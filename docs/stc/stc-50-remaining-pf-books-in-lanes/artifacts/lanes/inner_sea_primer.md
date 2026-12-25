# Lane inner_sea_primer (CODEX-284)

Book id inner_sea_primer; PCGen path pathfinder/paizo/player_companion/inner_sea_primer; card CODEX-284.

| kind | held | excluded | pcgen |
|---|---|---|---|
| ability | 53 | 0 | 53 |
| class_feature | 0 | 29 | 29 |
| equipment | 0 | 1 | 1 |
| language | 12 | 0 | 12 |
| skill | 1 | 0 | 1 |
| template | 53 | 0 | 53 |
| trait | 0 | 76 | 76 |

Needs: Advanced Player's Guide (pathfinder/paizo/roleplaying_game/advanced_players_guide), held:advanced_players_guide.

Run: 22.99 s, 105456 KB. Check exit: 0. Scope check: clean (only data/corpus/inner_sea_primer/ changed).

Todo entries:
- class_feature: 29 unit(s) not made in the lane | data/corpus/inner_sea_primer/class_feature/ | python3 scripts/book_lane.py run --id inner_sea_primer --pcgen-path pathfinder/paizo/player_companion/inner_sea_primer (after the join's generators), then check
- equipment: 1 unit(s) not made in the lane | data/corpus/inner_sea_primer/equipment/ | python3 scripts/book_lane.py run --id inner_sea_primer --pcgen-path pathfinder/paizo/player_companion/inner_sea_primer (after the join's generators), then check
- trait: 76 unit(s) not made in the lane | data/corpus/inner_sea_primer/trait/ | python3 scripts/book_lane.py run --id inner_sea_primer --pcgen-path pathfinder/paizo/player_companion/inner_sea_primer (after the join's generators), then check
- third-party COPYRIGHT line(s) [3] (1-based, among the COPYRIGHT: lines): review the units they name before records ship | pathfinder/paizo/player_companion/inner_sea_primer/*.pcc | grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT/pathfinder/paizo/player_companion/inner_sea_primer"/*.pcc
