# Lane second_darkness_ap14 (CODEX-334)

- book id: second_darkness_ap14
- PCGen path: pathfinder/paizo/adventure_path/second_darkness/ap14
- card: CODEX-334
- needs (python3 scripts/book_lane.py needs ...): 0 need(s)
- run: 12.84 s, 104896 KB
- check exit: 0 (lane check green)
- scope check: clean, only data/corpus/second_darkness_ap14/ changed

## Kinds (jq .kinds data/corpus/second_darkness_ap14/book.json)

| kind | held | excluded | pcgen |
|---|---|---|---|
| class | 0 | 1 | 1 |
| class_feature | 0 | 7 | 7 |
| equipment | 0 | 3 | 3 |
| equipment_modifier | 0 | 12 | 12 |
| language | 0 | 1 | 1 |
| monster | 0 | 6 | 6 |
| monster_ability | 0 | 24 | 24 |
| spell | 0 | 2 | 2 |

## Todo entries

- class: 1 unit(s) not made in the lane | data/corpus/second_darkness_ap14/class/ | python3 scripts/book_lane.py run --id second_darkness_ap14 --pcgen-path pathfinder/paizo/adventure_path/second_darkness/ap14 (after the join's generators), then check
- class_feature: 7 unit(s) not made in the lane | data/corpus/second_darkness_ap14/class_feature/ | python3 scripts/book_lane.py run --id second_darkness_ap14 --pcgen-path pathfinder/paizo/adventure_path/second_darkness/ap14 (after the join's generators), then check
- equipment: 3 unit(s) not made in the lane | data/corpus/second_darkness_ap14/equipment/ | python3 scripts/book_lane.py run --id second_darkness_ap14 --pcgen-path pathfinder/paizo/adventure_path/second_darkness/ap14 (after the join's generators), then check
- equipment_modifier: 12 unit(s) not made in the lane | data/corpus/second_darkness_ap14/equipment_modifier/ | python3 scripts/book_lane.py run --id second_darkness_ap14 --pcgen-path pathfinder/paizo/adventure_path/second_darkness/ap14 (after the join's generators), then check
- language: 1 unit(s) not made in the lane | data/corpus/second_darkness_ap14/language/ | python3 scripts/book_lane.py run --id second_darkness_ap14 --pcgen-path pathfinder/paizo/adventure_path/second_darkness/ap14 (after the join's generators), then check
- monster: 6 unit(s) not made in the lane | data/corpus/second_darkness_ap14/monster/ | python3 scripts/book_lane.py run --id second_darkness_ap14 --pcgen-path pathfinder/paizo/adventure_path/second_darkness/ap14 (after the join's generators), then check
- monster_ability: 24 unit(s) not made in the lane | data/corpus/second_darkness_ap14/monster_ability/ | python3 scripts/book_lane.py run --id second_darkness_ap14 --pcgen-path pathfinder/paizo/adventure_path/second_darkness/ap14 (after the join's generators), then check
- spell: 2 unit(s) not made in the lane | data/corpus/second_darkness_ap14/spell/ | python3 scripts/book_lane.py run --id second_darkness_ap14 --pcgen-path pathfinder/paizo/adventure_path/second_darkness/ap14 (after the join's generators), then check
- third-party COPYRIGHT line(s) [3, 4] (1-based, among the COPYRIGHT: lines): review the units they name before records ship | pathfinder/paizo/adventure_path/second_darkness/ap14/*.pcc | grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT/pathfinder/paizo/adventure_path/second_darkness/ap14"/*.pcc
