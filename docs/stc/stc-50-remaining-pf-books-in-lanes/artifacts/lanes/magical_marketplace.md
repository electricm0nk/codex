# Lane receipt: magical_marketplace (CODEX-290)

Book id magical_marketplace; PCGen path pathfinder/paizo/player_companion/magical_marketplace; card CODEX-290.

Kinds (command: jq .kinds data/corpus/magical_marketplace/book.json)

| kind | pcgen | held | excluded (join) |
|---|---|---|---|
| ability | 4 | 4 | 0 |
| class_feature | 27 | 0 | 27 |
| equipment | 69 | 0 | 69 |
| equipment_modifier | 18 | 0 | 18 |
| feat | 11 | 0 | 11 |
| spell | 6 | 0 | 6 |
| template | 1 | 1 | 0 |

Books needed:
```
Bestiary	pathfinder/paizo/roleplaying_game/bestiary	held:bestiary
Advanced Player's Guide	pathfinder/paizo/roleplaying_game/advanced_players_guide	held:advanced_players_guide
Ultimate Magic	pathfinder/paizo/roleplaying_game/ultimate_magic	held:ultimate_magic
```

Run: 24.74 s, 105172 KB. Check exit: 0 (lane check green).

Todo entries:
```
class_feature: 27 unit(s) not made in the lane | data/corpus/magical_marketplace/class_feature/ | python3 scripts/book_lane.py run --id magical_marketplace --pcgen-path pathfinder/paizo/player_companion/magical_marketplace (after the join's generators), then check
equipment: 69 unit(s) not made in the lane | data/corpus/magical_marketplace/equipment/ | python3 scripts/book_lane.py run --id magical_marketplace --pcgen-path pathfinder/paizo/player_companion/magical_marketplace (after the join's generators), then check
equipment_modifier: 18 unit(s) not made in the lane | data/corpus/magical_marketplace/equipment_modifier/ | python3 scripts/book_lane.py run --id magical_marketplace --pcgen-path pathfinder/paizo/player_companion/magical_marketplace (after the join's generators), then check
feat: 11 unit(s) not made in the lane | data/corpus/magical_marketplace/feat/ | python3 scripts/book_lane.py run --id magical_marketplace --pcgen-path pathfinder/paizo/player_companion/magical_marketplace (after the join's generators), then check
spell: 6 unit(s) not made in the lane | data/corpus/magical_marketplace/spell/ | python3 scripts/book_lane.py run --id magical_marketplace --pcgen-path pathfinder/paizo/player_companion/magical_marketplace (after the join's generators), then check
third-party COPYRIGHT line(s) [3, 4] (1-based, among the COPYRIGHT: lines): review the units they name before records ship | pathfinder/paizo/player_companion/magical_marketplace/*.pcc | grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT/pathfinder/paizo/player_companion/magical_marketplace"/*.pcc
```

Scope check: clean (only data/corpus/magical_marketplace/ changed).
