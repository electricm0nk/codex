# Lane receipt: second_darkness_ap13

- book id: second_darkness_ap13
- PCGen path: pathfinder/paizo/adventure_path/second_darkness/ap13
- card: CODEX-333

| kind | held | excluded (join) | pcgen |
|---|---|---|---|
| equipment | 0 | 1 | 1 |
| monster | 0 | 5 | 5 |
| monster_ability | 0 | 14 | 14 |
| template | 0 | 3 | 3 |

(command: `jq .kinds data/corpus/second_darkness_ap13/book.json`)

- needs: 0 (`python3 scripts/book_lane.py needs "pathfinder/paizo/adventure_path/second_darkness/ap13"`)
- run: 11.27 s, 105168 KB
- check exit: 0 (lane check green)
- scope check: clean (only data/corpus/second_darkness_ap13/ changed)

## Todo entries
- equipment: 1 unit(s) not made in the lane | data/corpus/second_darkness_ap13/equipment/
- monster: 5 unit(s) not made in the lane | data/corpus/second_darkness_ap13/monster/
- monster_ability: 14 unit(s) not made in the lane | data/corpus/second_darkness_ap13/monster_ability/
- template: 3 unit(s) not made in the lane | data/corpus/second_darkness_ap13/template/
- third-party COPYRIGHT line(s) [3]: review the units they name before records ship | pathfinder/paizo/adventure_path/second_darkness/ap13/*.pcc
