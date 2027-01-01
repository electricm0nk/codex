# Lane receipt: city_of_strangers

Book id city_of_strangers; PCGen path pathfinder/paizo/campaign_setting/city_of_strangers; card CODEX-228.

| kind | held | excluded (join) | pcgen |
|---|---|---|---|
| class | 0 | 1 | 1 |
| class_feature | 0 | 7 | 7 |
| equipment | 0 | 6 | 6 |
| feat | 0 | 1 | 1 |
| monster | 0 | 1 | 1 |
| monster_ability | 0 | 7 | 7 |

(command: `jq .kinds data/corpus/city_of_strangers/book.json`)

Needs: 0 books needed (`book_lane.py needs`).
Run: 16.35 s, 103892 KB max. Check exit: 0.

Todo entries:
- class: 1 unit(s) not made in the lane | data/corpus/city_of_strangers/class/ | python3 scripts/book_lane.py run --id city_of_strangers --pcgen-path pathfinder/paizo/campaign_setting/city_of_strangers (after the join's generators), then check
- class_feature: 7 unit(s) not made in the lane | data/corpus/city_of_strangers/class_feature/ | python3 scripts/book_lane.py run --id city_of_strangers --pcgen-path pathfinder/paizo/campaign_setting/city_of_strangers (after the join's generators), then check
- equipment: 6 unit(s) not made in the lane | data/corpus/city_of_strangers/equipment/ | python3 scripts/book_lane.py run --id city_of_strangers --pcgen-path pathfinder/paizo/campaign_setting/city_of_strangers (after the join's generators), then check
- feat: 1 unit(s) not made in the lane | data/corpus/city_of_strangers/feat/ | python3 scripts/book_lane.py run --id city_of_strangers --pcgen-path pathfinder/paizo/campaign_setting/city_of_strangers (after the join's generators), then check
- monster: 1 unit(s) not made in the lane | data/corpus/city_of_strangers/monster/ | python3 scripts/book_lane.py run --id city_of_strangers --pcgen-path pathfinder/paizo/campaign_setting/city_of_strangers (after the join's generators), then check
- monster_ability: 7 unit(s) not made in the lane | data/corpus/city_of_strangers/monster_ability/ | python3 scripts/book_lane.py run --id city_of_strangers --pcgen-path pathfinder/paizo/campaign_setting/city_of_strangers (after the join's generators), then check
- third-party COPYRIGHT line(s) [4, 5, 6, 7, 8, 9, 10, 11] (1-based, among the COPYRIGHT: lines): review the units they name before records ship | pathfinder/paizo/campaign_setting/city_of_strangers/*.pcc | grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT/pathfinder/paizo/campaign_setting/city_of_strangers"/*.pcc

Scope check: clean (only data/corpus/city_of_strangers/ changed besides this receipt).
