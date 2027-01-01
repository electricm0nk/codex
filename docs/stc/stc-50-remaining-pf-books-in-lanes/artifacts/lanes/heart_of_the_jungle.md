# Lane heart_of_the_jungle (CODEX-236)

Book id: heart_of_the_jungle. PCGen path: pathfinder/paizo/campaign_setting/heart_of_the_jungle.

## Kinds (command: jq .kinds data/corpus/heart_of_the_jungle/book.json)

| kind | pcgen | held | excluded |
|---|---|---|---|
| ability | 12 | 12 | 0 |
| companion | 2 | 0 | 2 |
| equipment | 2 | 0 | 2 |
| language | 1 | 1 | 0 |
| monster | 5 | 0 | 5 |
| monster_ability | 10 | 0 | 10 |

Excluded kinds are left to the join generators (workflow-instruction 4.1).

## Needs

```
```

## Run

Wall time 29.45 s, peak memory 105172 KB. Check exit 0 (lane check green).

## Todo entries

- companion: 2 unit(s) not made in the lane | data/corpus/heart_of_the_jungle/companion/ | python3 scripts/book_lane.py run --id heart_of_the_jungle --pcgen-path pathfinder/paizo/campaign_setting/heart_of_the_jungle (after the join's generators), then check
- equipment: 2 unit(s) not made in the lane | data/corpus/heart_of_the_jungle/equipment/ | python3 scripts/book_lane.py run --id heart_of_the_jungle --pcgen-path pathfinder/paizo/campaign_setting/heart_of_the_jungle (after the join's generators), then check
- monster: 5 unit(s) not made in the lane | data/corpus/heart_of_the_jungle/monster/ | python3 scripts/book_lane.py run --id heart_of_the_jungle --pcgen-path pathfinder/paizo/campaign_setting/heart_of_the_jungle (after the join's generators), then check
- monster_ability: 10 unit(s) not made in the lane | data/corpus/heart_of_the_jungle/monster_ability/ | python3 scripts/book_lane.py run --id heart_of_the_jungle --pcgen-path pathfinder/paizo/campaign_setting/heart_of_the_jungle (after the join's generators), then check
- third-party COPYRIGHT line(s) [4, 5, 6, 7, 8, 9, 10, 11, 12] (1-based, among the COPYRIGHT: lines): review the units they name before records ship | pathfinder/paizo/campaign_setting/heart_of_the_jungle/*.pcc | grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT/pathfinder/paizo/campaign_setting/heart_of_the_jungle"/*.pcc

## Scope check

Clean: only data/corpus/heart_of_the_jungle/ changed before the receipt was written.
