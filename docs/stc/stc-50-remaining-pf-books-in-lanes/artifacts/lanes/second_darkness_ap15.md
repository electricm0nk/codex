# Lane receipt: second_darkness_ap15

- Book id: second_darkness_ap15
- PCGen path: pathfinder/paizo/adventure_path/second_darkness/ap15
- Card: CODEX-335 (batch 12)

## Kinds (command: `jq .kinds data/corpus/second_darkness_ap15/book.json`)

| kind | held | excluded (left to the join) | pcgen |
|---|---|---|---|
| class | 0 | 2 | 2 |
| class_feature | 0 | 18 | 18 |
| deity | 0 | 12 | 12 |
| equipment | 0 | 3 | 3 |
| feat | 0 | 1 | 1 |
| monster | 0 | 4 | 4 |
| monster_ability | 0 | 18 | 18 |
| race_trait | 0 | 3 | 3 |

## Books needed
0 need(s) (`python3 scripts/book_lane.py needs pathfinder/paizo/adventure_path/second_darkness/ap15`).

## Run
- Wall time 13.68 s, peak memory 104648 KB.
- check exit code: 0 ("lane check green").

## Todo entries (9)
- class: 2 unit(s) not made in the lane | data/corpus/second_darkness_ap15/class/ | python3 scripts/book_lane.py run --id second_darkness_ap15 --pcgen-path pathfinder/paizo/adventure_path/second_darkness/ap15 (after the join's generators), then check
- class_feature: 18 unit(s) not made in the lane | data/corpus/second_darkness_ap15/class_feature/ | python3 scripts/book_lane.py run --id second_darkness_ap15 --pcgen-path pathfinder/paizo/adventure_path/second_darkness/ap15 (after the join's generators), then check
- deity: 12 unit(s) not made in the lane | data/corpus/second_darkness_ap15/deity/ | python3 scripts/book_lane.py run --id second_darkness_ap15 --pcgen-path pathfinder/paizo/adventure_path/second_darkness/ap15 (after the join's generators), then check
- equipment: 3 unit(s) not made in the lane | data/corpus/second_darkness_ap15/equipment/ | python3 scripts/book_lane.py run --id second_darkness_ap15 --pcgen-path pathfinder/paizo/adventure_path/second_darkness/ap15 (after the join's generators), then check
- feat: 1 unit(s) not made in the lane | data/corpus/second_darkness_ap15/feat/ | python3 scripts/book_lane.py run --id second_darkness_ap15 --pcgen-path pathfinder/paizo/adventure_path/second_darkness/ap15 (after the join's generators), then check
- monster: 4 unit(s) not made in the lane | data/corpus/second_darkness_ap15/monster/ | python3 scripts/book_lane.py run --id second_darkness_ap15 --pcgen-path pathfinder/paizo/adventure_path/second_darkness/ap15 (after the join's generators), then check
- monster_ability: 18 unit(s) not made in the lane | data/corpus/second_darkness_ap15/monster_ability/ | python3 scripts/book_lane.py run --id second_darkness_ap15 --pcgen-path pathfinder/paizo/adventure_path/second_darkness/ap15 (after the join's generators), then check
- race_trait: 3 unit(s) not made in the lane | data/corpus/second_darkness_ap15/race_trait/ | python3 scripts/book_lane.py run --id second_darkness_ap15 --pcgen-path pathfinder/paizo/adventure_path/second_darkness/ap15 (after the join's generators), then check
- third-party COPYRIGHT line(s) [3, 4] (1-based, among the COPYRIGHT: lines): review the units they name before records ship | pathfinder/paizo/adventure_path/second_darkness/ap15/*.pcc | grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT/pathfinder/paizo/adventure_path/second_darkness/ap15"/*.pcc

## Scope check
Clean: `git status --porcelain` listed only data/corpus/second_darkness_ap15/ paths.
