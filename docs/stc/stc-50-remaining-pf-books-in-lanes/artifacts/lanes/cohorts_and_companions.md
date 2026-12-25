# Lane receipt: cohorts_and_companions (CODEX-258)

- Book id: cohorts_and_companions
- PCGen path: pathfinder/paizo/player_companion/cohorts_and_companions
- Run: 20.07 s, 105112 KB max resident
- Check exit: 0 (lane check green)
- Scope check: clean (only data/corpus/cohorts_and_companions/ changed)

## Kinds (command: jq .kinds data/corpus/cohorts_and_companions/book.json)

| kind | held | excluded | pcgen |
|---|---|---|---|
| ability | 2 | 0 | 2 |
| class_feature | 0 | 83 | 83 |
| companion | 0 | 2 | 2 |
| equipment | 0 | 34 | 34 |
| feat | 0 | 14 | 14 |
| spell | 0 | 3 | 3 |
| template | 1 | 0 | 1 |
| trait | 0 | 7 | 7 |

## Books it needs

- Bestiary, Advanced Player's Guide, Ultimate Magic, Advanced Class Guide, Mythic Adventures (all held)

## Todo entries

- class_feature: 81 unit(s) not made in the lane | data/corpus/cohorts_and_companions/class_feature/ | python3 scripts/book_lane.py run --id cohorts_and_companions --pcgen-path pathfinder/paizo/player_companion/cohorts_and_companions (after the join's generators), then check
- companion: 2 unit(s) not made in the lane | data/corpus/cohorts_and_companions/companion/ | python3 scripts/book_lane.py run --id cohorts_and_companions --pcgen-path pathfinder/paizo/player_companion/cohorts_and_companions (after the join's generators), then check
- equipment: 34 unit(s) not made in the lane | data/corpus/cohorts_and_companions/equipment/ | python3 scripts/book_lane.py run --id cohorts_and_companions --pcgen-path pathfinder/paizo/player_companion/cohorts_and_companions (after the join's generators), then check
- feat: 14 unit(s) not made in the lane | data/corpus/cohorts_and_companions/feat/ | python3 scripts/book_lane.py run --id cohorts_and_companions --pcgen-path pathfinder/paizo/player_companion/cohorts_and_companions (after the join's generators), then check
- spell: 3 unit(s) not made in the lane | data/corpus/cohorts_and_companions/spell/ | python3 scripts/book_lane.py run --id cohorts_and_companions --pcgen-path pathfinder/paizo/player_companion/cohorts_and_companions (after the join's generators), then check
- trait: 7 unit(s) not made in the lane | data/corpus/cohorts_and_companions/trait/ | python3 scripts/book_lane.py run --id cohorts_and_companions --pcgen-path pathfinder/paizo/player_companion/cohorts_and_companions (after the join's generators), then check
- third-party COPYRIGHT line(s) [3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14] (1-based, among the COPYRIGHT: lines): review the units they name before records ship | pathfinder/paizo/player_companion/cohorts_and_companions/*.pcc | grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT/pathfinder/paizo/player_companion/cohorts_and_companions"/*.pcc
