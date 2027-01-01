# Lane blood_of_the_elements

Book id: blood_of_the_elements. PCGen path: pathfinder/paizo/player_companion/blood_of_the_elements. Card: CODEX-251.

| kind | pcgen | held | excluded |
|---|---|---|---|
| ability | 24 | 24 | 0 |
| class_feature | 8 | 0 | 8 |
| equipment | 13 | 0 | 13 |
| feat | 1 | 0 | 1 |
| race_trait | 1 | 1 | 0 |
| spell | 2 | 0 | 2 |
| template | 7 | 7 | 0 |
| trait | 25 | 0 | 25 |

Command: jq .kinds data/corpus/blood_of_the_elements/book.json

Books it needs:

- Bestiary	pathfinder/paizo/roleplaying_game/bestiary	held:bestiary
- Advanced Player's Guide	pathfinder/paizo/roleplaying_game/advanced_players_guide	held:advanced_players_guide
- Ultimate Magic	pathfinder/paizo/roleplaying_game/ultimate_magic	held:ultimate_magic
- Inner Sea World Guide	pathfinder/paizo/campaign_setting/inner_sea_world_guide	held:inner_sea_world_guide
- Dragon Empires Gazetteer	pathfinder/paizo/campaign_setting/dragon_empires_gazetteer	lane:dragon_empires_gazetteer

Run: 22.07 s, 105060 KB. Check exit: 0.

Todo entries:

- class_feature: 8 unit(s) not made in the lane | data/corpus/blood_of_the_elements/class_feature/ | python3 scripts/book_lane.py run --id blood_of_the_elements --pcgen-path pathfinder/paizo/player_companion/blood_of_the_elements (after the join's generators), then check
- equipment: 13 unit(s) not made in the lane | data/corpus/blood_of_the_elements/equipment/ | python3 scripts/book_lane.py run --id blood_of_the_elements --pcgen-path pathfinder/paizo/player_companion/blood_of_the_elements (after the join's generators), then check
- feat: 1 unit(s) not made in the lane | data/corpus/blood_of_the_elements/feat/ | python3 scripts/book_lane.py run --id blood_of_the_elements --pcgen-path pathfinder/paizo/player_companion/blood_of_the_elements (after the join's generators), then check
- spell: 2 unit(s) not made in the lane | data/corpus/blood_of_the_elements/spell/ | python3 scripts/book_lane.py run --id blood_of_the_elements --pcgen-path pathfinder/paizo/player_companion/blood_of_the_elements (after the join's generators), then check
- trait: 24 unit(s) not made in the lane | data/corpus/blood_of_the_elements/trait/ | python3 scripts/book_lane.py run --id blood_of_the_elements --pcgen-path pathfinder/paizo/player_companion/blood_of_the_elements (after the join's generators), then check
- third-party COPYRIGHT line(s) [3, 4] (1-based, among the COPYRIGHT: lines): review the units they name before records ship | pathfinder/paizo/player_companion/blood_of_the_elements/*.pcc | grep -h '^COPYRIGHT:' "$PCGEN_CORPUS_ROOT/pathfinder/paizo/player_companion/blood_of_the_elements"/*.pcc

Scope check: clean (only data/corpus/blood_of_the_elements/ changed).
